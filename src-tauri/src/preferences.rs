use crate::{monitor::Visibility, storage::DataDir};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path, sync::Mutex, time::Duration};
use tauri::{AppHandle, Manager, State};

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Sampling {
    #[default]
    Live,
    Reduced,
}

impl Sampling {
    pub fn interval(self) -> Duration {
        Duration::from_secs(match self {
            Self::Live => 1,
            Self::Reduced => 3,
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
pub struct Port {
    pub udp: bool,
    pub port: u16,
}

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Preferences {
    pub sampling: Sampling,
    pub watched_ports: Vec<Port>,
}

impl Preferences {
    fn validate(&mut self) -> Result<(), &'static str> {
        self.watched_ports.sort_unstable();
        self.watched_ports.dedup();
        if self.watched_ports.len() > 32 || self.watched_ports.iter().any(|entry| entry.port == 0) {
            return Err("ports");
        }
        Ok(())
    }
}

pub struct MonitorPreferences(Mutex<Preferences>);

impl MonitorPreferences {
    pub fn load(root: &Path) -> Self {
        let saved = fs::read(root.join("monitor-settings.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Preferences>(&bytes).ok())
            .and_then(|mut value| {
                value.validate().ok()?;
                Some(value)
            });
        Self(Mutex::new(saved.unwrap_or_default()))
    }

    pub fn get(&self) -> Preferences {
        self.0.lock().unwrap().clone()
    }

    fn save(&self, root: &Path, mut preferences: Preferences) -> Result<Preferences, &'static str> {
        preferences.validate()?;
        let mut current = self.0.lock().unwrap();
        let pending = root.join("monitor-settings.tmp");
        let bytes = serde_json::to_vec_pretty(&preferences).map_err(|_| "save")?;
        fs::write(&pending, bytes).map_err(|_| "save")?;
        fs::rename(pending, root.join("monitor-settings.json")).map_err(|_| "save")?;
        *current = preferences.clone();
        Ok(preferences)
    }
}

#[tauri::command]
pub fn monitor_preferences(settings: State<'_, MonitorPreferences>) -> Preferences {
    settings.get()
}

#[tauri::command]
pub async fn save_monitor_preferences(
    app: AppHandle,
    preferences: Preferences,
) -> Result<Preferences, &'static str> {
    let updated = app
        .state::<MonitorPreferences>()
        .save(&app.state::<DataDir>().root, preferences)?;
    app.state::<Visibility>().worker.unpark();
    Ok(updated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_saved_preferences_and_rejects_invalid_watches() {
        let root = std::env::temp_dir().join(format!(
            "portflow-preferences-{}-{}",
            std::process::id(),
            crate::monitor::unix_ms()
        ));
        fs::create_dir(&root).unwrap();
        let state = MonitorPreferences::load(&root);
        assert_eq!(state.get().sampling.interval(), Duration::from_secs(1));
        let port = Port {
            udp: false,
            port: 8080,
        };
        state
            .save(
                &root,
                Preferences {
                    sampling: Sampling::Reduced,
                    watched_ports: vec![port, port],
                },
            )
            .unwrap();
        let saved = MonitorPreferences::load(&root).get();
        assert_eq!(saved.sampling.interval(), Duration::from_secs(3));
        assert_eq!(saved.watched_ports.len(), 1);
        assert!(
            state
                .save(
                    &root,
                    Preferences {
                        watched_ports: vec![Port {
                            udp: false,
                            port: 0
                        }],
                        ..saved
                    }
                )
                .is_err()
        );
        assert_eq!(MonitorPreferences::load(&root).get().watched_ports.len(), 1);
        state.save(&root, Preferences::default()).unwrap();
        assert!(
            MonitorPreferences::load(&root)
                .get()
                .watched_ports
                .is_empty()
        );
        fs::remove_dir_all(&root).unwrap();
    }
}
