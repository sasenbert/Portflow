import type { Edge } from "./layout"
import type { Sprite } from "pixi.js"

export async function createParticles(host: HTMLElement, getEdges: () => Edge[]) {
  const { Application, Graphics, Sprite } = await import("pixi.js")
  const app = new Application()
  await app.init({
    resizeTo: host,
    backgroundAlpha: 0,
    antialias: true,
    autoStart: false,
    preference: "webgl",
  })
  host.appendChild(app.canvas)
  const shape = new Graphics()
    .circle(5, 5, 5)
    .fill({ color: 0xffffff, alpha: 0.14 })
    .circle(5, 5, 2)
    .fill(0xffffff)
  const texture = app.renderer.generateTexture({ target: shape, resolution: 2 })
  shape.destroy()
  const pool: Sprite[] = []
  const phases = new Map<string, number>()
  let edges: Edge[] = []
  function draw(index: number, x: number, y: number, color: string) {
    if (!pool[index]) {
      const dot = new Sprite(texture)
      dot.anchor.set(0.5)
      pool.push(app.stage.addChild(dot))
    }
    const dot = pool[index]
    dot.visible = true
    dot.tint = color
    dot.position.set(x, y)
  }
  app.ticker.maxFPS = 60
  app.ticker.add((ticker) => {
    const current = getEdges()
    if (current !== edges) {
      edges = current
      const valid = new Set(edges.flatMap((e) => ["+" + e.id, "-" + e.id]))
      for (const id of phases.keys()) if (!valid.has(id)) phases.delete(id)
    }
    let used = 0
    for (const edge of edges) {
      const { from: a, to: b, color } = edge
      for (const sign of [-1, 1]) {
        const bytes = sign === 1 ? edge.up : edge.down
        if (!bytes) continue
        const power = Math.log10(1 + bytes)
        const n = Math.min(12, Math.ceil(power * 1.35))
        const id = (sign === 1 ? "+" : "-") + edge.id
        const phase = ((phases.get(id) ?? 0) + (ticker.deltaMS / 1000) * (0.13 + power * 0.055)) % 1
        phases.set(id, phase)
        for (let i = 0; i < n; i++) {
          let t = (phase + i / n) % 1
          if (sign === -1) t = 1 - t
          const x = a.x + (b.x - a.x) * t * (1.5 - 1.5 * t + t * t)
          const y = a.y + (b.y - a.y) * t * t * (3 - 2 * t) + sign * 2
          draw(used++, x, y, color)
        }
      }
    }
    for (let i = used; i < pool.length; i++) pool[i].visible = false
  })
  return {
    toggle(on: boolean) {
      if (on) app.start()
      else {
        app.stop()
        for (const dot of pool) dot.visible = false
        app.render()
      }
    },
    destroy() {
      app.destroy(true, { children: true })
      texture.destroy(true)
    },
  }
}
