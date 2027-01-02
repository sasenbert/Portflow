use std::{
    ffi::OsString,
    os::windows::{ffi::OsStringExt, process::CommandExt},
    path::PathBuf,
    process::{Command, Stdio},
};
use windows_sys::Win32::System::{
    SystemInformation::GetSystemDirectoryW, Threading::CREATE_NO_WINDOW,
};

fn system_ipconfig() -> Result<PathBuf, &'static str> {
    let mut buffer = vec![0u16; 260];
    loop {
        // SAFETY: The buffer is writable for the supplied number of UTF-16 code units.
        let length =
            unsafe { GetSystemDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
        if length == 0 {
            return Err("failed");
        }
        if length < buffer.len() {
            return Ok(PathBuf::from(OsString::from_wide(&buffer[..length])).join("ipconfig.exe"));
        }
        buffer.resize(length + 1, 0);
    }
}

#[tauri::command]
pub async fn clear_dns_cache() -> Result<(), &'static str> {
    tauri::async_runtime::spawn_blocking(|| {
        let status = Command::new(system_ipconfig()?)
            .arg("/flushdns")
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(|_| "failed")?;
        if status.success() {
            Ok(())
        } else if crate::access::elevated() {
            Err("failed")
        } else {
            Err("admin")
        }
    })
    .await
    .map_err(|_| "failed")?
}
