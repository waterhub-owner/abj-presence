use std::sync::{atomic::AtomicBool, Arc, RwLock};

use serde::Serialize;

use crate::{config::AppConfig, engine::EngineHandle, game_identity::IdentitySnapshot};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessStatus {
    pub running: bool,
    pub pid: Option<u32>,
    pub name: Option<String>,
    pub last_checked_at: Option<i64>,
    pub session_started_at: Option<i64>,
    pub session_ended_at: Option<i64>,
    pub session_pid: Option<u32>,
    pub session_count: u64,
}

impl Default for ProcessStatus {
    fn default() -> Self {
        Self {
            running: false,
            pid: None,
            name: None,
            last_checked_at: None,
            session_started_at: None,
            session_ended_at: None,
            session_pid: None,
            session_count: 0,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscordStatus {
    pub connected: bool,
    pub application_id: Option<String>,
    pub connected_at: Option<i64>,
    pub last_error: Option<String>,
    pub user_name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PresenceStatus {
    pub enabled: bool,
    pub active: bool,
    pub updated_at: Option<i64>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorStatus {
    pub running: bool,
    pub paused: bool,
    pub interval_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeStatus {
    pub process: ProcessStatus,
    pub discord: DiscordStatus,
    pub presence: PresenceStatus,
    pub monitor: MonitorStatus,
    pub identity: IdentitySnapshot,
    pub version: String,
}

impl RuntimeStatus {
    pub fn new(version: String, config: &AppConfig) -> Self {
        Self {
            process: ProcessStatus::default(),
            discord: DiscordStatus::default(),
            presence: PresenceStatus {
                enabled: config.presence_enabled,
                active: false,
                updated_at: None,
                last_error: None,
            },
            monitor: MonitorStatus {
                running: true,
                paused: !config.detection.auto_detection,
                interval_ms: config.detection.interval_ms,
            },
            identity: IdentitySnapshot::placeholder(&config.game_identity),
            version,
        }
    }
}

pub struct AppState {
    pub config: Arc<RwLock<AppConfig>>,
    pub status: Arc<RwLock<RuntimeStatus>>,
    pub engine: EngineHandle,
    pub shutdown_started: AtomicBool,
}

impl AppState {
    pub fn new(
        config: Arc<RwLock<AppConfig>>,
        status: Arc<RwLock<RuntimeStatus>>,
        engine: EngineHandle,
    ) -> Self {
        Self {
            config,
            status,
            engine,
            shutdown_started: AtomicBool::new(false),
        }
    }

    pub fn config_snapshot(&self) -> AppConfig {
        self.config
            .read()
            .map(|config| config.clone())
            .unwrap_or_default()
    }

    pub fn status_snapshot(&self) -> RuntimeStatus {
        self.status
            .read()
            .map(|status| status.clone())
            .unwrap_or_else(|_| RuntimeStatus::new("1.0.0".into(), &AppConfig::default()))
    }
}
