mod counters;
pub(crate) mod dns;
mod interfaces;
mod probe;

use crate::{capture::tcp_states, monitor::unix_ms};
use serde::{Deserialize, Serialize};
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tauri::State;

#[derive(Default)]
pub struct Jobs {
    sample: Arc<Mutex<()>>,
    probe: Arc<Mutex<()>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthCheck {
    at_ms: u64,
    duration_ms: u64,
    adapters: Option<Vec<interfaces::Adapter>>,
    adapter_error: Option<u32>,
    default_routes: Option<Vec<interfaces::Route>>,
    route_error: Option<u32>,
    tcp: [Option<counters::TcpCounters>; 2],
    socket_states: Option<tcp_states::Overview>,
    socket_error: Option<i32>,
}

fn check() -> HealthCheck {
    let start = Instant::now();
    let before = interfaces::adapters();
    let tcp = counters::read();
    std::thread::sleep(Duration::from_secs(3));
    let tcp = counters::compare(tcp, counters::read());
    let mut adapters = interfaces::adapters();
    if let (Ok(before), Ok(after)) = (&before, &mut adapters) {
        interfaces::compare(before, after);
    }
    let duration_ms = start.elapsed().as_millis() as u64;
    if let Ok(adapters) = &mut adapters {
        interfaces::add_addresses(adapters);
    }
    let routes = interfaces::default_routes();
    let states = tcp_states::snapshot();
    HealthCheck {
        at_ms: unix_ms(),
        duration_ms,
        adapter_error: adapters.as_ref().err().copied(),
        adapters: adapters.ok(),
        route_error: routes.as_ref().err().copied(),
        default_routes: routes.ok(),
        tcp,
        socket_error: states.as_ref().err().and_then(std::io::Error::raw_os_error),
        socket_states: states.ok(),
    }
}

#[tauri::command]
pub async fn health_check(jobs: State<'_, Jobs>) -> Result<HealthCheck, &'static str> {
    let job = jobs.sample.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = job.try_lock().map_err(|_| "busy")?;
        Ok(check())
    })
    .await
    .map_err(|_| "failed")?
}

#[tauri::command]
pub async fn test_connection(
    jobs: State<'_, Jobs>,
    host: String,
    port: u16,
) -> Result<probe::Probe, &'static str> {
    let (host, port) = probe::target(host, port)?;
    let job = jobs.probe.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = job.try_lock().map_err(|_| "busy")?;
        Ok(probe::run(host, port))
    })
    .await
    .map_err(|_| "failed")?
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SettingsPage {
    Network,
    Adapters,
    Proxy,
    Vpn,
    Help,
}

#[tauri::command]
pub async fn open_network_settings(page: SettingsPage) -> Result<(), ()> {
    let target = match page {
        SettingsPage::Network => "ms-settings:network-status",
        SettingsPage::Adapters => "ms-settings:network-advancedsettings",
        SettingsPage::Proxy => "ms-settings:network-proxy",
        SettingsPage::Vpn => "ms-settings:network-vpn",
        SettingsPage::Help => {
            "https://support.microsoft.com/en-us/windows/experience/connectivity-networking/fix-wi-fi-connection-issues-in-windows"
        }
    };
    open::that_detached(target).map_err(|_| ())
}

#[cfg(test)]
mod tests {
    #[test]
    fn windows_supplies_health_tables_and_counters() {
        let check = super::check();
        assert!(check.adapters.is_some(), "{:?}", check.adapter_error);
        assert!(check.default_routes.is_some(), "{:?}", check.route_error);
        assert!(check.tcp[0].is_some());
        assert!(check.socket_states.is_some(), "{:?}", check.socket_error);
    }
}
