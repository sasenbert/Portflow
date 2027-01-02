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
    use std::{
        io::{Read, Write},
        net::{SocketAddr, TcpListener, TcpStream, UdpSocket},
    };

    fn udp_transfer(address: &str) -> (SocketAddr, SocketAddr) {
        let sender = UdpSocket::bind(address).unwrap();
        let receiver = UdpSocket::bind(address).unwrap();
        let target = receiver.local_addr().unwrap();
        for _ in 0..4 {
            sender.send_to(&[0; 512], target).unwrap();
            receiver.recv_from(&mut [0; 512]).unwrap();
        }
        (sender.local_addr().unwrap(), target)
    }

    fn tcp_transfer(address: &str) -> (SocketAddr, SocketAddr) {
        let listener = TcpListener::bind(address).unwrap();
        let mut sender = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        sender.set_nodelay(true).unwrap();
        let (mut receiver, source) = listener.accept().unwrap();
        sender.write_all(&[0; 2048]).unwrap();
        receiver.read_exact(&mut [0; 2048]).unwrap();
        (source, receiver.local_addr().unwrap())
    }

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
        let udp4 = udp_transfer("127.0.0.1:0");
        let udp6 = udp_transfer("[::1]:0");
        let tcp4 = tcp_transfer("127.0.0.1:0");
        let tcp6 = tcp_transfer("[::1]:0");
        std::thread::sleep(std::time::Duration::from_secs(3));
        let sample = meter.sample();
        let measurements = [
            ("UDP/IPv4", true, udp4),
            ("UDP/IPv6", true, udp6),
            ("TCP/IPv4", false, tcp4),
            ("TCP/IPv6", false, tcp6),
        ]
        .map(|(protocol, udp, (sender, receiver))| {
            let rate = |local: SocketAddr, peer: SocketAddr, direction: usize| {
                sample
                    .get(&crate::capture::Flow {
                        pid: std::process::id(),
                        udp,
                        local: local.ip(),
                        port: local.port(),
                        peer: Some(peer.ip()),
                        remote: peer.port(),
                    })
                    .map_or(0, |rates| rates[direction])
            };
            let sent = rate(sender, receiver, 1);
            let received = rate(receiver, sender, 0);
            println!("{protocol} ETW loopback: sent {sent} B/s, received {received} B/s");
            (protocol, sent, received)
        });
        for (protocol, sent, received) in measurements {
            assert!(sent > 0, "missing {protocol} send rate");
            assert_eq!(sent, received, "mismatched {protocol} receive rate");
        }
    }
}
