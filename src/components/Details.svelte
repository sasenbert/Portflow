<script lang="ts">
  import { t, count } from "../locales"
  import Activity from "./Activity.svelte"
  import AdminAccess from "./AdminAccess.svelte"
  import { incoming, outgoing } from "../graph/streams"
  import Updates from "./Updates.svelte"
  import { onMount } from "svelte"
  import { X, ArrowDownLeft, ArrowUpRight } from "@lucide/svelte"
  import { network } from "../stores/network.svelte"
  import { related, protocol, endpoint, totals, rate } from "../utils/network"
  import type { Row, Selection } from "../types"
  import { project, displayVersion } from "../config/project"
  import { invoke } from "@tauri-apps/api/core"
  let linkError = $state(false)
  let dataFolder = $state("")
  let folderError = $state(false)
  async function openDataFolder() {
    folderError = false
    try {
      await invoke("open_data_folder")
    } catch {
      folderError = true
    }
  }
  async function openProject(website = false) {
    linkError = false
    try {
      await invoke("open_project", { website })
    } catch {
      linkError = true
    }
  }
  let {
    selection,
    close,
    select,
    watchSettings,
    testSocket,
  }: { selection: Selection; close: () => void; select: (s: Selection) => void; watchSettings: () => void; testSocket: (row: Row) => void } = $props()
  let dialog: HTMLDialogElement
  onMount(() => {
    dialog.showModal()
  })
  $effect(() => {
    if (selection.kind === "about") {
      void invoke<string>("data_folder").then((path) => (dataFolder = path ?? "")).catch(() => {})
    }
  })
  let frame = $derived(network.frame)
  let socket = $derived(selection.kind === "socket" ? selection.row : null)
  let name = $derived(selection.kind === "app" ? selection.name : socket?.name)
  let rows = $derived(
    (frame?.rows ?? []).filter((r) => (socket ? related(socket, r) : !name || r.name === name)),
  )
  let sum = $derived(totals(rows))
</script>

<dialog
  bind:this={dialog}
  onclose={close}
  aria-label={t.common.details}
  onclick={(e) => {
    if (e.target === dialog && e.clientX < dialog.getBoundingClientRect().left) dialog.close()
  }}
>
  <div class="flex items-center justify-between mb-4">
    <span class="text-zinc-400">
      {selection.kind === "about"
        ? t.dashboard.about
        : selection.kind === "alerts"
          ? t.common.alerts
          : t.common.details}
    </span><button title={t.common.close} onclick={() => dialog.close()}>
      <X size={20} />
    </button>
  </div>
  {#if selection.kind === "about"}
    <h2>{project.name} <small title={project.version}>{displayVersion(project.version)}</small></h2>
    <p>{t.details.description}</p>
    <p>{project.author} · <button onclick={() => openProject(true)}>{project.homepage}</button></p>
    <button class="text-emerald-300 mb-1" title={project.url} onclick={() => openProject()}>
      {t.details.repository} ↗
    </button>
    {#if linkError}<p role="alert">{t.details.openError}</p>{/if}
    <Updates />
    <AdminAccess settings />
    {#if dataFolder}
      <h3>{t.details.dataFolder}</h3>
      <p class="font-mono text-xs">{dataFolder}</p>
      <button class="text-emerald-300" onclick={openDataFolder}>{t.details.openDataFolder}</button>
      {#if folderError}<p role="alert">{t.details.dataFolderError}</p>{/if}
    {/if}
    <h3>{t.details.traffic}</h3>
    <p>
      {t.details.trafficHelp}
    </p>
    {#if frame?.trafficError}
      <p class="text-amber-300">{t.details.etwRetry}</p>
      <p class="font-mono text-xs">{frame.trafficError}</p>
    {/if}
    <h3>{t.details.services}</h3>
    <p>
      {t.details.servicesHelp}
    </p>
    <p>{t.details.tray}</p>
  {:else if selection.kind === "alerts"}
    <Activity settings={watchSettings} />
  {:else}
    <h2>{name ?? t.common.pc}</h2>
    {#if socket}<p>
        {t.common.pid}
        {socket.pid} · {protocol(socket)} · {socket.service ?? t.common.unknown}
      </p>
      <p>{t.common.local} · {endpoint(socket.local, socket.port)}</p>
      {#if socket.peer}<p>{t.common.remote} · {endpoint(socket.peer, socket.remote)}</p>{/if}
      {#if !socket.udp}
        <button type="button" class="rounded-md border border-zinc-700 px-3 py-1.5 text-zinc-200 hover:bg-zinc-800" onclick={() => socket && testSocket(socket)}>
          {t.details.testSocket}
        </button>
      {/if}
    {:else}<p>
        {count(t.common.openCount, sum.ports)} · {count(t.common.connectionsCount, sum.connections)}
      </p>{/if}
    {#if !rows.length}<p>{t.details.gone}</p>{:else}
      <div class="flex gap-6 my-6">
        <span class="flex items-center gap-2">
          <ArrowDownLeft color={incoming} size={17} />{rate(sum.down, !!frame?.live)}
        </span>
        <span class="flex items-center gap-2">
          <ArrowUpRight color={outgoing} size={17} />{rate(sum.up, !!frame?.live)}
        </span>
      </div>
      {#if !socket?.peer}
        <h3>{socket ? t.common.peers : t.details.sockets}</h3>
        {#each rows.filter((r) => !socket || r.peer) as r}
          <button
            class="item"
            onclick={() => {
              dialog.scrollTop = 0
              select({ kind: "socket", row: r })
            }}
          >
            <span class="address">
              {r.peer ? endpoint(r.peer, r.remote) : endpoint(r.local, r.port)}
            </span>
            {#if !socket}<small>
                {#if !name}{r.name} ·
                {/if}{t.common.pid}
                {r.pid} · {protocol(r)}
                {r.port}
                {r.service ?? ""}
              </small>{/if}
            {#if r.peer && frame?.live}<small class="rates">
                <span><span style:color={incoming}>↓</span> {rate(r.down, true)}</span><span>
                  <span style:color={outgoing}>↑</span>
                  {rate(r.up, true)}
                </span>
              </small>{/if}
          </button>
        {:else}<p>{t.details.noPeers}</p>{/each}
      {/if}
    {/if}
  {/if}
</dialog>

<style>
  dialog {
    position: fixed;
    inset: 0 0 0 auto;
    margin: 0;
    width: 400px;
    background: var(--panel);
    color: white;
    max-height: none;
    height: 100dvh;
    padding: 25px;
    border-left: 1px solid #303036;
    overflow-wrap: anywhere;
    user-select: text;
  }
  h2 small {
    font-size: 13px;
    font-weight: 450;
  }
  .item small {
    font-size: 12px;
  }
  .address {
    font: 13px var(--mono);
  }
  .item .rates {
    display: grid;
    grid-template-columns: 1fr 1fr;
    margin: 4px 0 0;
  }
  button.item:hover {
    background: #1e1e23;
  }
  dialog::backdrop {
    background: #0007;
  }
  @media (prefers-reduced-motion: no-preference) {
    dialog[open] {
      animation: enter 0.22s ease-out;
    }
  }
  @keyframes enter {
    from {
      transform: translateX(70px);
      opacity: 0;
    }
  }
  h2 {
    font-size: 20px;
    font-weight: 600;
    letter-spacing: -0.03em;
  }
  h3 {
    margin: 28px 0 12px;
    font-size: 15px;
    font-weight: 550;
  }
  p,
  small {
    color: #aaaab4;
    margin: 8px 0 14px;
    line-height: 1.6;
  }
  .item {
    display: block;
    width: 100%;
    text-align: left;
    padding: 10px 0;
    border-bottom: 1px solid #29292e;
  }
  .item small {
    display: block;
    margin: 4px 0 0;
  }
  button.item:hover {
    color: var(--focus);
  }
</style>
