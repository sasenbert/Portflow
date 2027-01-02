<script lang="ts">
  import Lenis from "lenis"
  import "lenis/dist/lenis.css"
  import { t, count, format } from "../locales"
  import {
    Monitor,
    Globe,
    Server,
    Shield,
    Gamepad2,
    Music,
    MessageCircle,
    ArrowDownLeft,
    ArrowUpRight,
    Activity,
  } from "@lucide/svelte"
  import { fade } from "svelte/transition"
  import { groups, rate } from "../utils/network"
  import { access } from "../stores/access.svelte"
  import { network } from "../stores/network.svelte"
  import type { Row, Selection } from "../types"
  import { smoothGrid } from "./motion.svelte"
  import { curve, arrange, layout, grid } from "./layout"
  import { incoming, outgoing } from "./streams"
  import { createParticles } from "./particles"

  let {
    rows,
    select,
    filterKey,
  }: { rows: Row[]; select: (s: Selection) => void; filterKey: string } = $props()
  let width = $state(0),
    height = $state(0),
    scroll = $state(0),
    onlyActive = $state(false)
  const live = $derived(!!network.frame?.live)
  const apps = $derived(groups(rows).filter((a) => !live || !onlyActive || a.down + a.up > 0))
  const order = $derived.by(() => {
    void filterKey
    void onlyActive
    return arrange()
  })
  const items = $derived(order(apps))

  let field: HTMLDivElement, content: HTMLDivElement, canvas: HTMLDivElement
  let scroller: Lenis | undefined
  let particles = $state.raw<Awaited<ReturnType<typeof createParticles>>>()
  const motion = matchMedia("(prefers-reduced-motion: reduce)")
  let reduce = $state(motion.matches)
  const active = $derived(!reduce && !network.paused && !network.hidden)
  const positions = smoothGrid(
    () => grid(items, height),
    () => active,
  )
  const graph = $derived(layout(items, width, height, scroll, positions()))
  const canScroll = $derived(graph.size > height)
  const duration = $derived(active ? 240 : 0)
  $effect(() => {
    const change = () => (reduce = motion.matches)
    motion.addEventListener("change", change)
    return () => motion.removeEventListener("change", change)
  })
  $effect(() => {
    if (reduce || network.hidden || !canScroll) return
    const lenis = new Lenis({
      wrapper: field,
      content,
      autoRaf: true,
      lerp: 0.14,
      // The graph animates its height as nodes enter or leave.
      autoResize: false,
      naiveDimensions: true,
    })
    lenis.on("scroll", ({ actualScroll }) => (scroll = actualScroll))
    scroller = lenis
    return () => {
      lenis.destroy()
      scroller = undefined
    }
  })
  $effect(() => {
    void filterKey
    void onlyActive
    if (scroller) scroller.scrollTo(0, { immediate: true })
    else field.scrollTop = 0
  })
  $effect(() => {
    if (!live || reduce) return
    let closed = false
    let instance: typeof particles
    createParticles(canvas).then((p) => {
      if (closed) p.destroy()
      else particles = instance = p
    })
    return () => {
      closed = true
      particles = undefined
      instance?.destroy()
    }
  })
  // Don't continue emitting from the last rate if Windows stops sending samples.
  let stale = $state(false)
  $effect(() => {
    if (!live || !active) return
    void network.frame
    stale = false
    const timeout = setTimeout(() => (stale = true), 2500)
    return () => clearTimeout(timeout)
  })
  let hover = $state("")
  let focus = $state("")
  const selected = $derived(hover || focus)
  const highlighted = $derived(
    graph.nodes.find((n) => n.app.name === selected || n.ends.some((e) => e.id === selected)),
  )
  const peer = $derived(highlighted?.ends.find((e) => e.id === selected))
  const routes = $derived.by(() => {
    if (!highlighted) return graph.routes
    const ids = new Set(highlighted.ends.map((e) => e.id))
    return graph.routes.map((r) => ({ ...r, dim: peer ? peer.id !== r.id : !ids.has(r.id) }))
  })
  function weight(flow: { up: number; down: number }) {
    if (!live || stale) return 1
    return 1 + Math.min(2.6, 0.54 * Math.log10(1 + (flow.up + flow.down) / 1000))
  }
  $effect(() => particles?.update(routes, active, stale, width, height, scroll))
  function depart(node: Element) {
    // Scrolling only clips the viewport. Never leave a ghost of a clipped card.
    const rect = node.getBoundingClientRect()
    const bounds = field.getBoundingClientRect()
    const inside =
      rect.top >= bounds.top && rect.bottom <= bounds.bottom && rect.right <= bounds.right
    return fade(node, { duration: active && inside ? 190 : 0 })
  }
  function icon(name: string) {
    if (/chrome|firefox|edge|opera|brave/i.test(name)) return Globe
    if (/java|steam|game/i.test(name)) return Gamepad2
    if (/discord|teams|slack/i.test(name)) return MessageCircle
    if (/spotify/i.test(name)) return Music
    if (/system|svchost/i.test(name)) return Shield
    return Server
  }
</script>

<div
  class="field"
  bind:this={field}
  bind:clientWidth={width}
  bind:clientHeight={height}
  onscroll={() => (scroll = field.scrollTop)}
>
  <div bind:this={content} style:height={graph.size + "px"}>
    <div class="viewport" style:height={height + "px"}>
      <svg class="absolute inset-0 size-full" aria-hidden="true">
        {#each graph.nodes as node (node.app.name)}
          <g
            in:fade={{ duration }}
            out:depart
            stroke={node.color}
            fill="none"
            opacity={highlighted && highlighted !== node ? 0.2 : 1}
          >
            <path
              d={curve(node.start, node.entry)}
              stroke-width={weight(node.app)}
              opacity={highlighted === node ? 0.9 : node.app.up + node.app.down ? 0.53 : 0.29}
            />
            {#each node.ends as e (e.id)}
              <path
                in:fade={{ duration }}
                out:depart
                d={curve(e.exit, e)}
                stroke-width={weight(e)}
                opacity={peer && peer !== e
                  ? 0.14
                  : highlighted === node
                    ? 0.85
                    : e.up + e.down
                      ? 0.58
                      : 0.32}
              />
            {/each}
          </g>
        {/each}
      </svg>
      <div
        class={["absolute inset-0 pointer-events-none", { invisible: !active }]}
        bind:this={canvas}
      ></div>
      {#each graph.nodes.map( (node) => ({ node, a: node.app, Icon: icon(node.app.name) }) ) as { node, a, Icon } (a.name)}
        <button
          class={[
            "node",
            { dim: highlighted && highlighted !== node, selectedNode: highlighted === node },
          ]}
          style:width={graph.cardWidth + "px"}
          onpointerenter={() => (hover = a.name)}
          onpointerleave={() => (hover = "")}
          onfocus={(event) => (focus = event.currentTarget.matches(":focus-visible") ? a.name : "")}
          onblur={() => (focus = "")}
          in:fade={{ duration }}
          out:depart
          style:left={node.x + "px"}
          style:top={node.y + "px"}
          style:--c={node.color}
          onclick={() => select({ kind: "app", name: a.name })}
          title={a.name +
            " · " +
            count(t.common.connectionsCount, a.connections) +
            " · " +
            count(t.common.portsCount, a.ports)}
        >
          <span class={["glyph", { pulse: active && !stale && a.up + a.down > 0 }]}>
            <Icon size={18} />
          </span>
          <span class="min-w-0">
            <b class="truncate block">{a.name}</b>
            {#if live && !stale}
              <small style:color={a.down ? incoming : undefined}>↓ {rate(a.down, true)}</small>
              <small style:color={a.up ? outgoing : undefined}>↑ {rate(a.up, true)}</small>
            {:else}
              <small>
                {a.connections
                  ? format(t.dashboard.shortConnections, { count: a.connections })
                  : count(t.common.portsCount, a.ports)}
              </small>
            {/if}
          </span>
        </button>
        {#each node.ends as e (e.id)}
          <button
            in:fade={{ duration }}
            out:depart
            class={[
              "end",
              {
                left: node.side < 0,
                dim: highlighted && (highlighted !== node || (peer && peer !== e)),
              },
            ]}
            onpointerenter={() => (hover = e.id)}
            onpointerleave={() => (hover = "")}
            onfocus={(event) => (focus = event.currentTarget.matches(":focus-visible") ? e.id : "")}
            onblur={() => (focus = "")}
            style:--c={node.color}
            style:left={e.x + "px"}
            style:top={e.y + "px"}
            title={e.label +
              (live ? " · ↓ " + rate(e.down, true) + " · ↑ " + rate(e.up, true) : "")}
            onclick={() =>
              e.rows.length === 1
                ? select({ kind: "socket", row: e.rows[0] })
                : select({ kind: "app", name: a.name })}
          >
            <i></i><span class="truncate">{e.label}</span>
          </button>
        {/each}
      {/each}
      {#if apps.length}
        <button
          class="hub"
          style:width={graph.radius * 2 + "px"}
          style:height={graph.radius * 2 + "px"}
          onclick={() => select({ kind: "pc" })}
        >
          <Monitor size={27} /><b>{t.common.pc}</b>
        </button>
      {:else}<div class="grid place-content-center h-full text-zinc-400">{t.common.empty}</div>{/if}
    </div>
  </div>
</div>
<footer>
  <span class="flex items-center gap-2">
    {t.dashboard.apps} · {apps.length}
    {#if canScroll}<span class="text-zinc-500 ml-2">{t.dashboard.scroll}</span>{/if}
  </span>
  {#if live}
    <span class="flex gap-5" title={t.dashboard.flowHelp}>
      {#if highlighted}<span class="truncate max-w-[24vw] text-zinc-200">
          {highlighted.app.name}{peer ? " · " + peer.label : ""}
        </span>{/if}
      <span class="flex gap-1 items-center" style:color={incoming}>
        <ArrowDownLeft size={15} />{highlighted && !stale
          ? rate((peer ?? highlighted.app).down, true)
          : t.common.down}
      </span>
      <span class="flex gap-1 items-center" style:color={outgoing}>
        <ArrowUpRight size={15} />{highlighted && !stale
          ? rate((peer ?? highlighted.app).up, true)
          : t.common.up}
      </span>
    </span>
    <button
      class="flex gap-2 items-center"
      aria-pressed={onlyActive}
      onclick={() => (onlyActive = !onlyActive)}
    >
      <Activity size={14} />{t.dashboard.activeOnly}
    </button>
  {:else}<span>{access.status?.elevated ? t.access.failed : t.dashboard.inactive}</span>{/if}
</footer>

<style>
  .field {
    position: relative;
    flex: 1;
    background:
      radial-gradient(ellipse at center, #141b1d55, transparent 58%),
      radial-gradient(#ffffff0c 0.8px, transparent 1px) center/19px 19px;
  }
  .node,
  .hub,
  .end {
    position: absolute;
    display: flex;
    align-items: center;
    translate: -50% -50%;
    transition:
      opacity 0.18s,
      background 0.2s,
      border-color 0.2s;
  }
  .node {
    gap: 7px;

    padding: 9px 11px;
    height: 74px;
    text-align: left;
    background: #141417;
    border: 1px solid #323238;
    border-radius: 10px;
    box-shadow: 0 3px 10px #0003;
  }
  .dim {
    opacity: 0.42;
  }
  .node.selectedNode,
  .node:hover {
    border-color: var(--c);
    background: #1b1b20;
  }
  .glyph {
    display: grid;
    place-items: center;
    min-width: 32px;
    height: 32px;
    border-radius: 9px;
    color: var(--c);
    background: color-mix(in srgb, var(--c) 12%, transparent);
  }
  b {
    font-weight: 550;
    letter-spacing: -0.02em;
  }
  small {
    display: block;
    color: #a1a1aa;
    font-size: 11.5px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .end {
    font-size: 12px;
    gap: 7px;
    color: #c7c7cf;
    translate: -5px -50%;
    max-width: 14.6%;
    height: 28px;
    font-variant-numeric: tabular-nums;
  }
  .end.left {
    flex-direction: row-reverse;
    translate: calc(-100% + 5px) -50%;
  }
  .end:hover {
    color: var(--c);
  }
  i {
    flex: none;
    width: 10px;
    height: 10px;
    border: 2px solid var(--c);
    border-radius: 50%;
    background: #141418;
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--c) 7%, transparent);
  }
  .hub {
    left: 50%;
    top: 50%;

    justify-content: center;
    flex-direction: column;
    gap: 7px;
    border-radius: 50%;
    background: radial-gradient(circle at top, #193f32, #0c1916);
    border: 1px solid #57d9a8;
    color: #75efbf;
    box-shadow:
      0 0 0 8px #132620,
      0 0 0 9px #265341,
      0 0 0 21px #0e201a66,
      0 0 0 22px #172b25,
      0 0 48px #4dde9d14;
  }
  .hub b {
    color: #fff;
  }
  .hub:hover {
    border-color: white;
  }
  footer {
    display: flex;
    justify-content: space-between;
    padding: 0 24px;
    align-items: center;
    height: 46px;
    color: #a1a1aa;
    font-size: 12px;
  }
  footer button {
    padding: 5px;
    border: 1px solid #303035;
    border-radius: 6px;
  }
  .glyph {
    transition: box-shadow 0.45s;
  }
  .pulse {
    box-shadow: 0 0 5px color-mix(in srgb, var(--c) 5%, transparent);
    animation: pulse 1.4s ease-in-out infinite alternate;
  }
  @keyframes pulse {
    to {
      box-shadow: 0 0 10px color-mix(in srgb, var(--c) 14%, transparent);
    }
  }
  .field {
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
    overflow-anchor: none;
    scrollbar-width: thin;
  }
  .viewport {
    position: sticky;
    top: 0;
    overflow: hidden;
  }
  .node:focus-visible,
  .end:focus-visible {
    outline: 2px solid var(--c);
  }
  footer {
    flex: none;
  }
  footer button {
    padding: 5px 10px;
  }
  footer button[aria-pressed="true"] {
    color: #70edbd;
    background: #152a23;
    border-color: #2b654f;
  }
  g,
  path {
    transition:
      opacity 0.18s,
      stroke-width 0.4s;
  }
  @media (max-width: 1000px) {
    .end {
      font-size: 11.5px;
    }
    .node {
      font-size: 12px;
    }
  }
</style>
