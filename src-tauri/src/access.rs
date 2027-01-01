use crate::storage::DataDir;
use std::{
    os::windows::ffi::OsStrExt,
    ptr::{null, null_mut},
    sync::atomic::{AtomicBool, Ordering},
};
use tauri::{AppHandle, State};
use windows_sys::{
    Win32::{
        System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize},
        UI::{
            Shell::{IsUserAnAdmin, ShellExecuteW},
            WindowsAndMessaging::SW_SHOWNORMAL,
        },
    },
    core::w,
};
use winreg::{RegKey, enums::HKEY_CURRENT_USER};

const KEY: &str = r"Software\de.tenkayro.portflow";
const VALUE: &str = "RequestAdmin";
const ADMIN_START: &str = "admin-start";

pub fn elevated() -> bool {
    // Queries the effective token; a failed ETW session does not imply missing rights.
    unsafe { IsUserAnAdmin() != 0 }
}
fn preference(data: &DataDir) -> bool {
    if let Some(enabled) = data.read_flag(ADMIN_START) {
        return enabled;
    }
    let enabled = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(KEY)
        .and_then(|key| key.get_value::<u32, _>(VALUE));
    if let Ok(value) = enabled {
        let _ = data.write_flag(ADMIN_START, value == 1);
        value == 1
    } else {
        false
    }
}

#[derive(serde::Serialize)]
pub struct Access {
    elevated: bool,
    always: bool,
}

#[tauri::command]
pub fn status(data: State<'_, DataDir>) -> Access {
    Access {
        elevated: elevated(),
        always: preference(&data),
    }
}

#[tauri::command]
pub fn set_admin_start(data: State<'_, DataDir>, enabled: bool) -> Result<(), ()> {
    data.write_flag(ADMIN_START, enabled).map_err(|_| ())
}

// Only launch this executable. Never forward a path or arguments from the webview.
fn request() -> Result<(), ()> {
    let path: Vec<_> = std::env::current_exe()
        .map_err(|_| ())?
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect();
    // SAFETY: strings are nul terminated and alive until ShellExecuteW returns.
    unsafe {
        let initialized = CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32) >= 0;
        let result = ShellExecuteW(
            null_mut(),
            w!("runas"),
            path.as_ptr(),
            w!("--admin-restart"),
            null(),
            SW_SHOWNORMAL,
        );
        if initialized {
            CoUninitialize();
        }
        if result as isize > 32 {
            Ok(())
        } else {
            Err(())
        }
    }
}
pub fn auto_start(data: &DataDir) -> bool {
    !cfg!(debug_assertions)
        && !crate::instance::handoff()
        && !elevated()
        && preference(data)
        && request().is_ok()
}

// Installation and elevation both close the app. Never run them concurrently.
#[derive(Default)]
pub struct Action(AtomicBool);
pub struct Guard<'a>(&'a AtomicBool);
impl Action {
    pub fn begin(&self) -> Result<Guard<'_>, ()> {
        self.0
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map_err(|_| ())?;
        Ok(Guard(&self.0))
    }
}
impl Drop for Guard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release)
    }
}

#[tauri::command]
pub async fn restart_admin(app: AppHandle, action: State<'_, Action>) -> Result<(), ()> {
    if elevated() {
        return Ok(());
    }
    let _guard = action.begin()?;
    tauri::async_runtime::spawn_blocking(request)
        .await
        .map_err(|_| ())??;
    app.exit(0);
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn exclusive_exit_actions() {
        let action = super::Action::default();
        let guard = action.begin().unwrap();
        assert!(action.begin().is_err());
        drop(guard);
        assert!(action.begin().is_ok());
    }
}
