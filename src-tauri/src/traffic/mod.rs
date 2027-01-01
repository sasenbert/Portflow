mod decode;
mod etw;
use crate::capture::Flow;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Instant,
};
pub type Rates = HashMap<Flow, [u64; 2]>;
type Counters = Arc<Mutex<Rates>>;
pub struct Meter {
    pub trace: Option<ferrisetw::trace::UserTrace>,
    counts: Counters,
    last: Instant,
}
impl Meter {
    pub fn start() -> Self {
        let counts = Counters::default();
        Self {
            trace: etw::start(counts.clone()),
            counts,
            last: Instant::now(),
        }
    }
    pub fn sample(&mut self) -> Rates {
        let mut rates = std::mem::take(&mut *self.counts.lock().unwrap());
        let seconds = self.last.elapsed().as_secs_f64();
        self.last = Instant::now();
        for rate in rates.values_mut().flatten() {
            *rate = (*rate as f64 / seconds).round() as u64;
        }
        rates
    }
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "Requires an elevated terminal"]
    fn udp_etw_loopback() {
        let mut meter = super::Meter::start();
        assert!(meter.trace.is_some(), "ETW failed to start");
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
