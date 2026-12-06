use std::{
    path::Path,
    process::Command,
    time::{Duration, Instant},
};

use serde::Serialize;
use serde_json::json;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

use crate::{
    autostart,
    config::{self, AppConfig, GameIdentityConfig},
    detection::ProcessDetector,
    discord::{
        activity::build_activity,
        ipc::{probe_pipe, DiscordError, DiscordIpc},
    },
    game_identity::{IdentitySnapshot, MedalIntegration},
    logging,
    state::{AppState, RuntimeStatus},
    tray,
};

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TestStatus {
    Passed,
    Failed,
    Unavailable,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TestResult {
    pub id: String,
    pub label: String,
    pub status: TestStatus,
    pub detail: String,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub tauri_version: String,
    pub build_profile: String,
    pub platform: String,
    pub architecture: String,
    pub data_dir: String,
    pub log_dir: String,
    pub license: String,
}

fn make_result(
    id: &str,
    label: &str,
    status: TestStatus,
    detail: impl Into<String>,
    started: Instant,
) -> TestResult {
    TestResult {
        id: id.into(),
        label: label.into(),
        status,
        detail: detail.into(),
        duration_ms: started.elapsed().as_millis().min(u64::MAX as u128) as u64,
    }
}

async fn persist_config(
    app: &AppHandle,
    state: &AppState,
    config: AppConfig,
) -> Result<AppConfig, String> {
    let config = config.normalized().map_err(|error| error.to_string())?;
    config::save(&config)?;
    if let Ok(mut current) = state.config.write() {
        *current = config.clone();
    }
    logging::set_level(config.log_level);
    let _ = app.emit("abj://config", config.clone());
    state.engine.notify_config_changed().await;
    Ok(config)
}

#[tauri::command]
pub fn get_config(state: State<'_, AppState>) -> AppConfig {
    state.config_snapshot()
}

#[tauri::command]
pub async fn save_config(
    app: AppHandle,
    state: State<'_, AppState>,
    config: AppConfig,
) -> Result<AppConfig, String> {
    persist_config(&app, state.inner(), config).await
}

#[tauri::command]
pub async fn reset_config(app: AppHandle, state: State<'_, AppState>) -> Result<AppConfig, String> {
    let mut config = AppConfig::default();
    config.start_with_windows = autostart::status().enabled;
    persist_config(&app, state.inner(), config).await
}

#[tauri::command]
pub fn get_status(state: State<'_, AppState>) -> RuntimeStatus {
    state.status_snapshot()
}

#[tauri::command]
pub async fn set_presence_enabled(
    app: AppHandle,
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<RuntimeStatus, String> {
    let mut config = state.config_snapshot();
    config.presence_enabled = enabled;
    persist_config(&app, state.inner(), config).await?;
    if let Ok(mut status) = state.status.write() {
        status.presence.enabled = enabled;
    }
    Ok(state.status_snapshot())
}

#[tauri::command]
pub async fn set_auto_detection(
    app: AppHandle,
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<RuntimeStatus, String> {
    let mut config = state.config_snapshot();
    config.detection.auto_detection = enabled;
    persist_config(&app, state.inner(), config).await?;
    if let Ok(mut status) = state.status.write() {
        status.monitor.paused = !enabled;
    }
    Ok(state.status_snapshot())
}

#[tauri::command]
pub async fn set_detection_interval(
    app: AppHandle,
    state: State<'_, AppState>,
    interval_ms: u64,
) -> Result<RuntimeStatus, String> {
    let mut config = state.config_snapshot();
    config.detection.interval_ms = interval_ms;
    let config = persist_config(&app, state.inner(), config).await?;
    if let Ok(mut status) = state.status.write() {
        status.monitor.interval_ms = config.detection.interval_ms;
    }
    Ok(state.status_snapshot())
}

#[tauri::command]
pub fn get_autostart_status() -> autostart::AutostartStatus {
    autostart::status()
}

#[tauri::command]
pub async fn set_autostart(
    app: AppHandle,
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<autostart::AutostartStatus, String> {
    let status = autostart::set_enabled(enabled)?;
    let mut config = state.config_snapshot();
    config.start_with_windows = status.enabled;
    persist_config(&app, state.inner(), config).await?;
    Ok(status)
}

#[tauri::command]
pub fn get_logs(limit: usize) -> Vec<logging::LogEntry> {
    logging::entries(limit.clamp(1, 1_000))
}

#[tauri::command]
pub fn clear_logs() -> Result<(), String> {
    logging::clear()
}

#[tauri::command]
pub fn open_logs_folder() -> Result<(), String> {
    open_folder(&config::log_dir())
}

#[tauri::command]
pub fn open_config_folder() -> Result<(), String> {
    open_folder(&config::data_dir())
}

#[tauri::command]
pub fn get_app_info(app: AppHandle) -> AppInfo {
    let package = app.package_info();
    AppInfo {
        name: "ABJ".into(),
        version: package.version.to_string(),
        tauri_version: tauri::VERSION.to_string(),
        build_profile: if cfg!(debug_assertions) {
            "debug".into()
        } else {
            "release".into()
        },
        platform: std::env::consts::OS.into(),
        architecture: std::env::consts::ARCH.into(),
        data_dir: config::data_dir().display().to_string(),
        log_dir: config::log_dir().display().to_string(),
        license: "MIT".into(),
    }
}

#[tauri::command]
pub async fn test_discord_connection(state: State<'_, AppState>) -> Result<TestResult, String> {
    let started = Instant::now();
    let config = state.config_snapshot();
    let application_id = if config.game_identity.discord.application_id.is_empty() {
        config.discord.application_id
    } else {
        config.game_identity.discord.application_id
    };
    if application_id.is_empty() {
        return Ok(make_result(
            "discord_test",
            "Discord connection",
            TestStatus::Unavailable,
            "Configure an Application ID before testing Discord.",
            started,
        ));
    }

    match DiscordIpc::connect(&application_id).await {
        Ok(ipc) => {
            let pipe = ipc.pipe_index();
            let user = ipc.username().unwrap_or("Discord user").to_string();
            ipc.close().await;
            Ok(make_result(
                "discord_test",
                "Discord connection",
                TestStatus::Passed,
                format!("Handshake verified on discord-ipc-{pipe} as {user}."),
                started,
            ))
        }
        Err(DiscordError::NoPipe) => Ok(make_result(
            "discord_test",
            "Discord connection",
            TestStatus::Unavailable,
            "No Discord IPC pipe is available. Start Discord and try again.",
            started,
        )),
        Err(error) => Ok(make_result(
            "discord_test",
            "Discord connection",
            TestStatus::Failed,
            error.to_string(),
            started,
        )),
    }
}

#[tauri::command]
pub async fn preview_activity(state: State<'_, AppState>) -> Result<TestResult, String> {
    const PREVIEW_SECONDS: u64 = 15;
    let started = Instant::now();
    if state.status_snapshot().identity.session_state == "running" {
        return Ok(make_result(
            "preview",
            "Activity preview",
            TestStatus::Unavailable,
            "A game session is already publishing an activity. End it before previewing.",
            started,
        ));
    }

    let config = state.config_snapshot();
    let mut discord = config.game_identity.discord.clone();
    if discord.application_id.is_empty() {
        discord.application_id = config.discord.application_id.clone();
    }
    if discord.application_id.is_empty() {
        return Ok(make_result(
            "preview",
            "Activity preview",
            TestStatus::Unavailable,
            "Configure an Application ID first.",
            started,
        ));
    }

    match DiscordIpc::connect(&discord.application_id).await {
        Ok(ipc) => {
            let activity = build_activity(&discord, chrono::Utc::now().timestamp_millis());
            match ipc.set_activity(activity).await {
                Ok(_) => {
                    tokio::time::sleep(Duration::from_secs(PREVIEW_SECONDS)).await;
                    let cleared = ipc.clear_activity().await;
                    ipc.close().await;
                    match cleared {
                        Ok(_) => Ok(make_result(
                            "preview",
                            "Activity preview",
                            TestStatus::Passed,
                            format!(
                                "The activity was visible in Discord for {PREVIEW_SECONDS} seconds and then cleared. Check your Discord profile while it runs."
                            ),
                            started,
                        )),
                        Err(error) => Ok(make_result(
                            "preview",
                            "Activity preview",
                            TestStatus::Failed,
                            format!("The activity was published but could not be cleared: {error}"),
                            started,
                        )),
                    }
                }
                Err(error) => {
                    ipc.close().await;
                    Ok(make_result(
                        "preview",
                        "Activity preview",
                        TestStatus::Failed,
                        error.to_string(),
                        started,
                    ))
                }
            }
        }
        Err(DiscordError::NoPipe) => Ok(make_result(
            "preview",
            "Activity preview",
            TestStatus::Unavailable,
            "No Discord IPC pipe is available. Start Discord and try again.",
            started,
        )),
        Err(error) => Ok(make_result(
            "preview",
            "Activity preview",
            TestStatus::Failed,
            error.to_string(),
            started,
        )),
    }
}

#[tauri::command]
pub async fn run_test_suite(state: State<'_, AppState>) -> Result<Vec<TestResult>, String> {
    let config = state.config_snapshot();
    let status = state.status_snapshot();
    let application_id = if config.game_identity.discord.application_id.is_empty() {
        config.discord.application_id.clone()
    } else {
        config.game_identity.discord.application_id.clone()
    };
    let application_id_valid = !application_id.is_empty()
        && application_id
            .chars()
            .all(|character| character.is_ascii_digit())
        && (17..=20).contains(&application_id.len());
    let mut detector = ProcessDetector::new();
    let mut results = Vec::new();

    let started = Instant::now();
    let identity_process = detector.find_named(&config.game_identity.process_name, false);
    if status.monitor.paused {
        results.push(make_result(
            "detection",
            "Process detection",
            TestStatus::Unavailable,
            "The process monitor is paused.",
            started,
        ));
    } else {
        results.push(make_result(
            "detection",
            "Process detection",
            TestStatus::Passed,
            match &identity_process {
                Some(process) => format!(
                    "Process scan completed. {} is running with PID {}.",
                    config.game_identity.process_name, process.pid
                ),
                None => format!(
                    "Process scan completed. {} is not running.",
                    config.game_identity.process_name
                ),
            },
            started,
        ));
    }

    let started = Instant::now();
    let medal = detector.find_medal();
    results.push(make_result(
        "capture",
        "Capture integration",
        if medal.is_some() {
            TestStatus::Passed
        } else {
            TestStatus::Unavailable
        },
        match &medal {
            Some(process) => format!(
                "Medal.exe is running with PID {}. ABJ does not inject into Medal; Medal's own capture handles the recording.",
                process.pid
            ),
            None => "Medal is not running. Desktop/window capture cannot be verified by ABJ.".into(),
        },
        started,
    ));

    let started = Instant::now();
    let discord_process = detector.find_discord();
    results.push(make_result(
        "discord",
        "Discord availability",
        if discord_process.is_some() {
            TestStatus::Passed
        } else {
            TestStatus::Unavailable
        },
        match &discord_process {
            Some(process) => format!(
                "Discord.exe process found with PID {}. This does not verify the IPC handshake.",
                process.pid
            ),
            None => "Discord.exe is not running.".into(),
        },
        started,
    ));

    let started = Instant::now();
    let ipc_probe = probe_pipe().await;
    let ipc_status = match &ipc_probe {
        Ok(_) => TestStatus::Passed,
        Err(DiscordError::NoPipe) if discord_process.is_some() => TestStatus::Failed,
        Err(DiscordError::NoPipe) => TestStatus::Unavailable,
        Err(_) => TestStatus::Failed,
    };
    let ipc_detail = match &ipc_probe {
        Ok(index) => format!("Opened discord-ipc-{index} successfully."),
        Err(DiscordError::NoPipe) if discord_process.is_some() => {
            "Discord.exe is running but no discord-ipc pipe accepted a connection.".into()
        }
        Err(DiscordError::NoPipe) => "Discord is not running, so no IPC pipe is available.".into(),
        Err(error) => error.to_string(),
    };
    results.push(make_result(
        "ipc",
        "IPC transport",
        ipc_status,
        ipc_detail,
        started,
    ));

    let started = Instant::now();
    let mut client = None;
    if application_id.is_empty() {
        results.push(make_result(
            "handshake",
            "Handshake / READY",
            TestStatus::Unavailable,
            "Application ID is not configured.",
            started,
        ));
    } else if !application_id_valid {
        results.push(make_result(
            "handshake",
            "Handshake / READY",
            TestStatus::Failed,
            "Application ID must contain 17 to 20 digits.",
            started,
        ));
    } else {
        match DiscordIpc::connect(&application_id).await {
            Ok(ipc) => {
                let detail = format!(
                    "READY received from discord-ipc-{} as {}.",
                    ipc.pipe_index(),
                    ipc.username().unwrap_or("Discord user")
                );
                client = Some(ipc);
                results.push(make_result(
                    "handshake",
                    "Handshake / READY",
                    TestStatus::Passed,
                    detail,
                    started,
                ));
            }
            Err(DiscordError::NoPipe) => results.push(make_result(
                "handshake",
                "Handshake / READY",
                TestStatus::Unavailable,
                "No Discord IPC pipe is available.",
                started,
            )),
            Err(error) => results.push(make_result(
                "handshake",
                "Handshake / READY",
                TestStatus::Failed,
                error.to_string(),
                started,
            )),
        }
    }

    let started = Instant::now();
    match client.as_ref() {
        Some(ipc) => match ipc
            .set_activity(json!({
                "details": "ABJ test",
                "state": "SET_ACTIVITY probe",
                "instance": false
            }))
            .await
        {
            Ok(_) => results.push(make_result(
                "set_activity",
                "SET_ACTIVITY",
                TestStatus::Passed,
                "Discord acknowledged the probe activity.",
                started,
            )),
            Err(error) => results.push(make_result(
                "set_activity",
                "SET_ACTIVITY",
                TestStatus::Failed,
                error.to_string(),
                started,
            )),
        },
        None => results.push(make_result(
            "set_activity",
            "SET_ACTIVITY",
            TestStatus::Unavailable,
            "A successful handshake is required.",
            started,
        )),
    }

    let started = Instant::now();
    match client.as_ref() {
        Some(ipc) => match ipc.clear_activity().await {
            Ok(_) => results.push(make_result(
                "clear_activity",
                "CLEAR_ACTIVITY",
                TestStatus::Passed,
                "Discord acknowledged the activity removal.",
                started,
            )),
            Err(error) => results.push(make_result(
                "clear_activity",
                "CLEAR_ACTIVITY",
                TestStatus::Failed,
                error.to_string(),
                started,
            )),
        },
        None => results.push(make_result(
            "clear_activity",
            "CLEAR_ACTIVITY",
            TestStatus::Unavailable,
            "A successful handshake is required.",
            started,
        )),
    }

    if let Some(ipc) = client.take() {
        ipc.close().await;
    }

    let started = Instant::now();
    if !application_id_valid {
        results.push(make_result(
            "reconnect",
            "Reconnection",
            TestStatus::Unavailable,
            "A valid Application ID is required.",
            started,
        ));
    } else {
        match DiscordIpc::connect(&application_id).await {
            Ok(ipc) => {
                let pipe = ipc.pipe_index();
                ipc.close().await;
                results.push(make_result(
                    "reconnect",
                    "Reconnection",
                    TestStatus::Passed,
                    format!("Second handshake verified on discord-ipc-{pipe}."),
                    started,
                ));
            }
            Err(DiscordError::NoPipe) => results.push(make_result(
                "reconnect",
                "Reconnection",
                TestStatus::Unavailable,
                "No Discord IPC pipe is available.",
                started,
            )),
            Err(error) => results.push(make_result(
                "reconnect",
                "Reconnection",
                TestStatus::Failed,
                error.to_string(),
                started,
            )),
        }
    }

    state.engine.refresh_presence().await;
    Ok(results)
}

#[tauri::command]
pub async fn check_for_updates(app: AppHandle) -> Result<crate::updates::UpdateInfo, String> {
    let current = app.package_info().version.to_string();
    tauri::async_runtime::spawn_blocking(move || crate::updates::check(&current))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), String> {
    let current = app.package_info().version.to_string();
    let path = tauri::async_runtime::spawn_blocking(move || {
        let info = crate::updates::check(&current)?;
        if !info.update_available {
            return Err("ABJ is already up to date.".to_string());
        }
        let url = info
            .asset_url
            .ok_or_else(|| "The release does not include an installer yet.".to_string())?;
        let name = info
            .asset_name
            .ok_or_else(|| "The release does not include an installer yet.".to_string())?;
        crate::updates::download(&url, &name)
    })
    .await
    .map_err(|error| error.to_string())??;

    std::process::Command::new(&path)
        .arg("/S")
        .spawn()
        .map_err(|error| format!("Could not start the installer: {error}"))?;

    let app_handle = app.clone();
    tauri::async_runtime::spawn(async move {
        crate::quit_cleanly(&app_handle).await;
    });
    Ok(())
}

#[tauri::command]
pub fn list_processes() -> Vec<String> {
    ProcessDetector::new().list_processes()
}

#[tauri::command]
pub fn get_identity(state: State<'_, AppState>) -> IdentitySnapshot {
    state.status_snapshot().identity
}

#[tauri::command]
pub async fn set_identity_enabled(
    app: AppHandle,
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<RuntimeStatus, String> {
    let mut config = state.config_snapshot();
    config.game_identity.enabled = enabled;
    persist_config(&app, state.inner(), config).await?;
    Ok(state.status_snapshot())
}

#[tauri::command]
pub async fn save_identity_config(
    app: AppHandle,
    state: State<'_, AppState>,
    identity: GameIdentityConfig,
) -> Result<AppConfig, String> {
    let mut config = state.config_snapshot();
    config.game_identity = identity;
    persist_config(&app, state.inner(), config).await
}

#[tauri::command]
pub async fn start_identity_session(state: State<'_, AppState>) -> Result<RuntimeStatus, String> {
    if !state.engine.set_manual_session(Some(true)).await {
        return Err("The presence engine is not available".into());
    }
    Ok(state.status_snapshot())
}

#[tauri::command]
pub async fn stop_identity_session(state: State<'_, AppState>) -> Result<RuntimeStatus, String> {
    if !state.engine.set_manual_session(Some(false)).await {
        return Err("The presence engine is not available".into());
    }
    Ok(state.status_snapshot())
}

#[tauri::command]
pub async fn check_medal(state: State<'_, AppState>) -> Result<MedalIntegration, String> {
    if !state.engine.check_integrations().await {
        return Err("The presence engine is not available".into());
    }
    Ok(state.status_snapshot().identity.medal)
}

#[tauri::command]
pub fn open_medal_capture() -> Result<(), String> {
    #[cfg(windows)]
    {
        Command::new("cmd")
            .args(["/C", "start", "", "medal://library?captureSource=desktop"])
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("Could not open Medal: {error}"))
    }
    #[cfg(not(windows))]
    {
        Err("Medal integration is only available on Windows".into())
    }
}

pub async fn toggle_presence_from_tray(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    let mut config = state.config_snapshot();
    config.presence_enabled = !config.presence_enabled;
    persist_config(app, state.inner(), config).await?;
    Ok(())
}

#[tauri::command]
pub fn window_minimize(window: WebviewWindow) -> Result<(), String> {
    window.minimize().map_err(|error| error.to_string())
}

#[tauri::command]
pub fn window_toggle_maximize(window: WebviewWindow) -> Result<bool, String> {
    let maximized = window.is_maximized().map_err(|error| error.to_string())?;
    if maximized {
        window.unmaximize().map_err(|error| error.to_string())?;
    } else {
        window.maximize().map_err(|error| error.to_string())?;
    }
    window.is_maximized().map_err(|error| error.to_string())
}

#[tauri::command]
pub fn window_is_maximized(window: WebviewWindow) -> Result<bool, String> {
    window.is_maximized().map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn window_close(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
) -> Result<(), String> {
    if state.config_snapshot().minimize_to_tray {
        window.hide().map_err(|error| error.to_string())
    } else {
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            crate::quit_cleanly(&app).await;
        });
        Ok(())
    }
}

#[tauri::command]
pub fn window_show(app: AppHandle) -> Result<(), String> {
    tray::show_main_window(&app);
    Ok(())
}

#[tauri::command]
pub async fn quit_app(app: AppHandle) -> Result<(), String> {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        crate::quit_cleanly(&app).await;
    });
    Ok(())
}

fn open_folder(path: &Path) -> Result<(), String> {
    std::fs::create_dir_all(path).map_err(|error| error.to_string())?;
    #[cfg(windows)]
    {
        Command::new("explorer.exe")
            .arg(path)
            .spawn()
            .map(|_| ())
            .map_err(|error| error.to_string())
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Err("Opening folders is only implemented on Windows".into())
    }
}
