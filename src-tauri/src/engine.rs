use std::{
    sync::{Arc, RwLock},
    time::{Duration, Instant},
};

use tauri::{AppHandle, Emitter};
use tokio::{
    sync::{mpsc, oneshot},
    time::{self, timeout},
};

use crate::{
    config::{AppConfig, DiscordConfig},
    detection::ProcessDetector,
    discord::{activity::build_activity, ipc::DiscordIpc},
    game_identity::{
        capture::availability,
        identity::{
            assess_medal, medal_installation_path, IdentityDefinition, IdentityState,
            MedalIntegration,
        },
        session::{SessionEngine, SessionEvent},
        CaptureAvailability,
    },
    logging,
    state::RuntimeStatus,
};

const CONNECT_RETRY: Duration = Duration::from_secs(5);
const DISCONNECT_RETRY: Duration = Duration::from_secs(2);
const ACTIVITY_RETRY: Duration = Duration::from_secs(8);
const TICK: Duration = Duration::from_millis(250);

pub enum EngineCommand {
    ConfigChanged,
    RefreshPresence,
    SetManualSession {
        start: Option<bool>,
        ack: oneshot::Sender<()>,
    },
    CheckIntegrations {
        ack: oneshot::Sender<()>,
    },
    Shutdown {
        ack: oneshot::Sender<()>,
    },
}

#[derive(Clone)]
pub struct EngineHandle {
    sender: mpsc::Sender<EngineCommand>,
}

impl EngineHandle {
    pub fn new(sender: mpsc::Sender<EngineCommand>) -> Self {
        Self { sender }
    }

    pub async fn notify_config_changed(&self) {
        let _ = self.sender.send(EngineCommand::ConfigChanged).await;
    }

    pub async fn refresh_presence(&self) {
        let _ = self.sender.send(EngineCommand::RefreshPresence).await;
    }

    pub async fn set_manual_session(&self, start: Option<bool>) -> bool {
        let (ack, receiver) = oneshot::channel();
        if self
            .sender
            .send(EngineCommand::SetManualSession { start, ack })
            .await
            .is_err()
        {
            return false;
        }
        timeout(Duration::from_secs(5), receiver).await.is_ok()
    }

    pub async fn check_integrations(&self) -> bool {
        let (ack, receiver) = oneshot::channel();
        if self
            .sender
            .send(EngineCommand::CheckIntegrations { ack })
            .await
            .is_err()
        {
            return false;
        }
        timeout(Duration::from_secs(5), receiver).await.is_ok()
    }

    pub async fn shutdown(&self) {
        let (ack, receiver) = oneshot::channel();
        if self
            .sender
            .send(EngineCommand::Shutdown { ack })
            .await
            .is_ok()
        {
            let _ = timeout(Duration::from_secs(5), receiver).await;
        }
    }
}

struct Engine {
    app: AppHandle,
    config_store: Arc<RwLock<AppConfig>>,
    status_store: Arc<RwLock<RuntimeStatus>>,
    config: AppConfig,
    detector: ProcessDetector,
    sessions: SessionEngine,
    manual_override: Option<bool>,
    ipc: Option<DiscordIpc>,
    medal: MedalIntegration,
    capture: CaptureAvailability,
    next_process_check: Instant,
    next_connect_attempt: Option<Instant>,
    next_activity_attempt: Instant,
    activity_signature: Option<String>,
}

pub async fn run(
    app: AppHandle,
    config_store: Arc<RwLock<AppConfig>>,
    status_store: Arc<RwLock<RuntimeStatus>>,
    mut receiver: mpsc::Receiver<EngineCommand>,
) {
    let config = config_store
        .read()
        .map(|config| config.clone())
        .unwrap_or_default();
    let mut engine = Engine {
        app,
        config_store,
        status_store,
        config,
        detector: ProcessDetector::new(),
        sessions: SessionEngine::default(),
        manual_override: None,
        ipc: None,
        medal: MedalIntegration::default(),
        capture: CaptureAvailability::default(),
        next_process_check: Instant::now(),
        next_connect_attempt: None,
        next_activity_attempt: Instant::now(),
        activity_signature: None,
    };

    logging::info("engine", "Game Identity engine started");
    engine.emit_status();

    loop {
        tokio::select! {
            command = receiver.recv() => {
                let Some(command) = command else { break };
                match command {
                    EngineCommand::ConfigChanged => engine.apply_config().await,
                    EngineCommand::RefreshPresence => {
                        engine.activity_signature = None;
                        engine.next_activity_attempt = Instant::now();
                    }
                    EngineCommand::SetManualSession { start, ack } => {
                        engine.manual_override = start;
                        engine.next_process_check = Instant::now();
                        engine.tick().await;
                        let _ = ack.send(());
                    }
                    EngineCommand::CheckIntegrations { ack } => {
                        engine.next_process_check = Instant::now();
                        engine.tick().await;
                        let _ = ack.send(());
                    }
                    EngineCommand::Shutdown { ack } => {
                        engine.shutdown().await;
                        let _ = ack.send(());
                        break;
                    }
                }
            }
            _ = time::sleep(TICK) => {
                engine.tick().await;
            }
        }
    }

    logging::info("engine", "Game Identity engine stopped");
}

impl Engine {
    fn identity(&self) -> IdentityDefinition {
        IdentityDefinition::from_config(&self.config.game_identity)
    }

    fn effective_discord(&self) -> DiscordConfig {
        let mut discord = self.config.game_identity.discord.clone();
        if discord.application_id.is_empty() {
            discord.application_id = self.config.discord.application_id.clone();
        }
        discord
    }

    async fn tick(&mut self) {
        let now = Instant::now();
        let now_ms = chrono::Utc::now().timestamp_millis();

        if !self.config.detection.auto_detection {
            if self.sessions.active().is_some() {
                self.end_session(now_ms, "monitoring was paused").await;
            }
            return;
        }

        if now >= self.next_process_check {
            self.check_process(now_ms).await;
            self.next_process_check =
                Instant::now() + Duration::from_millis(self.config.detection.interval_ms);
        }

        self.reconcile_connection(now).await;
    }

    async fn check_process(&mut self, now_ms: i64) {
        let identity = self.identity();
        let process = self.detector.find_named(&identity.process_name, false);
        let medal_process = self.detector.find_medal();
        let medal_path = medal_installation_path();
        self.medal = assess_medal(
            medal_path.as_deref(),
            medal_process.as_ref().map(|process| process.pid),
            cfg!(windows),
        );
        self.capture = availability(self.medal.running, self.medal.installed, cfg!(windows));

        let should_run = self.config.game_identity.enabled
            && process.is_some()
            && self
                .manual_override
                .unwrap_or(self.config.game_identity.capture.auto_start_session);

        if should_run {
            if let Some(pid) = process.as_ref().map(|process| process.pid) {
                if let Some(event) = self.sessions.start(&identity, pid, now_ms) {
                    match event {
                        SessionEvent::Started { pid, started_at_ms } => logging::info(
                            "identity",
                            format!(
                                "{} session started for PID {pid} at {started_at_ms}",
                                identity.game_name
                            ),
                        ),
                        SessionEvent::Ended { .. } => {}
                    }
                    self.activity_signature = None;
                    self.next_activity_attempt = Instant::now();
                }
            }
        } else if self.sessions.active().is_some() {
            let reason = if !self.config.game_identity.enabled {
                "the identity was disabled"
            } else if process.is_none() {
                "the monitored process is no longer running"
            } else {
                "the session was stopped manually"
            };
            self.end_session(now_ms, reason).await;
        }

        let running = process.is_some();
        let pid = process.as_ref().map(|process| process.pid);
        let session_started = self.sessions.active().map(|session| session.started_at_ms);
        let session_ended = self
            .sessions
            .last_ended()
            .and_then(|session| session.ended_at_ms);
        let session_count = self.sessions.total_sessions();
        let session_state = self.session_state_label();
        let identity_id = identity.id.clone();
        let game_name = identity.game_name.clone();
        let process_name = identity.process_name.clone();
        let enabled = self.config.game_identity.enabled;
        let discord_configured = !self.effective_discord().application_id.is_empty();
        let medal = self.medal.clone();
        let capture = self.capture.clone();
        let active = self.sessions.active().is_some();

        self.update_status(|status| {
            status.process.running = running;
            status.process.pid = pid;
            status.process.name = Some(process_name.clone());
            status.process.last_checked_at = Some(now_ms);
            status.process.session_started_at = session_started;
            status.process.session_pid = pid;
            if session_ended.is_some() {
                status.process.session_ended_at = session_ended;
            }
            status.process.session_count = session_count;

            status.identity.identity_id = identity_id;
            status.identity.game_name = game_name;
            status.identity.process_name = process_name;
            status.identity.enabled = enabled;
            status.identity.process_running = running;
            status.identity.process_pid = pid;
            status.identity.session_state = session_state;
            status.identity.session_started_at = session_started;
            status.identity.session_ended_at = session_ended;
            status.identity.session_count = session_count;
            status.identity.discord_configured = discord_configured;
            status.identity.discord_connected = status.discord.connected;
            status.identity.medal = medal;
            status.identity.capture = capture;
            status.identity.state = if !enabled {
                IdentityState::Disabled
            } else if active {
                IdentityState::SessionActive
            } else if running {
                IdentityState::ProcessRunning
            } else {
                IdentityState::Armed
            };
        });
    }

    fn session_state_label(&self) -> String {
        match self.sessions.state() {
            crate::game_identity::SessionState::Idle => "idle",
            crate::game_identity::SessionState::Running => "running",
            crate::game_identity::SessionState::Stopping => "stopping",
        }
        .to_string()
    }

    async fn end_session(&mut self, now_ms: i64, reason: &str) {
        if let Some(SessionEvent::Ended {
            duration_seconds, ..
        }) = self.sessions.stop(now_ms)
        {
            logging::info(
                "identity",
                format!("Game session ended after {duration_seconds}s because {reason}"),
            );
        }
        self.clear_presence().await;
    }

    async fn reconcile_connection(&mut self, now: Instant) {
        let wants_presence = self.config.presence_enabled
            && self.config.detection.auto_detection
            && self.config.game_identity.enabled
            && self.sessions.active().is_some()
            && !self.effective_discord().application_id.is_empty();

        if !wants_presence {
            if self.ipc.is_some() {
                self.clear_presence().await;
            }
            return;
        }

        let connection_closed = self.ipc.as_ref().is_some_and(|ipc| ipc.is_closed());
        if connection_closed {
            self.ipc = None;
            self.activity_signature = None;
            self.next_connect_attempt = Some(now + DISCONNECT_RETRY);
            self.update_status(|status| {
                status.discord.connected = false;
                status.discord.connected_at = None;
                status.discord.user_name = None;
                status.discord.last_error = Some("Discord IPC connection closed".into());
                status.presence.active = false;
                status.presence.last_error = Some("Discord IPC connection closed".into());
                status.identity.discord_connected = false;
                status.identity.last_error = Some("Discord IPC connection closed".into());
            });
            logging::warn("discord", "Discord IPC connection was closed");
        }

        if self.ipc.is_none() {
            if self
                .next_connect_attempt
                .is_some_and(|attempt| now < attempt)
            {
                return;
            }
            self.connect_discord(now).await;
        }

        if self.ipc.is_some() && now >= self.next_activity_attempt {
            self.publish_activity(now).await;
        }
    }

    async fn connect_discord(&mut self, now: Instant) {
        let application_id = self.effective_discord().application_id;
        if application_id.is_empty() {
            self.next_connect_attempt = Some(now + CONNECT_RETRY);
            self.update_status(|status| {
                status.discord.connected = false;
                status.discord.last_error = Some("Application ID is not configured".into());
                status.presence.last_error = Some("Application ID is not configured".into());
                status.identity.discord_configured = false;
                status.identity.discord_connected = false;
            });
            return;
        }

        match DiscordIpc::connect(&application_id).await {
            Ok(ipc) => {
                let username = ipc.username().map(ToString::to_string);
                let pipe = ipc.pipe_index();
                logging::info(
                    "discord",
                    format!("Handshake verified on discord-ipc-{pipe}"),
                );
                self.ipc = Some(ipc);
                self.next_connect_attempt = None;
                self.activity_signature = None;
                self.next_activity_attempt = Instant::now();
                let connected_at = chrono::Utc::now().timestamp_millis();
                self.update_status(|status| {
                    status.discord.connected = true;
                    status.discord.application_id = Some(application_id);
                    status.discord.connected_at = Some(connected_at);
                    status.discord.user_name = username;
                    status.discord.last_error = None;
                    status.presence.last_error = None;
                    status.identity.discord_configured = true;
                    status.identity.discord_connected = true;
                    status.identity.last_error = None;
                });
            }
            Err(error) => {
                if matches!(error, crate::discord::ipc::DiscordError::NoPipe) {
                    logging::debug("discord", "Discord IPC pipe not available yet");
                } else {
                    logging::warn("discord", format!("Could not connect to Discord: {error}"));
                }
                self.next_connect_attempt = Some(now + CONNECT_RETRY);
                let message = error.to_string();
                self.update_status(|status| {
                    status.discord.connected = false;
                    status.discord.connected_at = None;
                    status.discord.user_name = None;
                    status.discord.last_error = Some(message.clone());
                    status.presence.active = false;
                    status.presence.last_error = Some(message.clone());
                    status.identity.discord_connected = false;
                    status.identity.last_error = Some(message);
                });
            }
        }
    }

    async fn publish_activity(&mut self, now: Instant) {
        let Some(session) = self.sessions.active().cloned() else {
            return;
        };
        let discord = self.effective_discord();

        let signature = format!(
            "{}:{}",
            serde_json::to_string(&discord).unwrap_or_default(),
            session.started_at_ms
        );
        if self.activity_signature.as_deref() == Some(signature.as_str()) {
            return;
        }

        let activity = build_activity(&discord, session.started_at_ms);
        let result = {
            let Some(ipc) = self.ipc.as_ref() else {
                return;
            };
            if ipc.is_closed() {
                return;
            }
            ipc.set_activity(activity).await
        };
        match result {
            Ok(_) => {
                self.activity_signature = Some(signature);
                self.sessions.mark_presence_published(true);
                self.next_activity_attempt = Instant::now() + ACTIVITY_RETRY;
                let updated_at = chrono::Utc::now().timestamp_millis();
                self.update_status(|status| {
                    status.presence.active = true;
                    status.presence.updated_at = Some(updated_at);
                    status.presence.last_error = None;
                    status.identity.last_error = None;
                });
                logging::info("presence", "Game Identity Rich Presence published");
            }
            Err(error) => {
                let fatal = matches!(
                    error,
                    crate::discord::ipc::DiscordError::Closed
                        | crate::discord::ipc::DiscordError::Io(_)
                        | crate::discord::ipc::DiscordError::Timeout
                        | crate::discord::ipc::DiscordError::Protocol(_)
                );
                logging::warn("presence", format!("SET_ACTIVITY failed: {error}"));
                self.next_activity_attempt = now + ACTIVITY_RETRY;
                let message = error.to_string();
                self.update_status(|status| {
                    status.presence.active = false;
                    status.presence.last_error = Some(message.clone());
                    status.identity.last_error = Some(message.clone());
                });
                if fatal {
                    if let Some(ipc) = self.ipc.take() {
                        ipc.close().await;
                    }
                    self.sessions.mark_presence_published(false);
                    self.activity_signature = None;
                    self.next_connect_attempt = Some(now + DISCONNECT_RETRY);
                    self.update_status(|status| {
                        status.discord.connected = false;
                        status.discord.connected_at = None;
                        status.discord.user_name = None;
                        status.discord.last_error = Some(message.clone());
                        status.identity.discord_connected = false;
                    });
                }
            }
        }
    }

    async fn clear_presence(&mut self) {
        if let Some(ipc) = self.ipc.take() {
            match timeout(Duration::from_secs(2), ipc.clear_activity()).await {
                Ok(Ok(_)) => logging::debug("presence", "CLEAR_ACTIVITY acknowledged"),
                Ok(Err(error)) => {
                    logging::warn("presence", format!("CLEAR_ACTIVITY failed: {error}"))
                }
                Err(_) => logging::warn("presence", "CLEAR_ACTIVITY timed out"),
            }
            ipc.close().await;
        }
        self.sessions.mark_presence_published(false);
        self.activity_signature = None;
        let updated_at = chrono::Utc::now().timestamp_millis();
        self.update_status(|status| {
            status.presence.active = false;
            status.presence.updated_at = Some(updated_at);
            status.discord.connected = false;
            status.discord.connected_at = None;
            status.discord.user_name = None;
            status.identity.discord_connected = false;
        });
    }

    async fn apply_config(&mut self) {
        let new_config = self
            .config_store
            .read()
            .map(|config| config.clone())
            .unwrap_or_default();
        let old = self.config.clone();
        let process_changed =
            old.game_identity.process_name != new_config.game_identity.process_name;
        let identity_changed = old.game_identity != new_config.game_identity;
        let effective_old = {
            let mut discord = old.game_identity.discord.clone();
            if discord.application_id.is_empty() {
                discord.application_id = old.discord.application_id.clone();
            }
            discord
        };
        let effective_new = {
            let mut discord = new_config.game_identity.discord.clone();
            if discord.application_id.is_empty() {
                discord.application_id = new_config.discord.application_id.clone();
            }
            discord
        };
        let app_id_changed = effective_old.application_id != effective_new.application_id;
        let discord_changed = effective_old != effective_new;
        let auto_changed = old.detection.auto_detection != new_config.detection.auto_detection;
        let now_ms = chrono::Utc::now().timestamp_millis();

        self.config = new_config.clone();
        logging::set_level(new_config.log_level);

        if process_changed || !new_config.game_identity.enabled {
            if self.sessions.active().is_some() {
                self.end_session(
                    now_ms,
                    if !new_config.game_identity.enabled {
                        "the identity was disabled"
                    } else {
                        "the monitored process changed"
                    },
                )
                .await;
            }
            self.next_process_check = Instant::now();
        }

        if auto_changed && !new_config.detection.auto_detection {
            if self.sessions.active().is_some() {
                self.end_session(now_ms, "monitoring was paused").await;
            }
            self.update_status(|status| status.monitor.paused = true);
        } else if auto_changed {
            self.next_process_check = Instant::now();
            self.update_status(|status| status.monitor.paused = false);
        }

        if app_id_changed || !new_config.presence_enabled || identity_changed {
            self.clear_presence().await;
            self.next_connect_attempt = None;
        }
        if discord_changed {
            self.activity_signature = None;
            self.next_activity_attempt = Instant::now();
        }

        let identity = IdentityDefinition::from_config(&new_config.game_identity);
        self.update_status(|status| {
            status.monitor.interval_ms = new_config.detection.interval_ms;
            status.monitor.paused = !new_config.detection.auto_detection;
            status.presence.enabled = new_config.presence_enabled;
            status.identity.enabled = new_config.game_identity.enabled;
            status.identity.identity_id = identity.id.clone();
            status.identity.game_name = identity.game_name.clone();
            status.identity.process_name = identity.process_name.clone();
            status.identity.discord_configured = !effective_new.application_id.is_empty();
        });
    }

    async fn shutdown(&mut self) {
        let now_ms = chrono::Utc::now().timestamp_millis();
        if self.sessions.active().is_some() {
            self.end_session(now_ms, "ABJ is shutting down").await;
        }
        self.clear_presence().await;
        self.update_status(|status| {
            status.monitor.running = false;
            status.monitor.paused = false;
            status.presence.active = false;
            status.discord.connected = false;
            status.identity.session_state = "idle".into();
            status.identity.discord_connected = false;
        });
    }

    fn update_status(&self, update: impl FnOnce(&mut RuntimeStatus)) {
        let snapshot = {
            let Ok(mut status) = self.status_store.write() else {
                return;
            };
            update(&mut status);
            status.clone()
        };
        let _ = self.app.emit("abj://status", snapshot);
    }

    fn emit_status(&self) {
        if let Ok(status) = self.status_store.read() {
            let _ = self.app.emit("abj://status", status.clone());
        }
    }
}
