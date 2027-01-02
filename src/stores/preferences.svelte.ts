import { invoke } from "@tauri-apps/api/core"

export type PortWatch = { udp: boolean; port: number }
type Preferences = { sampling: "live" | "reduced"; watchedPorts: PortWatch[] }

export const monitorPreferences = $state({
  value: null as Preferences | null,
  pending: false,
  error: false,
})

export async function loadPreferences() {
  if (monitorPreferences.value || monitorPreferences.pending) return
  monitorPreferences.pending = true
  monitorPreferences.error = false
  try {
    monitorPreferences.value = await invoke<Preferences>("monitor_preferences")
  } catch {
    monitorPreferences.error = true
  } finally {
    monitorPreferences.pending = false
  }
}

export async function savePreferences(preferences: Preferences) {
  monitorPreferences.pending = true
  monitorPreferences.error = false
  try {
    monitorPreferences.value = await invoke<Preferences>("save_monitor_preferences", {
      preferences,
    })
    return true
  } catch {
    monitorPreferences.error = true
    return false
  } finally {
    monitorPreferences.pending = false
  }
}
