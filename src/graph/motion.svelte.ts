import { untrack } from "svelte"
import { cubicInOut } from "svelte/easing"
import type { grid } from "./layout"

type Grid = ReturnType<typeof grid>

// One shared coordinate system keeps cards, SVG paths and the particle layer aligned.
export function smoothGrid(target: () => Grid, enabled: () => boolean) {
  let current = $state.raw<Grid>()
  $effect.pre(() => {
    const next = target()
    const start = untrack(() => current)
    if (
      !enabled() ||
      !start?.size ||
      !next.size ||
      (start.size === next.size &&
        [...next.positions].every(([id, y]) => start.positions.get(id) === y))
    ) {
      current = next
      return
    }
    const since = performance.now()
    let handle = 0
    function step(now: number) {
      const progress = Math.max(0, Math.min(1, (now - since) / 380))
      const mix = cubicInOut(progress)
      const interpolate = (a: number, b: number) => a + (b - a) * mix
      const positions = new Map<number, number>()
      for (const [id, y] of next.positions)
        positions.set(id, interpolate(start!.positions.get(id) ?? y, y))
      current = { positions, size: interpolate(start!.size, next.size) }
      if (progress < 1) handle = requestAnimationFrame(step)
    }
    step(since)
    return () => cancelAnimationFrame(handle)
  })
  return () => current
}
