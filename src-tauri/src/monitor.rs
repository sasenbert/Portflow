use crate::{
    alerts::Alerts,
    capture::{self, Flow},
    locale::TEXT,
    services,
    traffic::Meter,
    tray::Notifications,
};
use serde::Serialize;
use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};
use tauri::{Emitter, Manager};
use tauri_plugin_notification::NotificationExt;
#[derive(Serialize, Clone)]
struct Row {
    #[serde(flatten)]
    flow: Flow,
    name: String,
    service: Option<&'static str>,
    down: u64,
    up: u64,
}
#[derive(Serialize, Clone)]
struct Frame {
    rows: Vec<Row>,
    live: bool,
    alerts: Vec<String>,
    error: bool,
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
    let mut history = vec![];
    let mut meter = None;
    while !stop.load(Ordering::Relaxed) {
        let visible = !app
            .try_state::<Visibility>()
            .is_some_and(|s| s.hidden.load(Ordering::Relaxed));
        if !visible {
            meter = None;
        }
        let snapshot = capture::snapshot();
        if let Ok(rows) = &snapshot {
            let messages = alerts.update(rows);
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
                history.splice(0..0, messages);
                history.truncate(50);
            }
        }
        if visible {
            let meter = meter.get_or_insert_with(Meter::start);
            let names = capture::names();
            let error = snapshot.is_err();
            let mut flows: HashMap<_, _> = snapshot
                .unwrap_or_default()
                .into_iter()
                .map(|f| (f, [0, 0]))
                .collect();
            flows.extend(meter.sample());
            let rows = flows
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
            let _ = app.emit(
                "network",
                Frame {
                    rows,
                    live: meter.trace.is_some(),
                    alerts: history.clone(),
                    error,
                },
            );
        }
        thread::park_timeout(Duration::from_secs(if visible { 1 } else { 5 }));
    }
}
