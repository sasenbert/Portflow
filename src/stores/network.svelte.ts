import { listen } from "@tauri-apps/api/event"
import { invoke, isTauri } from "@tauri-apps/api/core"
import type { Alert, Frame } from "../types"
import { totals } from "../utils/network"
export const network = $state({
  frame: null as Frame | null,
  paused: false,
  history: [] as ReturnType<typeof totals>[],
  hidden: false,
  alerts: [] as Alert[],
  readAlertThrough: 0,
})
export function readAlerts() {
  const through = network.alerts.find((alert) => alert.attention)?.id ?? 0
  if (through <= network.readAlertThrough) return
  network.readAlertThrough = through
  void invoke("read_alerts", { through }).catch(() => {})
}
function receive(frame: Frame) {
  network.alerts = frame.alerts
  network.readAlertThrough = Math.max(network.readAlertThrough, frame.readAlertThrough)
  if (network.paused) return
  frame.rows.sort(
    (a, b) =>
      a.port - b.port ||
      a.pid - b.pid ||
      a.local.localeCompare(b.local) ||
      a.remote - b.remote ||
      (a.peer ?? "").localeCompare(b.peer ?? ""),
  )
  network.frame = frame
  network.history = [...network.history.slice(-59), totals(frame.rows)]
}
export function connect() {
  const visibility = () => (network.hidden = document.hidden)
  document.addEventListener("visibilitychange", visibility)
  const suspend = isTauri() ? listen<boolean>("suspend", (e) => (network.hidden = e.payload)) : null
  const listener = isTauri() ? listen<Frame>("network", (e) => receive(e.payload)) : null
  return () => {
    document.removeEventListener("visibilitychange", visibility)
    suspend?.then((stop) => stop())
    listener?.then((stop) => stop())
  }
}
