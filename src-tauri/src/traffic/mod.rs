mod decode;
mod etw;
use crate::capture::Flow;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
pub type Rates = HashMap<Flow, [u64; 2]>;
type Counters = Arc<Mutex<Rates>>;
const RETRY_DELAY: Duration = Duration::from_secs(10);

pub struct Meter {
    name: Option<String>,
    trace: Option<etw::Session>,
    counts: Counters,
    last: Instant,
    retry_at: Option<Instant>,
    error: Option<String>,
}
impl Meter {
    pub fn start() -> Self {
        Self::with_name(
            crate::access::elevated()
                .then(etw::session_name)
                .transpose(),
        )
    }

    fn with_name(name: std::io::Result<Option<String>>) -> Self {
        let (name, error) = match name {
            Ok(name) => (name, None),
            Err(error) => (None, Some(error.to_string())),
        };
        let mut meter = Self {
            name,
            trace: None,
            counts: Counters::default(),
            last: Instant::now(),
            retry_at: None,
            error,
        };
        meter.start_trace();
        meter
    }

    fn start_trace(&mut self) {
        let Some(name) = &self.name else { return };
        self.counts = Counters::default();
        self.last = Instant::now();
        match etw::Session::start(name, self.counts.clone()) {
            Ok(trace) => {
                self.trace = Some(trace);
                self.error = None;
                self.retry_at = None;
            }
            Err(error) => self.schedule_retry(error),
        }
    }

    fn schedule_retry(&mut self, error: String) {
        self.error = Some(error);
        self.retry_at = Some(Instant::now() + RETRY_DELAY);
    }

    pub fn live(&self) -> bool {
        self.trace.is_some()
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    pub fn sample(&mut self) -> Rates {
        if self.trace.as_ref().is_some_and(etw::Session::finished) {
            let stopped = self.trace.take().unwrap().stop();
            self.schedule_retry(
                stopped
                    .err()
                    .unwrap_or_else(|| crate::locale::TEXT.etw_processing_ended.clone()),
            );
        }
        if self.retry_at.is_some_and(|retry| Instant::now() >= retry) {
            self.start_trace();
        }
        if !self.live() {
            return Rates::new();
        }
        let mut rates = std::mem::take(&mut *self.counts.lock().unwrap());
        let seconds = self.last.elapsed().as_secs_f64();
        self.last = Instant::now();
        for rate in rates.values_mut().flatten() {
            *rate = (*rate as f64 / seconds).round() as u64;
        }
        rates
    }
}

impl Drop for Meter {
    fn drop(&mut self) {
        if let Some(trace) = self.trace.take() {
            let _ = trace.stop();
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "Requires an elevated terminal"]
    fn udp_etw_loopback() {
        use ferrisetw::trace::UserTrace;
        let name = format!(
            "de.tenkayro.portflow.Test.{}-{}",
            std::process::id(),
            crate::monitor::unix_ms()
        );
        let (_stale, _) = UserTrace::new()
            .named(name.clone())
            .start()
            .expect("create test-owned stale session");
        let mut meter = super::Meter::with_name(Ok(Some(name)));
        assert!(meter.live(), "ETW failed to start: {:?}", meter.error());
        let sender = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let receiver = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let target = receiver.local_addr().unwrap();
        let port = sender.local_addr().unwrap().port();
        for _ in 0..4 {
            sender.send_to(&[0; 512], target).unwrap();
            receiver.recv_from(&mut [0; 512]).unwrap();
        }
        std::thread::sleep(std::time::Duration::from_secs(3));
        let sample = meter.sample();
        assert!(sample.iter().any(|(f, r)| f.udp
            && f.pid == std::process::id()
            && f.port == port
            && f.remote == target.port()
            && r[1] > 0));
        assert!(sample.iter().any(|(f, r)| f.udp
            && f.pid == std::process::id()
            && f.port == target.port()
            && f.remote == port
            && r[0] > 0));
    }
}
