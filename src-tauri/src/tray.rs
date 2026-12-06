use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager,
};

use crate::logging;

pub fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

pub fn create_tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "tray_open", "Open ABJ", true, None::<&str>)?;
    let toggle = MenuItem::with_id(
        app,
        "tray_toggle",
        "Enable / disable presence",
        true,
        None::<&str>,
    )?;
    let status = MenuItem::with_id(app, "tray_status", "Show status", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "tray_quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &toggle, &status, &separator, &quit])?;

    let mut builder = TrayIconBuilder::with_id("abj-tray")
        .tooltip("ABJ")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "tray_open" => show_main_window(app),
            "tray_status" => {
                show_main_window(app);
                let _ = app.emit("abj://navigate", "dashboard");
            }
            "tray_toggle" => {
                let app = app.clone();
                tauri::async_runtime::spawn(async move {
                    if let Err(error) = crate::commands::toggle_presence_from_tray(&app).await {
                        logging::warn("tray", format!("Could not toggle presence: {error}"));
                    }
                });
            }
            "tray_quit" => {
                let app = app.clone();
                tauri::async_runtime::spawn(async move {
                    crate::quit_cleanly(&app).await;
                });
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder.build(app)?;
    Ok(())
}
