use super::{Counters, decode};
use ferrisetw::{native::EvntraceNativeError, provider::Provider, trace::*};
use std::{
    io,
    thread::{self, JoinHandle},
};
use windows_sys::Win32::System::RemoteDesktop::ProcessIdToSessionId;

pub fn session_name() -> io::Result<String> {
    let mut session = 0;
    // SAFETY: Windows writes one session ID to the supplied pointer.
    if unsafe { ProcessIdToSessionId(std::process::id(), &mut session) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(format!("de.tenkayro.portflow.Network.Session-{session}"))
}

pub struct Session {
    trace: UserTrace,
    consumer: JoinHandle<Result<(), TraceError>>,
}

impl Session {
    pub fn start(name: &str, counts: Counters) -> Result<Self, String> {
        let start = || {
            let counts = counts.clone();
            let network = Provider::by_guid(0x7dd42a49_5329_4832_8dfd_43d979153a88)
                .add_callback(move |record, locator| {
                    if let Some((flow, index, bytes)) = decode::event(record, locator) {
                        let mut map = counts.lock().unwrap();
                        if map.len() < 65536 || map.contains_key(&flow) {
                            map.entry(flow).or_default()[index] += u64::from(bytes);
                        }
                    }
                })
                .build();
            UserTrace::new()
                .named(name.to_owned())
                .enable(network)
                .start()
        };

        // Portflow holds the instance mutex for this Windows session while owning this name.
        // Another login can still be using the old machine-wide name, so leave that one alone.
        let (trace, handle) = match start() {
            Err(TraceError::EtwNativeError(EvntraceNativeError::AlreadyExist)) => {
                ferrisetw::stop_trace_by_name(name).map_err(|error| error.to_string())?;
                start()
            }
            result => result,
        }
        .map_err(|error| error.to_string())?;

        let consumer = thread::Builder::new()
            .name("portflow-etw".into())
            .spawn(move || UserTrace::process_from_handle(handle))
            .map_err(|error| error.to_string())?;
        Ok(Self { trace, consumer })
    }

    pub fn finished(&self) -> bool {
        self.consumer.is_finished()
    }

    pub fn stop(self) -> Result<(), String> {
        let closed = self.trace.close();
        if closed.is_ok() || self.consumer.is_finished() {
            self.consumer
                .join()
                .map_err(|_| crate::locale::TEXT.etw_processing_ended.clone())?
                .map_err(|error| error.to_string())?;
        }
        closed.map(|_| ()).map_err(|error| error.to_string())
    }
}
