import type { Row } from "../types"
import { groups, totals } from "../utils/network"
import { format, t } from "../locales"

const colors = ["#ae97ff", "#56dbad", "#65baff", "#f8b171", "#ef8abb", "#81d6ed"]
type App = ReturnType<typeof groups>[number]
export type Point = { x: number; y: number }
export type Route = {
  id: string
  center: Point
  app: Point
  exit?: Point
  split?: number
  dim?: boolean
  end: Point
  down: number
  up: number
}

export function curve(a: Point, b: Point) {
  const x = (a.x + b.x) / 2
  return `M${a.x} ${a.y} C${x} ${a.y},${x} ${b.y},${b.x} ${b.y}`
}

// Reuse empty slots before growing the map. A change in rate never moves an app.
export function arrange() {
  const slots = new Map<string, number>()
  const peers = new Map<string, string[]>()
  return (apps: App[]) => {
    const names = new Set(apps.map((a) => a.name))
    for (const name of slots.keys())
      if (!names.has(name)) {
        slots.delete(name)
        peers.delete(name)
      }
    const used = new Set(slots.values())
    let free = 0
    const sorted = apps.slice().sort((a, b) => b.down + b.up - a.down - a.up)
    const result = sorted.map((app) => {
      if (!slots.has(app.name)) {
        while (used.has(free)) free++
        slots.set(app.name, free++)
      }
      const slot = slots.get(app.name)!
      const byPeer = new Map<string, Row[]>()
      for (const r of app.items) {
        const label = r.peer ?? (r.service ?? (r.udp ? "UDP" : "TCP")) + " · " + r.port
        if (!byPeer.has(label)) byPeer.set(label, [])
        byPeer.get(label)!.push(r)
      }
      const previous = peers.get(app.name) ?? []
      const ends = [...byPeer].map(([label, rows]) => ({
        label,
        key: label,
        rows,
        ...totals(rows),
      }))
      ends.sort((a, b) => {
        const ai = previous.indexOf(a.label),
          bi = previous.indexOf(b.label)
        if (ai >= 0 || bi >= 0) return (ai < 0 ? 3 : ai) - (bi < 0 ? 3 : bi)
        return b.down + b.up - a.down - a.up || Number(!!b.rows[0].peer) - Number(!!a.rows[0].peer)
      })
      if (ends.length > 3) {
        const more = ends.splice(2)
        const rows = more.flatMap((e) => e.rows)
        ends.push({
          key: "*",
          label: format(t.dashboard.more, { count: more.length }),
          rows,
          ...totals(rows),
        })
      }
      const keys = ends.map((e) => e.key)
      const positions = previous.map((key) => (keys.includes(key) ? key : ""))
      for (const key of keys) {
        if (positions.includes(key)) continue
        const vacant = positions.indexOf("")
        if (vacant >= 0) positions[vacant] = key
        else positions.push(key)
      }
      peers.set(app.name, positions)
      return { app, slot, ends: ends.map((e) => ({ ...e, index: positions.indexOf(e.key) })) }
    })
    return result.sort((a, b) => a.slot - b.slot)
  }
}

type Items = ReturnType<ReturnType<typeof arrange>>

export function grid(items: Items, h: number) {
  const lanes = [...new Set(items.map((item) => Math.floor(item.slot / 2)))]
  const capacity = Math.max(1, Math.floor(h / 104))
  const step = h / Math.min(capacity, Math.max(1, lanes.length))
  const size = Math.max(h, lanes.length * step)
  return { size, positions: new Map(lanes.map((lane, i) => [lane, (i + 0.5) * step])) }
}

export function layout(
  items: Items,
  w: number,
  h: number,
  scroll: number,
  { size, positions } = grid(items, h),
) {
  const center = { x: w / 2, y: h / 2 }
  const routes: Route[] = []
  const cardWidth = Math.round(Math.max(146, Math.min(w * 0.157, 204)) / 2) * 2
  const radius = w < 960 ? 40 : 50
  const nodes = items.flatMap(({ slot, app, ends }) => {
    const y = positions.get(Math.floor(slot / 2))! - Math.min(scroll, size - h)
    if (y < -47 || y > h + 47) return []
    const side = slot % 2 ? 1 : -1
    const pos = { x: center.x + side * w * 0.201, y }
    const color = colors[slot % colors.length]
    const angle = Math.atan2(y - center.y, w * 0.18)
    const start = {
      x: center.x + side * (radius + 9) * Math.cos(angle),
      y: center.y + (radius + 9) * Math.sin(angle),
    }
    const entry = { x: pos.x - (side * cardWidth) / 2, y }
    const trunk = Math.hypot(entry.x - start.x, entry.y - start.y)
    const branches = ends.map((e) => {
      const end = { x: center.x + side * w * 0.35, y: y + [0, -33, 33][e.index] }
      const id = app.name + "/" + e.key
      const exit = { x: pos.x + (side * cardWidth) / 2, y: y + [0, -19, 19][e.index] }
      const branch = Math.hypot(end.x - exit.x, end.y - exit.y)
      const split = trunk / (trunk + branch)
      routes.push({ id, center: start, app: entry, exit, split, end, down: e.down, up: e.up })
      return { ...end, ...e, id, exit }
    })
    return [{ ...pos, start, entry, app, slot, side, color, ends: branches }]
  })
  return { nodes, center, routes, size, cardWidth, radius }
}
