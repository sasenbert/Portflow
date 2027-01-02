use crate::{
    alerts::{Alerts, Notice, ReadState},
    capture::{self, Flow},
    diagnostics::{Diagnostics, Sample},
    locale::TEXT,
    preferences::MonitorPreferences,
    services,
    traffic::Meter,
    tray::Notifications,
};
use serde::Serialize;
use std::{
    collections::{HashMap, VecDeque},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant, SystemTime},
};
use tauri::{Emitter, Manager};
use tauri_plugin_notification::NotificationExt;
#[derive(Serialize, Clone)]
pub(crate) struct Row {
    #[serde(flatten)]
    pub flow: Flow,
    name: String,
    service: Option<&'static str>,
    pub down: u64,
    pub up: u64,
}
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Frame {
    rows: Vec<Row>,
    live: bool,
    traffic_error: Option<String>,
    alerts: Vec<Notice>,
    read_alert_through: u64,
    error: bool,
}

pub(crate) fn unix_ms() -> u64 {
    SystemTime::UNIX_EPOCH
        .elapsed()
        .unwrap_or_default()
        .as_millis() as u64
}

pub struct Worker {
    stop: Arc<AtomicBool>,
    worker: std::sync::Mutex<Option<thread::JoinHandle<()>>>,
}
impl Worker {
    pub fn new(stop: Arc<AtomicBool>, worker: thread::JoinHandle<()>) -> Self {
        Self {
            stop,
            worker: std::sync::Mutex::new(Some(worker)),
        }
    }
    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.worker.lock().unwrap().take() {
            thread.thread().unpark();
            let _ = thread.join();
        }
    }
}

pub struct Visibility {
    pub hidden: AtomicBool,
    pub worker: thread::Thread,
}

pub fn run(app: tauri::AppHandle, stop: Arc<AtomicBool>) {
    let mut alerts = Alerts::default();
    let mut history = VecDeque::new();
    let mut important = VecDeque::new();
    let mut alert_id = 0;
    let diagnostics = app.state::<Diagnostics>();
    let preferences = app.state::<MonitorPreferences>();
    let mut meter = None;
    while !stop.load(Ordering::Relaxed) {
        let visible = !app
            .try_state::<Visibility>()
            .is_some_and(|s| s.hidden.load(Ordering::Relaxed));
        if !visible {
            meter = None;
        }
        let captured = Instant::now();
        let recording = diagnostics.active();
        let settings = preferences.get();
        let snapshot = capture::snapshot();
        let at_ms = unix_ms();
        let mut messages = vec![];
        if let Ok(rows) = &snapshot {
            let changes = alerts.update(rows, &settings.watched_ports);
            let mut notices = changes.iter().filter(|change| change.attention);
            if app.state::<Notifications>().0.load(Ordering::Relaxed)
                && let Some(first) = notices.next()
            {
                let additional = notices.count();
                let body = if additional > 0 {
                    TEXT.more
                        .replace("{first}", &first.message)
                        .replace("{count}", &additional.to_string())
                } else {
                    first.message.clone()
                };
                let _ = app
                    .notification()
                    .builder()
                    .title(crate::project::PRODUCT)
                    .body(body)
                    .show();
            }
            for change in changes {
                alert_id += 1;
                let queue = if change.attention {
                    &mut important
                } else {
                    &mut history
                };
                if recording {
                    messages.push(change.message.clone());
                }
                queue.push_front(Notice {
                    id: alert_id,
                    at_ms,
                    message: change.message,
                    attention: change.attention,
                });
                queue.truncate(50);
            }
        }
        if visible || recording {
            if visible {
                meter.get_or_insert_with(Meter::start);
            }
            let names = capture::names();
            let error = snapshot.is_err();
            let capture_error = recording
                .then(|| snapshot.as_ref().err().map(ToString::to_string))
                .flatten();
            let mut flows: HashMap<_, _> = snapshot
                .unwrap_or_default()
                .into_iter()
                .map(|f| (f, [0, 0]))
                .collect();
            if let Some(meter) = &mut meter {
                flows.extend(meter.sample());
            }
            let live = meter.as_ref().is_some_and(Meter::live);
            let traffic_error = meter.as_ref().and_then(Meter::error);
            let rows: Vec<_> = flows
                .into_iter()
                .map(|(flow, [down, up])| Row {
                    name: names
                        .get(&flow.pid)
                        .cloned()
                        .unwrap_or_else(|| TEXT.pid.replace("{pid}", &flow.pid.to_string())),
                    service: services::name(flow.port).or_else(|| services::name(flow.remote)),
                    flow,
                    down,
                    up,
                })
                .collect();
            if recording {
                diagnostics.sample(
                    &app,
                    captured,
                    &Sample {
                        kind: "sample",
                        at_ms,
                        window_visible: visible,
                        capture_error: capture_error.as_deref(),
                        traffic_available: live,
                        traffic_error,
                        rows: &rows,
                        alerts: &messages,
                    },
                );
            }
            if visible {
                let mut alerts: Vec<_> = important.iter().chain(&history).cloned().collect();
                alerts.sort_unstable_by_key(|notice| std::cmp::Reverse(notice.id));
                let _ = app.emit(
                    "network",
                    Frame {
                        rows,
                        live,
                        traffic_error: traffic_error.map(str::to_owned),
                        alerts,
                        read_alert_through: app.state::<ReadState>().0.load(Ordering::Relaxed),
                        error,
                    },
                );
            }
        }
        thread::park_timeout(if visible {
            settings.sampling.interval()
        } else {
            Duration::from_secs(5)
        });
    }
}
