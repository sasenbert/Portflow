use super::{Counters, decode};
use ferrisetw::{
    native::EvntraceNativeError,
    provider::{Provider, ProviderBuilder, kernel_providers::TCP_IP_PROVIDER},
    trace::*,
};
use std::{
    io,
    thread::{self, JoinHandle},
};
use windows_sys::Win32::System::RemoteDesktop::ProcessIdToSessionId;

const UDP_IP_GUID: u128 = 0xbf3a50c5_a9c9_4988_a005_2df0b7c80f80;

pub fn session_name() -> io::Result<String> {
    let mut session = 0;
    // SAFETY: Windows writes one session ID to the supplied pointer.
    if unsafe { ProcessIdToSessionId(std::process::id(), &mut session) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(format!("de.tenkayro.portflow.Network.Session-{session}"))
}

pub struct Session {
    trace: KernelTrace,
    consumer: JoinHandle<Result<(), TraceError>>,
}

impl Session {
    pub fn start(name: &str, counts: Counters) -> Result<Self, String> {
        let start = || {
            // The TCP/IP kernel flag enables both TCP and UDP event classes.
            KernelTrace::new()
                .named(name.to_owned())
                .enable(with_counters(
                    Provider::kernel(&TCP_IP_PROVIDER),
                    counts.clone(),
                    false,
                ))
                .enable(with_counters(
                    Provider::by_guid(UDP_IP_GUID),
                    counts.clone(),
                    true,
                ))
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
            .spawn(move || KernelTrace::process_from_handle(handle))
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

fn with_counters(builder: ProviderBuilder, counts: Counters, udp: bool) -> Provider {
    builder
        .add_callback(move |record, locator| {
            if let Some((flow, index, bytes)) = decode::event(record, locator, udp) {
                let mut map = counts.lock().unwrap();
                if map.len() < 65536 || map.contains_key(&flow) {
                    map.entry(flow).or_default()[index] += u64::from(bytes);
                }
            }
        })
        .build()
}
