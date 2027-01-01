<script lang="ts">
  import { project, displayVersion } from "./config/project"
  import { t, format } from "./locales"
  import { onMount, untrack } from "svelte"
  import {
    ArrowDownToLine,
    Activity,
    Share2,
    Rows3,
    Waypoints,
    Bell,
    Info,
    Pause,
    Play,
    Search,
    X,
  } from "@lucide/svelte"
  import { connect, network, readAlerts } from "./stores/network.svelte"
  import Diagnostics from "./components/diagnostics/Diagnostics.svelte"
  import AdminAccess from "./components/AdminAccess.svelte"
  import { access, readAccess } from "./stores/access.svelte"
  import Metrics from "./components/Metrics.svelte"
  import Details from "./components/Details.svelte"
  import Button from "./components/ui/Button.svelte"
  import MapView from "./graph/Map.svelte"
  import Table from "./views/Table.svelte"
  import type { Selection } from "./types"
  onMount(connect)
  onMount(() => {
    void readAccess()
  })
  import { update, watchUpdates } from "./stores/updates.svelte"
  $effect(() => {
    if (import.meta.env.PROD && !network.hidden) return untrack(watchUpdates)
  })
  const tabs = [
    [t.dashboard.map, Share2],
    [t.common.ports, Rows3],
    [t.common.connections, Waypoints],
  ] as const
  let tab = $state(0),
    filter = $state("all"),
    query = $state("")
  let selection = $state<Selection | null>(null)
  let unreadAlerts = $derived((network.alerts[0]?.id ?? 0) > network.readAlertThrough)
  $effect(() => {
    if (selection?.kind === "alerts") readAlerts()
  })
  let frame = $derived(network.frame)
  function select(s: Selection) {
    selection = s
  }
  let rows = $derived(
    (frame?.rows ?? []).filter(
      (r) =>
        (filter === "all" || r.udp === (filter === "UDP")) &&
        [r.name, r.local, r.peer, r.port, r.remote, r.pid, r.service]
          .join(" ")
          .toLowerCase()
          .includes(query.toLowerCase().trim()),
    ),
  )
  let search: HTMLInputElement
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.ctrlKey && e.key === "f" && !selection) {
      e.preventDefault()
      search.focus()
    }
  }}
/>
<header>
  <div class="brand"><Activity size={26} color="#62e6ae" strokeWidth={2.6} />{project.name}</div>
  <nav>
    {#each tabs as [label, Icon], i}
      <button class={{ chosen: tab === i }} onclick={() => (tab = i)}>
        <Icon size={16} />{label}
      </button>
    {/each}
  </nav>
  <div class="ml-auto flex items-center gap-2">
    <span class={["status", { idle: network.paused || !frame || frame.error }]}>
      <i></i>{!frame
        ? t.dashboard.starting
        : frame.error
          ? t.dashboard.error
          : network.paused
            ? t.dashboard.paused
            : t.dashboard.live}
    </span>
    <Button
      size="icon"
      title={network.paused ? t.dashboard.resume : t.dashboard.pause}
      onclick={() => (network.paused = !network.paused)}
    >
      {#if network.paused}<Play size={16} />{:else}<Pause size={16} />{/if}
    </Button>
    <Button
      size="icon"
      title={unreadAlerts ? t.dashboard.unreadAlerts : t.common.alerts}
      class="relative"
      onclick={() => select({ kind: "alerts" })}
    >
      <Bell size={17} />{#if unreadAlerts}<i class="absolute top-1 right-1 text-amber-400"
        ></i>{/if}
    </Button>
    <Diagnostics />
    <Button
      size="icon"
      class="relative"
      title={t.dashboard.about}
      onclick={() => select({ kind: "about" })}
    >
      <Info size={17} />
    </Button>
  </div>
</header>
<Metrics />
<main>
  <div class="toolbar">
    <label>
      <Search size={16} /><input
        bind:this={search}
        bind:value={query}
        placeholder={t.dashboard.search}
        aria-label={t.dashboard.search}
      />
      {#if query}<button title={t.dashboard.clear} onclick={() => (query = "")}>
          <X size={15} />
        </button>{:else}<kbd>{t.dashboard.shortcut}</kbd>{/if}
    </label>
    {#if update.status === "available" || update.status === "cached"}
      <button class="update-link" title={t.updates.title} onclick={() => select({ kind: "about" })}>
        <ArrowDownToLine size={15} />{format(t.updates.badge, {
          version: displayVersion(update.version),
        })}
      </button>
    {/if}
    <div class="switch">
      {#each ["all", "TCP", "UDP"] as option}<button
          class={{ selected: option === filter }}
          onclick={() => (filter = option)}
        >
          {option === "all" ? t.dashboard.all : option}
        </button>{/each}
    </div>
  </div>
  {#if !frame}<p>{t.dashboard.loading}</p>
  {:else if frame.error}<p>{t.dashboard.retry}</p>
  {:else if tab === 0}<MapView {rows} {select} filterKey={filter + "/" + query} />
  {:else}{#key tab}<Table {rows} ports={tab === 1} {select} />{/key}{/if}
</main>
<footer class="flex items-center justify-between px-6 text-zinc-500 text-xs">
  {#if access.status?.elevated === false}
    <AdminAccess />
  {:else}
    <button class="flex items-center gap-2" onclick={() => select({ kind: "about" })}>
      <i class={frame?.live ? "text-emerald-400" : "text-amber-300"}></i>{frame?.live
        ? t.dashboard.active
        : access.status?.elevated && frame
          ? t.access.failed
          : t.dashboard.inactive}
    </button>
  {/if}
  <span>{t.dashboard.privacy}</span>
</footer>
{#if selection}<Details {selection} {select} close={() => (selection = null)} />{/if}
