mod github;
mod owner;
#[cfg(test)]
mod verification;
use std::{sync::Mutex, time::Duration};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

#[derive(Default)]
pub struct Pending(Mutex<Option<Update>>);

pub fn migrate_cache(data: &crate::storage::DataDir) {
    if let Some(legacy) = data.legacy_dir() {
        owner::migrate_cache(legacy, &data.root.join("cache"));
    }
}

#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<Option<String>, &'static str> {
    let client = github::client()?;
    let cache = app.state::<crate::storage::DataDir>().root.join("cache");
    let repo = owner::lookup(&client, Some(&cache)).await?;
    let Some(info) = github::latest(&client, &repo, &app.package_info().version).await? else {
        return Ok(None);
    };
    let version = info.version.to_string();
    let handle = app.clone();
    let updater = app
        .updater_builder()
        .endpoints(vec![github::api(&repo).parse().map_err(|_| "invalid")?])
        .map_err(|_| "invalid")?
        .timeout(Duration::from_secs(180))
        .restart_after_install(true)
        .on_before_exit(move || {
            handle.state::<crate::monitor::Worker>().stop();
            handle.state::<crate::diagnostics::Diagnostics>().shutdown();
            handle.cleanup_before_exit();
        })
        .build()
        .map_err(|_| "invalid")?;
    let update = updater
        .restore_update(serde_json::json!({
            "version":version,"url":info.url,"signature":info.signature.trim()
        }))
        .map_err(|_| "invalid")?
        .ok_or("invalid")?;
    *app.state::<Pending>().0.lock().map_err(|_| "invalid")? = Some(update);
    Ok(Some(version))
}

#[tauri::command]
pub async fn install_update(app: AppHandle, version: String) -> Result<(), &'static str> {
    let _guard = app.state::<crate::access::Action>();
    let _action = _guard.begin().map_err(|_| "install")?;
    let update = app
        .state::<Pending>()
        .0
        .lock()
        .map_err(|_| "invalid")?
        .take()
        .filter(|u| u.version == version)
        .ok_or("invalid")?;
    let mut downloaded = 0u64;
    let mut last = 0;
    let bytes = update
        .download(
            |chunk, total| {
                downloaded += chunk as u64;
                if let Some(size) = total.filter(|s| *s > 0) {
                    let percent = (downloaded * 100 / size).min(100);
                    if percent > last {
                        last = percent;
                        let _ = app.emit("update-progress", percent);
                    }
                }
            },
            || {},
        )
        .await
        .map_err(|_| "download")?;
    let _ = app.emit("update-installing", ());
    update.install(bytes).map_err(|_| "install")
}
