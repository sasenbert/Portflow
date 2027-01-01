#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod access;
mod alerts;
mod capture;
mod instance;
mod locale;
mod monitor;
mod project;
mod services;
mod traffic;
mod tray;
mod updates;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use tauri::{Emitter, Manager};
fn main() {
    let Some(mut instance) = instance::enter() else {
        return;
    };
    if access::auto_start() {
        return;
    }
    let app = tauri::Builder::default()
        .manage(access::Action::default())
        .manage(tray::Notifications::default())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(updates::Pending::default())
        .invoke_handler(tauri::generate_handler![
            access::status,
            access::set_admin_start,
            access::restart_admin,
            project::open_project,
            updates::check_update,
            updates::install_update
        ])
        .setup(|app| {
            tray::install(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            let suspend = match event {
                tauri::WindowEvent::Destroyed => true,
                tauri::WindowEvent::Resized(_) => window.is_minimized().unwrap_or(false),
                tauri::WindowEvent::Focused(true) => false,
                _ => return,
            };
            if let Some(state) = window.try_state::<monitor::Visibility>()
                && state.hidden.swap(suspend, Ordering::Relaxed) != suspend
            {
                let _ = window.emit("suspend", suspend);
                state.worker.unpark();
            }
        })
        .build(tauri::generate_context!())
        .expect(&locale::TEXT.startup);
    let handle = app.handle().clone();
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let worker = std::thread::spawn(move || monitor::run(handle, flag));
    app.manage(monitor::Visibility {
        hidden: AtomicBool::new(false),
        worker: worker.thread().clone(),
    });
    app.manage(monitor::Worker::new(stop, worker));
    instance.listen(app.handle().clone());
    app.run(move |handle, event| {
        if let tauri::RunEvent::ExitRequested {
            code: None,
            ref api,
            ..
        } = event
        {
            api.prevent_exit();
        }
        if matches!(event, tauri::RunEvent::Exit) {
            handle.state::<monitor::Worker>().stop();
        }
    });
}
