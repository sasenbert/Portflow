use std::{
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    ptr::{null, null_mut},
};
use windows_sys::{
    Win32::{
        Foundation::{LocalFree, WAIT_ABANDONED, WAIT_OBJECT_0},
        Security::{
            Authorization::{
                ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
            },
            SECURITY_ATTRIBUTES,
        },
        System::Threading::{
            CreateEventExW, CreateMutexExW, EVENT_MODIFY_STATE, INFINITE,
            SYNCHRONIZATION_SYNCHRONIZE, SetEvent, WaitForSingleObject,
        },
    },
    core::w,
};

pub fn handoff() -> bool {
    std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--admin-restart")
}

pub struct Instance {
    _lock: OwnedHandle,
    wake: Option<OwnedHandle>,
}

fn activation_event() -> Option<OwnedHandle> {
    // A standard process may ask an elevated window to show itself. No IPC payload.
    unsafe {
        let mut descriptor = null_mut();
        if ConvertStringSecurityDescriptorToSecurityDescriptorW(
            w!("D:(A;;0x00100002;;;IU)S:(ML;;NW;;;ME)"),
            SDDL_REVISION_1,
            &mut descriptor,
            null_mut(),
        ) == 0
        {
            return None;
        }
        let attrs = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: descriptor,
            bInheritHandle: 0,
        };
        let event = CreateEventExW(
            &attrs,
            w!("Local\\de.tenkayro.portflow.show"),
            0,
            EVENT_MODIFY_STATE | SYNCHRONIZATION_SYNCHRONIZE,
        );
        LocalFree(descriptor);
        (!event.is_null()).then(|| OwnedHandle::from_raw_handle(event))
    }
}

fn acquire(name: *const u16, timeout: u32) -> Option<OwnedHandle> {
    // The main thread owns the mutex until process exit, including tray-only operation.
    unsafe {
        let handle = CreateMutexExW(null(), name, 0, SYNCHRONIZATION_SYNCHRONIZE);
        if handle.is_null() {
            return None;
        }
        let lock = OwnedHandle::from_raw_handle(handle);
        matches!(
            WaitForSingleObject(handle, timeout),
            WAIT_ABANDONED | WAIT_OBJECT_0
        )
        .then_some(lock)
    }
}

pub fn enter() -> Option<Instance> {
    let wake = activation_event();
    let timeout = if handoff() { 15000 } else { 0 };
    match acquire(w!("Local\\de.tenkayro.portflow.instance"), timeout) {
        Some(lock) => Some(Instance { _lock: lock, wake }),
        None => {
            if let Some(event) = wake {
                unsafe {
                    SetEvent(event.as_raw_handle());
                }
            }
            None
        }
    }
}

impl Instance {
    pub fn listen(&mut self, app: tauri::AppHandle) {
        let Some(event) = self.wake.take() else {
            return;
        };
        std::thread::spawn(move || {
            while unsafe { WaitForSingleObject(event.as_raw_handle(), INFINITE) } == WAIT_OBJECT_0 {
                crate::tray::show(&app);
            }
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::{process::Command, sync::mpsc};

    #[test]
    fn rejects_second_process() {
        let name = w!("Local\\de.tenkayro.portflow.test.process");
        if std::env::var_os("PORTFLOW_TEST_SECOND").is_some() {
            assert!(acquire(name, 0).is_none());
            return;
        }
        let _lock = acquire(name, 0).unwrap();
        let child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "instance::tests::rejects_second_process"])
            .env("PORTFLOW_TEST_SECOND", "1")
            .output()
            .unwrap();
        assert!(child.status.success());
        assert!(String::from_utf8_lossy(&child.stdout).contains("1 passed"));
    }

    #[test]
    fn handoff_waits_for_the_previous_owner() {
        let (ready, rx) = mpsc::channel();
        let (release, wait) = mpsc::channel();
        let owner = std::thread::spawn(move || {
            let _lock = acquire(w!("Local\\de.tenkayro.portflow.test.handoff"), 0).unwrap();
            ready.send(()).unwrap();
            wait.recv().unwrap();
        });
        rx.recv().unwrap();
        let name = w!("Local\\de.tenkayro.portflow.test.handoff");
        assert!(acquire(name, 0).is_none());
        release.send(()).unwrap();
        let _lock = acquire(name, 3000).unwrap();
        owner.join().unwrap();
        assert!(activation_event().is_some());
    }
}
