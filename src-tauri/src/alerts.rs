use crate::{capture::Flow, locale::TEXT, preferences::Port};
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
    pub attention: bool,
}

pub struct Change {
    pub message: String,
    pub attention: bool,
}

#[derive(Default)]
pub struct ReadState(pub AtomicU64);

#[tauri::command]
pub fn read_alerts(through: u64, state: tauri::State<'_, ReadState>) {
    state.0.fetch_max(through, Ordering::Relaxed);
}

#[derive(Default)]
pub struct Alerts {
    previous: Option<BTreeSet<Port>>,
    busy: bool,
}

impl Alerts {
    pub fn update(&mut self, rows: &[Flow], watched: &[Port]) -> Vec<Change> {
        let ports: BTreeSet<_> = rows
            .iter()
            .filter(|r| r.peer.is_none())
            .map(|r| Port {
                udp: r.udp,
                port: r.port,
            })
            .collect();
        let mut changes = vec![];
        if let Some(old) = &self.previous {
            for port in ports.difference(old) {
                let attention = watched.contains(port);
                changes.push(change(
                    if attention {
                        &TEXT.watched_open
                    } else {
                        &TEXT.new_port
                    },
                    *port,
                    attention,
                ));
            }
            for port in old.difference(&ports) {
                let attention = watched.contains(port);
                changes.push(change(
                    if attention {
                        &TEXT.watched_closed
                    } else {
                        &TEXT.closed_port
                    },
                    *port,
                    attention,
                ));
            }
        }
        self.previous = Some(ports);
        let dynamic: BTreeSet<_> = rows
            .iter()
            .filter(|r| r.port >= 49152)
            .map(|r| ((r.udp as usize) * 2 + r.local.is_ipv6() as usize, r.port))
            .collect();
        let mut buckets = [0; 4];
        for (group, _) in dynamic {
            buckets[group] += 1;
        }
        let busy = buckets.into_iter().any(|count| count >= 13108);
        if busy && !self.busy {
            changes.push(Change {
                message: TEXT.pressure.clone(),
                attention: true,
            });
        }
        self.busy = busy;
        changes
    }
}

fn change(pattern: &str, port: Port, attention: bool) -> Change {
    Change {
        message: pattern
            .replace("{protocol}", if port.udp { "UDP" } else { "TCP" })
            .replace("{port}", &port.port.to_string()),
        attention,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinguishes_activity_watch_changes_and_pressure() {
        let mut alerts = Alerts::default();
        let watch = [Port {
            udp: false,
            port: 25565,
        }];
        let base = Flow {
            pid: 1,
            udp: false,
            local: std::net::Ipv4Addr::LOCALHOST.into(),
            port: 80,
            peer: None,
            remote: 0,
        };
        let next = Flow {
            port: 25565,
            ..base
        };
        assert!(alerts.update(&[next], &watch).is_empty());
        let changes = alerts.update(&[base], &watch);
        assert_eq!(changes.len(), 2);
        assert!(!changes[0].attention);
        assert!(changes[1].attention);
        assert_eq!(
            changes[1].message,
            "Watched TCP port 25565 is no longer bound"
        );
        assert!(alerts.update(&[base, next], &watch)[0].attention);
        assert!(alerts.update(&[base, next], &watch).is_empty());
        let busy: Vec<_> = (49152..=65535)
            .map(|port| Flow {
                port,
                peer: Some(base.local),
                ..base
            })
            .collect();
        let changes = alerts.update(&busy, &[]);
        assert_eq!(changes.iter().filter(|change| change.attention).count(), 1);
        assert!(alerts.update(&busy, &[]).is_empty());
    }
}
