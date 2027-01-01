use crate::{
    alerts::{Alerts, Notice, ReadState},
    capture::{self, Flow},
    diagnostics::{Diagnostics, Sample},
    locale::TEXT,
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
    let mut alert_id = 0;
    let diagnostics = app.state::<Diagnostics>();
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
        let snapshot = capture::snapshot();
        let at_ms = unix_ms();
        let mut messages = vec![];
        if let Ok(rows) = &snapshot {
            messages = alerts.update(rows);
            if let Some(first) = messages.first() {
                let body = if messages.len() > 1 {
                    TEXT.more
                        .replace("{first}", first)
                        .replace("{count}", &(messages.len() - 1).to_string())
                } else {
                    first.clone()
                };
                if app.state::<Notifications>().0.load(Ordering::Relaxed) {
                    let _ = app
                        .notification()
                        .builder()
                        .title(crate::project::PRODUCT)
                        .body(body)
                        .show();
                }
                alert_id += messages.len() as u64;
                let keep = messages.len().min(50);
                for (offset, message) in messages.iter().rev().take(keep).enumerate().rev() {
                    history.push_front(Notice {
                        id: alert_id - offset as u64,
                        at_ms,
                        message: message.clone(),
                    });
                }
                history.truncate(50);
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
            let live = meter.as_ref().is_some_and(|meter| meter.trace.is_some());
            if let Some(meter) = &mut meter {
                flows.extend(meter.sample());
            }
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
                        rows: &rows,
                        alerts: &messages,
                    },
                );
            }
            if visible {
                let _ = app.emit(
                    "network",
                    Frame {
                        rows,
                        live,
                        alerts: history.iter().cloned().collect(),
                        read_alert_through: app.state::<ReadState>().0.load(Ordering::Relaxed),
                        error,
                    },
                );
            }
        }
        thread::park_timeout(Duration::from_secs(if visible { 1 } else { 5 }));
    }
}
