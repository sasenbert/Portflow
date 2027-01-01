import { invoke, isTauri } from "@tauri-apps/api/core"
import { listen } from "@tauri-apps/api/event"

export type DiagnosticReport = {
  folder: string
  log: string
  startedAtMs: number
  appVersion: string
  elevated: boolean
  bytes: number
  durationMs: number
  endReason: "stopped" | "appExit" | "timeLimit" | "sizeLimit" | "writeError"
  samples: number
  captureErrors: number
  trafficSamples: number
  alerts: number
  peakPorts: number
  peakConnections: number
  peakDown: number
  peakUp: number
}

type Status = {
  revision: number
  startedAtMs: number | null
  report: DiagnosticReport | null
}

export const diagnostics = $state({ status: null as Status | null })

function receive(status: Status) {
  if (status && (!diagnostics.status || status.revision >= diagnostics.status.revision)) {
    diagnostics.status = status
  }
}

export function watchDiagnostics() {
  if (!isTauri()) return
  const listener = listen<Status>("diagnostics", ({ payload }) => receive(payload))
  void listener
    .then(() => invoke<Status>("diagnostics_status"))
    .then(receive)
    .catch(() => {})
  return () => void listener.then((stop) => stop()).catch(() => {})
}

export async function setRecording(active: boolean) {
  receive(await invoke<Status>(active ? "start_diagnostics" : "stop_diagnostics"))
}
