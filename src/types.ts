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
export type Frame = { rows: Row[]; alerts: string[]; error: boolean; live: boolean }
export type Selection =
  { kind: "app"; name: string } | { kind: "socket"; row: Row } | { kind: "about" | "alerts" | "pc" }
