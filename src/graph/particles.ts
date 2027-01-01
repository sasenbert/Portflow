import type { Route } from "./layout"
import type { Sprite } from "pixi.js"
import { streams, type Draw } from "./streams"

async function renderer(host: HTMLElement) {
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

    .poly([4, 3.6, 9, 3.6, 9, 2, 14, 5, 9, 8, 9, 6.4, 4, 6.4])
    .fill(0xffffff)
  const texture = app.renderer.generateTexture({ target: shape, resolution: 2 })
  shape.destroy()
  const pool: Sprite[] = []
  let used = 0
  const draw: Draw = (x, y, color, alpha, angle) => {
    if (!pool[used]) {
      const dot = app.stage.addChild(new Sprite(texture))
      dot.anchor.set(0.5)
      pool.push(dot)
    }
    const dot = pool[used++]
    dot.visible = true
    dot.position.set(x, y)
    dot.rotation = angle
    dot.tint = color
    dot.alpha = alpha
  }
  return {
    draw,
    render() {
      for (let i = used; i < pool.length; i++) pool[i].visible = false
      used = 0
      app.render()
    },
    destroy() {
      app.destroy(true, { children: true })
      texture.destroy(true)
    },
  }
}

function fallback(host: HTMLElement) {
  const canvas = document.createElement("canvas")
  const ctx = canvas.getContext("2d")!
  host.appendChild(canvas)
  let clear = true
  function reset() {
    if (canvas.width !== host.clientWidth) canvas.width = host.clientWidth
    if (canvas.height !== host.clientHeight) canvas.height = host.clientHeight
    ctx.clearRect(0, 0, canvas.width, canvas.height)
  }
  const draw: Draw = (x, y, color, alpha, angle) => {
    if (clear) {
      reset()
      clear = false
    }
    ctx.globalAlpha = alpha
    ctx.fillStyle = color
    ctx.beginPath()
    ctx.setTransform(Math.cos(angle), Math.sin(angle), -Math.sin(angle), Math.cos(angle), x, y)
    ctx.moveTo(-4, -1.6)
    ctx.lineTo(0, -1.6)
    ctx.lineTo(0, -3)
    ctx.lineTo(5, 0)
    ctx.lineTo(0, 3)
    ctx.lineTo(0, 1.6)
    ctx.lineTo(-4, 1.6)
    ctx.resetTransform()
    ctx.fill()
  }
  return {
    draw,
    render() {
      if (clear) reset()
      clear = true
    },
    destroy() {
      canvas.remove()
    },
  }
}

export async function createParticles(host: HTMLElement) {
  const view = await renderer(host).catch(() => fallback(host))
  const flow = streams()
  let lastWidth = 0,
    lastHeight = 0,
    lastScroll = 0
  let frame = 0,
    last = 0
  function tick(now: number) {
    const dt = now - last
    if (dt < 15) {
      frame = requestAnimationFrame(tick)
      return
    }
    last = now
    const more = flow.step(Math.min(dt, 60) / 1000, view.draw)
    view.render()
    frame = more ? requestAnimationFrame(tick) : 0
  }
  function stop() {
    cancelAnimationFrame(frame)
    frame = 0
  }
  return {
    update(routes: Route[], active: boolean, stale: boolean, w: number, h: number, scroll: number) {
      if (!active) {
        stop()
        return
      }
      const moved = w !== lastWidth || h !== lastHeight || scroll !== lastScroll
      lastWidth = w
      lastHeight = h
      lastScroll = scroll
      flow.sync(stale ? routes.map((route) => ({ ...route, up: 0, down: 0 })) : routes, moved)
      if (!frame) {
        last = performance.now()
        frame = requestAnimationFrame(tick)
      }
    },
    destroy() {
      stop()
      view.destroy()
    },
  }
}
