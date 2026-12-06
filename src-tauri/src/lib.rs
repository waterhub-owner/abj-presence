mod autostart;
mod commands;
mod config;
mod detection;
mod discord;
mod engine;
mod game_identity;
mod logging;
mod state;
mod tray;
mod updates;

use std::sync::{atomic::Ordering, Arc, RwLock};

use tauri::{Manager, RunEvent, WindowEvent};
use tokio::sync::mpsc;

use crate::{
    engine::{EngineCommand, EngineHandle},
    state::{AppState, RuntimeStatus},
};

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray::show_main_window(app);
        }))
        .setup(|app| {
            config::ensure_directories().map_err(|error| std::io::Error::other(error))?;
            let migration = config::migrate_legacy_data();
            let (mut config, config_warning) = config::load();
            logging::init(config.log_level, config::log_dir()).map_err(std::io::Error::other)?;
            logging::attach_app(app.handle().clone());
            if let Some(message) = migration {
                logging::info("config", message);
            }
            if let Some(warning) = config_warning {
                logging::warn("config", warning);
            }

            autostart::cleanup_legacy();
            let autostart_status = autostart::status();
            if config.start_with_windows != autostart_status.enabled {
                config.start_with_windows = autostart_status.enabled;
                if let Err(error) = config::save(&config) {
                    logging::warn(
                        "autostart",
                        format!("Could not synchronize configuration: {error}"),
                    );
                }
            }
            if config.start_with_windows {
                if let Err(error) = autostart::set_enabled(true) {
                    logging::warn(
                        "autostart",
                        format!("Could not refresh the autostart entry: {error}"),
                    );
                }
            }

            let version = app.package_info().version.to_string();
            let config_store = Arc::new(RwLock::new(config.clone()));
            let status_store = Arc::new(RwLock::new(RuntimeStatus::new(version.clone(), &config)));
            let (sender, receiver) = mpsc::channel::<EngineCommand>(64);
            let engine = EngineHandle::new(sender);
            app.manage(AppState::new(
                Arc::clone(&config_store),
                Arc::clone(&status_store),
                engine,
            ));

            tray::create_tray(app.handle())?;

            if config.launch_minimized {
                if let Some(window) = app.get_webview_window("main") {
                    window.hide()?;
                }
            }

            tauri::async_runtime::spawn(engine::run(
                app.handle().clone(),
                config_store,
                status_store,
                receiver,
            ));

            logging::info("app", format!("ABJ {version} started"));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_config,
            commands::save_config,
            commands::reset_config,
            commands::get_status,
            commands::set_presence_enabled,
            commands::set_auto_detection,
            commands::set_detection_interval,
            commands::get_autostart_status,
            commands::set_autostart,
            commands::get_logs,
            commands::clear_logs,
            commands::open_logs_folder,
            commands::open_config_folder,
            commands::get_app_info,
            commands::test_discord_connection,
            commands::preview_activity,
            commands::run_test_suite,
            commands::list_processes,
            commands::check_for_updates,
            commands::install_update,
            commands::get_identity,
            commands::set_identity_enabled,
            commands::save_identity_config,
            commands::start_identity_session,
            commands::stop_identity_session,
            commands::check_medal,
            commands::open_medal_capture,
            commands::window_minimize,
            commands::window_toggle_maximize,
            commands::window_is_maximized,
            commands::window_close,
            commands::window_show,
            commands::quit_app,
        ])
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let app = window.app_handle().clone();
                let minimize_to_tray = app.state::<AppState>().config_snapshot().minimize_to_tray;
                if minimize_to_tray {
                    api.prevent_close();
                    let _ = window.hide();
                } else {
                    api.prevent_close();
                    tauri::async_runtime::spawn(async move {
                        quit_cleanly(&app).await;
                    });
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building ABJ")
        .run(|app, event| {
            if let RunEvent::ExitRequested { api, code, .. } = event {
                if code.is_none() {
                    api.prevent_exit();
                    let app = app.clone();
                    tauri::async_runtime::spawn(async move {
                        quit_cleanly(&app).await;
                    });
                }
            }
        });
}

pub async fn quit_cleanly(app: &tauri::AppHandle) {
    let state = app.state::<AppState>();
    if state.shutdown_started.swap(true, Ordering::SeqCst) {
        return;
    }

    logging::info("app", "Shutdown requested; clearing presence");
    state.engine.shutdown().await;
    logging::info("app", "Shutdown complete");
    app.exit(0);
}
