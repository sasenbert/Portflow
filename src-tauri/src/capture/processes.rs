use std::collections::HashMap;
use windows_sys::Win32::{
    Foundation::{CloseHandle, INVALID_HANDLE_VALUE},
    System::Diagnostics::ToolHelp::*,
};
pub fn names() -> HashMap<u32, String> {
    let mut names = HashMap::from([(4, "System".to_owned())]);
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    // SAFETY: The snapshot handle stays local and entry has the required size.
    unsafe {
        let handle = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if handle != INVALID_HANDLE_VALUE {
            let mut ok = Process32FirstW(handle, &mut entry);
            while ok != 0 {
                let name = entry
                    .szExeFile
                    .split(|c| *c == 0)
                    .next()
                    .unwrap_or_default();
                names.insert(entry.th32ProcessID, String::from_utf16_lossy(name));
                ok = Process32NextW(handle, &mut entry);
            }
            CloseHandle(handle);
        }
    }
    names
}
