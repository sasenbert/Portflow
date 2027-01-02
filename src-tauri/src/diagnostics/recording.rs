use super::{EndReason, Report, Sample};
use serde::Serialize;
use std::{
    fs::{self, File},
    io::{self, Write},
    path::Path,
    time::{Duration, Instant},
};

const MAX_BYTES: u64 = 32 * 1024 * 1024;
const MAX_DURATION: Duration = Duration::from_secs(30 * 60);

pub(super) struct Recording {
    pub started: Instant,
    pub report: Report,
    file: File,
}

impl Recording {
    pub fn start(root: &Path, version: &str, timestamp: u64) -> io::Result<Self> {
        fs::create_dir_all(root)?;
        let folder = (0..)
            .map(|index| root.join(format!("{timestamp}-{index}")))
            .find_map(|folder| match fs::create_dir(&folder) {
                Ok(()) => Some(Ok(folder)),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => None,
                Err(error) => Some(Err(error)),
            })
            .unwrap()?;
        let log = folder.join("network.jsonl");
        let mut file = File::create(&log)?;
        let elevated = crate::access::elevated();
        let header = serde_json::json!({
            "type": "start",
            "schema": 1,
            "app_version": version,
            "platform": "Windows",
            "started_at_ms": timestamp,
            "elevated": elevated,
            "rate_unit": "B/s"
        });
        let bytes = encode(&header)?;
        file.write_all(&bytes)?;
        Ok(Self {
            started: Instant::now(),
            report: Report {
                folder,
                log,
                started_at_ms: timestamp,
                app_version: version.to_owned(),
                elevated,
                bytes: bytes.len() as u64,
                ..Report::default()
            },
            file,
        })
    }

    pub fn sample(&mut self, data: &Sample<'_>) -> Option<EndReason> {
        if self.started.elapsed() >= MAX_DURATION {
            return Some(EndReason::TimeLimit);
        }
        let Ok(line) = encode(data) else {
            return Some(EndReason::WriteError);
        };
        // Leave room for the final summary.
        if self.report.bytes + line.len() as u64 > MAX_BYTES - 4096 {
            return Some(EndReason::SizeLimit);
        }
        if self.file.write_all(&line).is_err() {
            return Some(EndReason::WriteError);
        }
        self.report.bytes += line.len() as u64;
        self.report.samples += 1;
        self.report.capture_errors += u64::from(data.capture_error.is_some());
        self.report.alerts += data.alerts.len() as u64;
        let ports = data
            .rows
            .iter()
            .filter(|row| row.flow.peer.is_none())
            .count();
        self.report.peak_ports = self.report.peak_ports.max(ports);
        self.report.peak_connections = self.report.peak_connections.max(data.rows.len() - ports);
        if data.traffic_available {
            self.report.traffic_samples += 1;
            let (mut down, mut up) = (0u64, 0u64);
            for row in data.rows {
                down = down.saturating_add(row.down);
                up = up.saturating_add(row.up);
            }
            self.report.peak_down = self.report.peak_down.max(down);
            self.report.peak_up = self.report.peak_up.max(up);
        }
        None
    }

    pub fn finish(mut self, reason: EndReason) -> Report {
        self.report.duration_ms = self.started.elapsed().as_millis() as u64;
        self.report.end_reason = reason;
        if matches!(reason, EndReason::WriteError) {
            // The last failed write may have left an incomplete JSON line on disk.
            let _ = self.file.set_len(self.report.bytes);
            return self.report;
        }
        let footer = serde_json::json!({
            "type": "summary",
            "duration_ms": self.report.duration_ms,
            "end_reason": reason,
            "samples": self.report.samples,
            "capture_errors": self.report.capture_errors,
            "traffic_samples": self.report.traffic_samples,
            "alerts": self.report.alerts,
            "peak_ports": self.report.peak_ports,
            "peak_connections": self.report.peak_connections,
            "peak_down": self.report.peak_down,
            "peak_up": self.report.peak_up
        });
        match encode(&footer).and_then(|line| {
            self.file.write_all(&line)?;
            self.file.sync_data()?;
            Ok(line.len() as u64)
        }) {
            Ok(bytes) => self.report.bytes += bytes,
            Err(_) => {
                let _ = self.file.set_len(self.report.bytes);
                self.report.end_reason = EndReason::WriteError;
            }
        }
        self.report
    }
}

fn encode(value: &impl Serialize) -> io::Result<Vec<u8>> {
    let mut line = serde_json::to_vec(value)?;
    line.push(b'\n');
    Ok(line)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_parseable_log_and_counts_failed_snapshots() {
        let timestamp = crate::monitor::unix_ms();
        let root = std::env::temp_dir().join(format!(
            "portflow-diagnostics-test-{}-{timestamp}",
            std::process::id()
        ));
        let mut recording = Recording::start(&root, "1.0.0", timestamp).unwrap();
        let alerts = vec!["New TCP port 8080".to_owned()];
        let sample = Sample {
            kind: "sample",
            at_ms: timestamp,
            window_visible: false,
            capture_error: Some("Access denied"),
            traffic_available: false,
            traffic_error: Some("ETW session already exists"),
            rows: &[],
            alerts: &alerts,
        };
        assert!(recording.sample(&sample).is_none());
        let mut session = super::super::Session {
            root: root.clone(),
            recording: Some(recording),
            ..Default::default()
        };
        session.finish(EndReason::Stopped);
        let report = super::super::load_latest(&root).expect("finished recording can be reopened");
        assert_eq!(report.samples, 1);
        let log = fs::read_to_string(&report.log).unwrap();
        fs::remove_dir_all(&root).unwrap();
        let lines: Vec<serde_json::Value> = log
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0]["schema"], 1);
        assert_eq!(lines[1]["alerts"][0], "New TCP port 8080");
        assert_eq!(lines[1]["traffic_error"], "ETW session already exists");
        assert_eq!(lines[2]["capture_errors"], 1);
        assert_eq!(lines[2]["traffic_samples"], 0);
        assert_eq!(report.bytes, log.len() as u64);
    }
}
