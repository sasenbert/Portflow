mod recording;

use crate::monitor::{Row, unix_ms};
use recording::Recording;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
    time::Instant,
};
use tauri::{AppHandle, Emitter, Manager};

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
enum EndReason {
    #[default]
    Stopped,
    AppExit,
    TimeLimit,
    SizeLimit,
    WriteError,
}

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Report {
    folder: PathBuf,
    log: PathBuf,
    started_at_ms: u64,
    app_version: String,
    elevated: bool,
    bytes: u64,
    duration_ms: u64,
    end_reason: EndReason,
    samples: u64,
    capture_errors: u64,
    traffic_samples: u64,
    alerts: u64,
    peak_ports: usize,
    peak_connections: usize,
    peak_down: u64,
    peak_up: u64,
}

#[derive(Serialize)]
pub(crate) struct Sample<'a> {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub at_ms: u64,
    pub window_visible: bool,
    pub capture_error: Option<&'a str>,
    pub traffic_available: bool,
    pub traffic_error: Option<&'a str>,
    pub rows: &'a [Row],
    pub alerts: &'a [String],
}

#[derive(Default)]
struct Session {
    root: PathBuf,
    revision: u64,
    recording: Option<Recording>,
    report: Option<Report>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    revision: u64,
    started_at_ms: Option<u64>,
    report: Option<Report>,
}

impl Session {
    fn status(&self) -> Status {
        Status {
            revision: self.revision,
            started_at_ms: self.recording.as_ref().map(|r| r.report.started_at_ms),
            report: self.report.clone(),
        }
    }

    fn finish(&mut self, reason: EndReason) {
        if let Some(recording) = self.recording.take() {
            let report = recording.finish(reason);
            if let Ok(bytes) = serde_json::to_vec(&report) {
                let pending = self.root.join("latest-report.tmp");
                if fs::write(&pending, bytes).is_ok() {
                    let _ = fs::rename(pending, self.root.join("latest-report.json"));
                }
            }
            self.report = Some(report);
            self.revision += 1;
        }
    }
}

pub struct Diagnostics(Mutex<Session>);

impl Diagnostics {
    pub fn new(data: &Path) -> Self {
        let root = data.join("diagnostics");
        let report = load_latest(&root);
        Self(Mutex::new(Session {
            root,
            report,
            ..Session::default()
        }))
    }

    pub fn active(&self) -> bool {
        self.0.lock().unwrap().recording.is_some()
    }

    pub fn sample(&self, app: &AppHandle, captured: Instant, sample: &Sample<'_>) {
        let mut state = self.0.lock().unwrap();
        if let Some(recording) = &mut state.recording
            && captured >= recording.started
            && let Some(reason) = recording.sample(sample)
        {
            state.finish(reason);
            let status = state.status();
            drop(state);
            let _ = app.emit("diagnostics", status);
        }
    }

    pub fn shutdown(&self) {
        self.0.lock().unwrap().finish(EndReason::AppExit);
    }
}

fn load_latest(root: &Path) -> Option<Report> {
    let bytes = fs::read(root.join("latest-report.json")).ok()?;
    let mut report: Report = serde_json::from_slice(&bytes).ok()?;
    let name = report.folder.file_name()?.to_str()?;
    let (time, index) = name.split_once('-')?;
    if time.parse::<u64>().ok()? != report.started_at_ms || index.parse::<u64>().is_err() {
        return None;
    }
    report.folder = root.join(name);
    report.log = report.folder.join("network.jsonl");
    report.log.is_file().then_some(report)
}

#[tauri::command]
pub fn diagnostics_status(app: AppHandle) -> Status {
    app.state::<Diagnostics>().0.lock().unwrap().status()
}

#[tauri::command]
pub async fn start_diagnostics(app: AppHandle) -> Result<Status, ()> {
    let diagnostics = app.state::<Diagnostics>();
    let status = {
        let mut state = diagnostics.0.lock().unwrap();
        if state.recording.is_none() {
            state.recording = Some(
                Recording::start(
                    &state.root,
                    &app.package_info().version.to_string(),
                    unix_ms(),
                )
                .map_err(|_| ())?,
            );
            state.revision += 1;
        }
        state.status()
    };
    app.state::<crate::monitor::Visibility>().worker.unpark();
    Ok(status)
}

#[tauri::command]
pub async fn stop_diagnostics(app: AppHandle) -> Status {
    let diagnostics = app.state::<Diagnostics>();
    let mut state = diagnostics.0.lock().unwrap();
    state.finish(EndReason::Stopped);
    state.status()
}

#[tauri::command]
pub async fn open_diagnostics_folder(app: AppHandle) -> Result<(), ()> {
    let diagnostics = app.state::<Diagnostics>();
    let folder = diagnostics
        .0
        .lock()
        .unwrap()
        .report
        .as_ref()
        .map(|r| r.folder.clone());
    open::that_detached(folder.ok_or(())?).map_err(|_| ())
}
