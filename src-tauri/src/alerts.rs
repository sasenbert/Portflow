use crate::{capture::Flow, locale::TEXT};
use serde::Serialize;
use std::{
    collections::BTreeSet,
    sync::atomic::{AtomicU64, Ordering},
};

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Notice {
    pub id: u64,
    pub at_ms: u64,
    pub message: String,
}

#[derive(Default)]
pub struct ReadState(pub AtomicU64);

#[tauri::command]
pub fn read_alerts(through: u64, state: tauri::State<'_, ReadState>) {
    state.0.fetch_max(through, Ordering::Relaxed);
}
#[derive(Default)]
pub struct Alerts {
    previous: Option<BTreeSet<(bool, u16)>>,
    busy: bool,
}
impl Alerts {
    pub fn update(&mut self, rows: &[Flow]) -> Vec<String> {
        let ports: BTreeSet<_> = rows
            .iter()
            .filter(|r| r.peer.is_none())
            .map(|r| (r.udp, r.port))
            .collect();
        let mut messages = vec![];
        if let Some(old) = self.previous.replace(ports.clone()) {
            for &(udp, p) in ports.difference(&old) {
                messages.push(
                    TEXT.new_port
                        .replace("{protocol}", if udp { "UDP" } else { "TCP" })
                        .replace("{port}", &p.to_string()),
                );
            }
        }
        let dynamic: BTreeSet<_> = rows
            .iter()
            .filter(|r| r.port >= 49152)
            .map(|r| (r.udp, r.port))
            .collect();
        let busy = [true, false]
            .iter()
            .any(|u| dynamic.iter().filter(|(udp, _)| udp == u).count() >= 13108);
        if busy && !self.busy {
            messages.push(TEXT.pressure.clone());
        }
        self.busy = busy;
        messages
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reports_changes_and_threshold_once() {
        let mut alerts = Alerts::default();
        let base = Flow {
            pid: 1,
            udp: false,
            local: std::net::Ipv4Addr::LOCALHOST.into(),
            port: 80,
            peer: None,
            remote: 0,
        };
        assert!(alerts.update(&[base]).is_empty());
        let next = Flow {
            port: 25565,
            ..base
        };
        assert_eq!(alerts.update(&[base, next]), ["New TCP port 25565"]);
        assert!(alerts.update(&[base, next]).is_empty());
        let busy: Vec<_> = (49152..=65535)
            .map(|port| Flow {
                port,
                peer: Some(base.local),
                ..base
            })
            .collect();
        assert_eq!(alerts.update(&busy).len(), 1);
        assert!(alerts.update(&busy).is_empty());
    }
}
