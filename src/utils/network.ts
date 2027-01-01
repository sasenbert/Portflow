import { locale, t } from "../locales"
import type { Row } from "../types"
export const protocol = (r: Row) => (r.udp ? "UDP" : "TCP")
export const key = (r: Row) => [r.pid, r.udp, r.local, r.port, r.peer, r.remote].join("/")
export const endpoint = (ip: string, port: number) =>
  (ip.includes(":") ? "[" + ip + "]" : ip) + ":" + port
export function rate(bytes: number, live: boolean) {
  if (!live) return "–"
  const unit = bytes > 0 ? Math.min(3, Math.floor(Math.log10(bytes) / 3)) : 0
  return (
    (bytes / 1000 ** unit).toLocaleString(locale, { maximumFractionDigits: unit ? 1 : 0 }) +
    " " +
    t.common.units[unit]
  )
}
export function totals(rows: Row[]) {
  let down = 0,
    up = 0,
    connections = 0
  const ports = new Set<string>()
  for (const r of rows) {
    down += r.down
    up += r.up
    if (r.peer) connections++
    else ports.add(protocol(r) + r.port)
  }
  return { down, up, connections, ports: ports.size }
}
export function related(base: Row, r: Row) {
  return base.peer
    ? key(base) === key(r)
    : base.pid === r.pid &&
        base.port === r.port &&
        base.udp === r.udp &&
        (base.local === r.local ||
          ((base.local === "::" || base.local === "0.0.0.0") &&
            base.local.includes(":") === r.local.includes(":")))
}
export function groups(rows: Row[]) {
  const byName = new Map<string, Row[]>()
  for (const r of rows) {
    const items = byName.get(r.name) ?? []
    items.push(r)
    byName.set(r.name, items)
  }
  return [...byName]
    .map(([name, items]) => ({ name, items, ...totals(items) }))
    .sort(
      (a, b) => b.connections - a.connections || b.ports - a.ports || a.name.localeCompare(b.name),
    )
}
