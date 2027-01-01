import type { Point, Route } from "./layout"

export const incoming = "#58e2ad"
export const outgoing = "#ffb479"
type Direction = "down" | "up"
type Flight = {
  route: Route
  direction: Direction
  age: number
  duration: number
  remaining?: number
}
type Emitter = {
  route: Route
  direction: Direction
  credit: number
  strength: number
  target: number
}
export type Draw = (x: number, y: number, color: string, alpha: number, angle: number) => void

// Same cubic as the SVG, sampled along the whole PC → app → endpoint route.
function sample(a: Point, b: Point, t: number, dir: number, alpha: number, draw: Draw) {
  const dx = b.x - a.x,
    dy = b.y - a.y
  const x = a.x + dx * t * (1.5 - 1.5 * t + t * t)
  const y = a.y + dy * t * t * (3 - 2 * t)
  const angle = Math.atan2(dir * dy * 6 * t * (1 - t), dir * dx * (1.5 - 3 * t + 3 * t * t))
  draw(x, y + dir * 3, dir === 1 ? outgoing : incoming, alpha, angle)
}

export function streams() {
  const emitters = new Map<string, Emitter>()
  const flights: Flight[] = []
  function sync(routes: Route[], moved = false) {
    const current = new Map(routes.map((r) => [r.id, r]))
    for (let i = flights.length - 1; i >= 0; i--) {
      const route = current.get(flights[i].route.id)
      const f = flights[i]
      if (route && f.remaining === undefined) f.route = route
      else if (moved) flights.splice(i, 1)
      else f.remaining ??= 0.19
    }
    for (const [key, e] of emitters) {
      const route = current.get(e.route.id)
      if (!route?.[e.direction]) emitters.delete(key)
      else {
        e.route = route
        e.target = Math.log10(1 + route[e.direction] / 500)
      }
    }
    for (const route of routes)
      for (const direction of ["up", "down"] as const) {
        const key = direction + route.id
        if (route[direction] > 0 && !emitters.has(key)) {
          const strength = Math.log10(1 + route[direction] / 500)
          emitters.set(key, { route, direction, credit: 1, strength, target: strength })
        }
      }
  }
  function step(seconds: number, draw: Draw) {
    for (const e of emitters.values()) {
      e.strength += (e.target - e.strength) * (1 - Math.exp(-seconds * 6))
      const strength = e.strength
      e.credit += seconds * Math.min(10, 0.65 + strength * 1.65)
      if (e.credit >= 1 && flights.length < 500) {
        e.credit -= 1
        flights.push({
          route: e.route,
          direction: e.direction,
          age: 0,
          duration: 1.55 / (1 + 0.24 * strength),
        })
      }
    }
    for (let i = flights.length - 1; i >= 0; i--) {
      const f = flights[i]
      f.age += seconds
      const progress = f.age / f.duration
      if (f.remaining !== undefined) f.remaining -= seconds
      if (progress >= 1 || (f.remaining ?? 1) <= 0) {
        flights.splice(i, 1)
        continue
      }
      const { center, app, end } = f.route
      const dir = f.direction === "up" ? 1 : -1
      const t = dir === 1 ? progress : 1 - progress
      const alpha = Math.min(1, t * 18, (1 - t) * 18) * ((f.remaining ?? 0.19) / 0.19)
      if (t < 0.58) sample(center, app, t / 0.58, dir, alpha, draw)
      else sample(app, end, (t - 0.58) / 0.42, dir, alpha, draw)
    }
    return !!(emitters.size || flights.length)
  }
  return { sync, step }
}
