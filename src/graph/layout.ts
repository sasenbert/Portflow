import type { Row } from "../types"
import { groups, key, totals } from "../utils/network"
const colors = ["#ae97ff", "#56dbad", "#65baff", "#f8b171", "#ef8abb", "#81d6ed"]
export type Point = { x: number; y: number }
export type Edge = { from: Point; to: Point; color: string; id: string; down: number; up: number }
export function curve({ from: a, to: b }: Edge) {
  const x = (a.x + b.x) / 2
  return `M${a.x} ${a.y} C${x} ${a.y},${x} ${b.y},${b.x} ${b.y}`
}
export function layout(apps: ReturnType<typeof groups>, w: number, h: number) {
  const edges: Edge[] = []
  const center = { x: w / 2, y: h / 2 }
  const nodes = apps.map((app, i) => {
    const side = i % 2 ? 1 : -1
    const count = Math.ceil((apps.length - (i % 2)) / 2)
    const y = h * ((Math.floor(i / 2) + 0.5) / count)
    const x = center.x + side * w * 0.202
    const color = colors[i]
    const pos = { x, y }
    edges.push({ id: app.name, from: center, to: pos, color, down: app.down, up: app.up })
    const peers = new Map<string, Row[]>()
    for (const r of app.items) {
      const label = r.peer ?? (r.service ?? (r.udp ? "UDP" : "TCP")) + " · " + r.port
      if (!peers.has(label)) peers.set(label, [])
      peers.get(label)!.push(r)
    }
    const all = [...peers.entries()].sort(
      (a, b) => Number(!!b[1][0].peer) - Number(!!a[1][0].peer) || b[1].length - a[1].length,
    )
    const limit = h / count > 146 ? 3 : 2
    const ends = all.slice(0, limit).map(([label, rows], j) => {
      const row = rows[0]
      const end = {
        x: center.x + side * w * 0.364,
        y: y + (j - (Math.min(limit, all.length) - 1) / 2) * Math.min(48, (h / count) * 0.29),
      }
      edges.push({ id: key(row), from: pos, to: end, color, ...totals(rows) })
      return { ...end, label, row, rows, id: key(row) }
    })
    return { ...pos, side, app, color, ends }
  })
  return { nodes, edges }
}
