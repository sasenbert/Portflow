use crate::locale::TEXT;
use std::sync::atomic::{AtomicBool, Ordering};
#[derive(Default)]
pub struct Notifications(pub AtomicBool);
use tauri::{
    Manager,
    menu::{CheckMenuItem, Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
pub fn show(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let config = &app.config().app.windows[0];
        let result = tauri::WebviewWindowBuilder::from_config(&app, config).and_then(|b| b.build());
        if let Ok(window) = result {
            let _ = window.set_focus();
            let state = app.state::<crate::monitor::Visibility>();
            state
                .hidden
                .store(false, std::sync::atomic::Ordering::Relaxed);
            state.worker.unpark();
        }
    });
}
pub fn install(app: &tauri::App) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", &TEXT.open, true, None::<&str>)?;
    let exit = MenuItem::with_id(app, "exit", &TEXT.exit, true, None::<&str>)?;
    let notifications = CheckMenuItem::with_id(
        app,
        "notifications",
        &TEXT.notifications,
        true,
        false,
        None::<&str>,
    )?;
    TrayIconBuilder::new()
        .icon(app.default_window_icon().unwrap().clone())
        .tooltip(crate::project::PRODUCT)
        .menu(&Menu::with_items(app, &[&open, &notifications, &exit])?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show(app),
            "exit" => app.exit(0),
            "notifications" => {
                app.state::<Notifications>()
                    .0
                    .fetch_xor(true, Ordering::Relaxed);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                show(tray.app_handle())
            }
        })
        .build(app)?;
    Ok(())
}
