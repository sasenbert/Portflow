#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod access;
mod alerts;
mod capture;
mod diagnostics;
mod health;
mod instance;
mod locale;
mod monitor;
mod preferences;
mod project;
mod services;
mod storage;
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
    let data = storage::DataDir::resolve().expect(&locale::TEXT.startup);
    if access::auto_start(&data) {
        return;
    }
    data.prepare_webview().expect(&locale::TEXT.startup);
    updates::migrate_cache(&data);
    let diagnostics = diagnostics::Diagnostics::new(&data.root);
    let notifications = tray::Notifications::load(&data);
    let monitor_preferences = preferences::MonitorPreferences::load(&data.root);
    let app = tauri::Builder::default()
        .manage(data)
        .manage(access::Action::default())
        .manage(notifications)
        .manage(monitor_preferences)
        .manage(health::Jobs::default())
        .manage(alerts::ReadState::default())
        .manage(diagnostics)
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(updates::Pending::default())
        .invoke_handler(tauri::generate_handler![
            access::status,
            access::set_admin_start,
            access::restart_admin,
            project::open_project,
            storage::data_folder,
            storage::open_data_folder,
            alerts::read_alerts,
            preferences::monitor_preferences,
            preferences::save_monitor_preferences,
            health::health_check,
            health::test_connection,
            health::open_network_settings,
            health::dns::clear_dns_cache,
            diagnostics::diagnostics_status,
            diagnostics::start_diagnostics,
            diagnostics::stop_diagnostics,
            diagnostics::open_diagnostics_folder,
            updates::check_update,
            updates::install_update
        ])
        .setup(|app| {
            tray::install(app)?;
            app.state::<storage::DataDir>().window(app.handle())?;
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
            handle.state::<diagnostics::Diagnostics>().shutdown();
        }
    });
}
