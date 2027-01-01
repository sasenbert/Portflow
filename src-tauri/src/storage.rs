use std::{
    env, fs, io,
    path::{Path, PathBuf},
};
use tauri::{Manager, WebviewWindow, WebviewWindowBuilder};

const DATA_FOLDER: &str = "Portflow Data";
const APP_ID: &str = "de.tenkayro.portflow";

pub struct DataDir {
    pub root: PathBuf,
    legacy: Option<PathBuf>,
}

impl DataDir {
    pub fn resolve() -> io::Result<Self> {
        let exe = env::current_exe()?;
        let install = exe.parent().ok_or(io::ErrorKind::NotFound)?;
        let legacy = env::var_os("LOCALAPPDATA").map(|dir| PathBuf::from(dir).join(APP_ID));
        let nearby = install.join(DATA_FOLDER);
        // Keep the choice stable when restarting with UAC from a protected installation.
        let protected = [
            "ProgramFiles",
            "ProgramFiles(x86)",
            "ProgramW6432",
            "SystemRoot",
        ]
        .iter()
        .filter_map(env::var_os)
        .any(|dir| inside(install, Path::new(&dir)));
        let root = if !protected && writable(&nearby).is_ok() {
            nearby
        } else {
            let fallback = legacy
                .as_ref()
                .ok_or(io::ErrorKind::NotFound)?
                .join(DATA_FOLDER);
            writable(&fallback)?;
            fallback
        };
        // Standalone and debug copies have their own profile and must not move an installed profile.
        let legacy = legacy.filter(|_| install.join("uninstall.exe").is_file());
        Ok(Self { root, legacy })
    }

    pub fn prepare_webview(&self) -> io::Result<()> {
        let webview = self.root.join("webview");
        fs::create_dir_all(&webview)?;
        if let Some(legacy) = &self.legacy {
            let old = legacy.join("EBWebView");
            let new = webview.join("EBWebView");
            if old.is_dir() && !new.exists() {
                let _ = fs::rename(old, new);
            }
        }
        Ok(())
    }

    pub fn legacy_dir(&self) -> Option<&Path> {
        self.legacy.as_deref()
    }

    pub fn window(&self, app: &tauri::AppHandle) -> tauri::Result<WebviewWindow> {
        WebviewWindowBuilder::from_config(app, &app.config().app.windows[0])?
            .data_directory(self.root.join("webview"))
            .build()
    }

    pub fn read_flag(&self, name: &str) -> Option<bool> {
        match fs::read_to_string(self.root.join(format!("{name}.txt")))
            .ok()?
            .trim()
        {
            "1" => Some(true),
            "0" => Some(false),
            _ => None,
        }
    }

    pub fn write_flag(&self, name: &str, enabled: bool) -> io::Result<()> {
        let pending = self.root.join(format!("{name}.tmp"));
        fs::write(&pending, if enabled { "1" } else { "0" })?;
        fs::rename(pending, self.root.join(format!("{name}.txt")))
    }
}

fn inside(path: &Path, base: &Path) -> bool {
    let path = path.to_string_lossy().to_lowercase();
    let base = base.to_string_lossy().to_lowercase();
    Path::new(&path).starts_with(base)
}

fn writable(path: &Path) -> io::Result<()> {
    fs::create_dir_all(path)?;
    let probe = path.join(format!(".write-check-{}", std::process::id()));
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)?;
    drop(file);
    fs::remove_file(probe)
}

#[tauri::command]
pub fn data_folder(data: tauri::State<'_, DataDir>) -> PathBuf {
    data.root.clone()
}

#[tauri::command]
pub async fn open_data_folder(app: tauri::AppHandle) -> Result<(), ()> {
    open::that_detached(&app.state::<DataDir>().root).map_err(|_| ())
}
