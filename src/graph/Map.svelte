<script lang="ts">
  import { t, count, format } from "../locales"
  import {
    Monitor,
    Globe,
    Server,
    Box,
    Blocks,
    Terminal,
    Radio,
    ChevronLeft,
    ChevronRight,
    Shield,
    Gamepad2,
    Music,
    MessageCircle,
  } from "@lucide/svelte"
  import { gsap } from "gsap"
  import { onMount } from "svelte"
  import { groups, rate } from "../utils/network"
  import { network } from "../stores/network.svelte"
  import type { Row, Selection } from "../types"
  import { curve, layout } from "./layout"
  import { createParticles } from "./particles"
  let { rows, select }: { rows: Row[]; select: (s: Selection) => void } = $props()
  let width = $state(0),
    height = $state(0),
    page = $state(0)
  let apps = $derived(groups(rows)),
    pages = $derived(Math.ceil(apps.length / 6))
  let current = $derived(Math.min(page, Math.max(0, pages - 1)))
  let graph = $derived(layout(apps.slice(current * 6, current * 6 + 6), width, height))
  let canvas: HTMLDivElement
  let particles = $state.raw<Awaited<ReturnType<typeof createParticles>>>()
  let motion = $state(!matchMedia("(prefers-reduced-motion: reduce)").matches)
  let active = $derived(motion && !network.paused && !network.hidden)
  let flowing = $derived(graph.edges.some((e) => e.up + e.down > 0))
  let fallback = $state(false)
  onMount(() => {
    let closed = false
    if (network.frame?.live && motion)
      createParticles(canvas, () => graph.edges)
        .then((p) => {
          if (closed) p.destroy()
          else particles = p
        })
        .catch(() => (fallback = true))
    return () => {
      closed = true
      particles?.destroy()
    }
  })
  $effect(() => {
    particles?.toggle(active && flowing)
  })
  function appear(node: Element) {
    if (!active) return
    const tween = gsap.fromTo(
      node,
      { opacity: 0 },
      { opacity: 1, duration: 0.45, ease: "power2.out" },
    )
    return () => {
      tween.kill()
    }
  }
  function icon(name: string, i: number) {
    if (/chrome|firefox|edge|opera|brave/i.test(name)) return Globe
    if (/java|steam|game/i.test(name)) return Gamepad2
    if (/discord|teams|slack/i.test(name)) return MessageCircle
    if (/spotify/i.test(name)) return Music
    if (/system|svchost/i.test(name)) return Shield
    return [Blocks, Box, Terminal, Radio, Server, Globe][i]
  }
</script>

<div class="field" bind:clientWidth={width} bind:clientHeight={height}>
  <svg class="absolute inset-0 size-full" aria-hidden="true">
    {#each graph.edges as edge (edge.id)}
      <g {@attach appear}>
        <path d={curve(edge)} fill="none" stroke={edge.color} stroke-width="5" opacity=".055" />
        <path d={curve(edge)} fill="none" stroke={edge.color} stroke-width="1.45" opacity=".68" />
        {#if fallback && active && (edge.up || edge.down)}
          <path
            d={curve(edge)}
            class="flow"
            stroke={edge.color}
            fill="none"
            stroke-width="3"
            stroke-dasharray="3 33"
          />
        {/if}
      </g>
    {/each}
  </svg>
  <div class="absolute inset-0 pointer-events-none" bind:this={canvas}></div>
  {#each graph.nodes.map( (node, i) => ({ node, a: node.app, Icon: icon(node.app.name, i) }) ) as { node, a, Icon } (a.name)}
    <button
      class="node"
      {@attach appear}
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
      <span class={["glyph", { pulse: active && a.up + a.down > 0 }]}><Icon size={19} /></span>
      <span class="min-w-0">
        <b class="truncate block">{a.name}</b>
        <small>
          {network.frame?.live && width < 1110
            ? rate(a.down + a.up, true)
            : a.connections
              ? format(t.dashboard.shortConnections, { count: a.connections })
              : count(t.common.portsCount, a.ports)}{network.frame?.live && width >= 1110
            ? " · " + rate(a.down + a.up, true)
            : ""}
        </small>
      </span>
    </button>
    {#each node.ends as e (e.id)}
      <button
        {@attach appear}
        class={["end", { left: node.side < 0 }]}
        style:--c={node.color}
        style:left={e.x + "px"}
        style:top={e.y + "px"}
        title={e.label}
        onclick={() =>
          e.rows.length === 1
            ? select({ kind: "socket", row: e.row })
            : select({ kind: "app", name: a.name })}
      >
        <i></i><span class="truncate">{e.label}</span>
      </button>
    {/each}
  {/each}
  {#if apps.length}
    <button class="hub" onclick={() => select({ kind: "pc" })}>
      <Monitor size={27} /><b>{t.common.pc}</b>
    </button>
  {:else}<div class="grid place-content-center h-full text-zinc-400">
      {t.common.empty}
    </div>{/if}
</div>
<footer>
  <span class="flex items-center gap-2">
    <span class="size-2 rounded-sm bg-zinc-500"></span>{t.dashboard.apps}
    <span class="ml-4 size-2 rounded-full border border-zinc-400"></span>{t.dashboard.endpoints}
  </span>
  {#if pages > 1}<div class="flex items-center gap-3">
      <button title={t.dashboard.previous} disabled={!current} onclick={() => (page = current - 1)}>
        <ChevronLeft size={17} />
      </button>{format(t.dashboard.page, {
        first: current * 6 + 1,
        last: Math.min(current * 6 + 6, apps.length),
        total: apps.length,
      })}<button
        title={t.dashboard.next}
        disabled={current >= pages - 1}
        onclick={() => (page = current + 1)}
      >
        <ChevronRight size={17} />
      </button>
    </div>{/if}
</footer>

<style>
  .field {
    position: relative;
    flex: 1;
    background:
      radial-gradient(ellipse at center, #141b1d55, transparent 58%),
      radial-gradient(#ffffff12 0.85px, transparent 1px) center/19px 19px;
  }
  .node,
  .hub,
  .end {
    position: absolute;
    display: flex;
    align-items: center;
    translate: -50% -50%;
    transition:
      background 0.2s,
      border-color 0.2s;
  }
  .node {
    gap: 10px;
    width: clamp(148px, 15vw, 204px);
    padding: 11px;
    text-align: left;
    background: #141417;
    border: 1px solid #323238;
    border-radius: 12px;
    box-shadow: 0 6px 22px #0004;
  }
  .node:hover {
    border-color: var(--c);
    background: #1b1b20;
  }
  .glyph {
    display: grid;
    place-items: center;
    min-width: 34px;
    height: 34px;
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
    font-size: 11px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .end {
    font-size: 12px;
    gap: 10px;
    color: #c7c7cf;
    translate: -5px -50%;
    max-width: 13%;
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
    box-shadow: 0 0 0 4px color-mix(in srgb, var(--c) 10%, transparent);
  }
  .hub {
    left: 50%;
    top: 50%;
    width: 100px;
    height: 100px;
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
      0 0 0 22px #1c362f,
      0 0 75px #4dde9d25;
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
  .pulse {
    animation: pulse 1.4s infinite alternate;
  }
  @keyframes pulse {
    to {
      box-shadow: 0 0 13px color-mix(in srgb, var(--c) 28%, transparent);
    }
  }
  .flow {
    animation: move 1s linear infinite;
  }
  @keyframes move {
    to {
      stroke-dashoffset: -36;
    }
  }
</style>
