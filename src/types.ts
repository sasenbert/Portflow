export type Row = {
  pid: number
  name: string
  udp: boolean
  port: number
  local: string
  peer: string | null
  remote: number
  service: string | null
  down: number
  up: number
}
export type Alert = { id: number; atMs: number; message: string; attention: boolean }
export type Frame = {
  rows: Row[]
  alerts: Alert[]
  readAlertThrough: number
  error: boolean
  live: boolean
  trafficError?: string | null
}
export type Selection =
  { kind: "app"; name: string } | { kind: "socket"; row: Row } | { kind: "about" | "alerts" | "pc" }
