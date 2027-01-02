import { invoke } from "@tauri-apps/api/core"

export type AdapterCounters = {
  received: number
  sent: number
  receiveErrors: number
  sendErrors: number
  receiveDiscards: number
  sendDiscards: number
}
export type Adapter = {
  index: number
  name: string
  description: string
  up: boolean
  mtu: number
  receiveLinkBps: number | null
  sendLinkBps: number | null
  addresses: string[] | null
  delta: AdapterCounters | null
}
export type Route = {
  family: 4 | 6
  interfaceIndex: number
  gateway: string | null
  routeMetric: number
}
export type TcpCounters = {
  sentSegments: number
  retransmittedSegments: number
  failedOpens: number
  resets: number
}
export type SocketStates = {
  established: number
  synSent: number
  closeWait: number
  timeWait: number
}

export type HealthCheck = {
  atMs: number
  durationMs: number
  adapters: Adapter[] | null
  adapterError: number | null
  defaultRoutes: Route[] | null
  routeError: number | null
  tcp: [TcpCounters | null, TcpCounters | null]
  socketStates: {
    totals: SocketStates
    owners: { pid: number; name: string | null; synSent: number; closeWait: number }[]
  } | null
  socketError: number | null
}

type Probe = {
  host: string
  port: number
  resolveMs: number | null
  addresses: string[]
  resolveError: number | null
  connected: string | null
  connectMs: number | null
  attempts: { address: string; error: "refused" | "unreachable" | "timeout" | "other" }[]
}

export const health = $state({
  check: null as HealthCheck | null,
  probe: null as Probe | null,
  checking: false,
  probing: false,
  draftHost: "",
  draftPort: 443 as number | undefined,
  checkError: false,
  probeError: "" as "" | "target" | "failed",
})

export async function checkHealth() {
  if (health.checking) return
  health.checkError = false
  health.checking = true
  try {
    health.check = await invoke<HealthCheck>("health_check")
  } catch {
    health.checkError = true
  } finally {
    health.checking = false
  }
}

export async function testConnection(host: string, port: number) {
  if (health.probing) return
  health.probe = null
  health.probeError = ""
  health.probing = true
  try {
    health.probe = await invoke<Probe>("test_connection", { host, port })
  } catch (error) {
    health.probeError = error === "target" ? "target" : "failed"
  } finally {
    health.probing = false
  }
}

export type SettingsPage = "network" | "adapters" | "proxy" | "vpn" | "help"
export const openSettings = (page: SettingsPage) => invoke("open_network_settings", { page })
