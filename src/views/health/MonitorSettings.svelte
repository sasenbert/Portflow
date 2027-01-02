<script lang="ts">
  import { ArrowRight, Radio, Trash2 } from "@lucide/svelte"
  import { onMount } from "svelte"
  import { format, t } from "../../locales"
  import {
    loadPreferences,
    monitorPreferences,
    savePreferences,
    type PortWatch,
  } from "../../stores/preferences.svelte"

  onMount(() => {
    void loadPreferences()
  })
  const labels = t.health.settings
  const modes = [
    ["live", labels.live, labels.liveHelp],
    ["reduced", labels.reduced, labels.reducedHelp],
  ] as const
  let protocol = $state("TCP")
  let port = $state<number | undefined>()
  let inputError = $state("")
  let preferences = $derived(monitorPreferences.value)
  const key = (watch: PortWatch) => `${watch.udp}-${watch.port}`
  const description = (watch: PortWatch) =>
    format(labels.portLabel, {
      protocol: watch.udp ? "UDP" : "TCP",
      port: watch.port,
    })

  async function sampling(mode: "live" | "reduced") {
    const current = monitorPreferences.value
    if (current && current.sampling !== mode) await savePreferences({ ...current, sampling: mode })
  }

  async function add(event: SubmitEvent) {
    event.preventDefault()
    const current = monitorPreferences.value
    if (!current || port === undefined || !Number.isInteger(port) || port < 1 || port > 65535)
      return
    const watch = { udp: protocol === "UDP", port }
    if (current.watchedPorts.some((entry) => key(entry) === key(watch))) {
      inputError = labels.duplicate
    } else if (
      await savePreferences({ ...current, watchedPorts: [...current.watchedPorts, watch] })
    ) {
      inputError = ""
      port = undefined
    }
  }

  function remove(watch: PortWatch) {
    const current = monitorPreferences.value
    if (current)
      void savePreferences({
        ...current,
        watchedPorts: current.watchedPorts.filter((entry) => key(entry) !== key(watch)),
      })
  }
</script>

{#if preferences}
  <section class="rounded-xl border border-zinc-800 bg-zinc-900/45 p-5">
    <h3 class="text-base font-semibold">{labels.sampling}</h3>
    <p class="mt-1 text-zinc-400">{labels.samplingHelp}</p>
    <div class="mt-3 grid grid-cols-2 gap-3" aria-label={labels.sampling}>
      {#each modes as [mode, title, description]}
        <button
          class={[
            "rounded-lg border p-3 text-left",
            preferences.sampling === mode
              ? "border-emerald-500/45 bg-emerald-400/8"
              : "border-zinc-800 hover:bg-zinc-800",
          ]}
          aria-pressed={preferences.sampling === mode}
          disabled={monitorPreferences.pending}
          onclick={() => sampling(mode)}
        >
          <span class="flex items-center gap-2 font-medium"><Radio size={15} />{title}</span>
          <span class="mt-1 block text-[12px] text-zinc-400">{description}</span>
        </button>
      {/each}
    </div>
  </section>
  <section class="rounded-xl border border-zinc-800 bg-zinc-900/45 p-5">
    <h3 class="text-base font-semibold">{labels.watched}</h3>
    <p class="mt-1 text-zinc-400">{labels.watchedHelp}</p>
    <form class="mt-4 flex flex-wrap items-end gap-2" onsubmit={add}>
      <div class="grid gap-1">
        <span class="text-[12px] text-zinc-400" id="watch-protocol-label">
          {t.dashboard.protocol}
        </span>
        <select
          aria-labelledby="watch-protocol-label"
          class="rounded-md border border-zinc-700 bg-zinc-900 px-2 py-2"
          bind:value={protocol}
        >
          <option value="TCP">TCP</option>
          <option value="UDP">UDP</option>
        </select>
      </div>
      <div class="grid gap-1">
        <span class="text-[12px] text-zinc-400" id="watch-port-label">{t.dashboard.port}</span>
        <input
          aria-labelledby="watch-port-label"
          class="w-24 rounded-md border border-zinc-700 bg-zinc-900 px-2 py-2"
          type="number"
          min="1"
          max="65535"
          required
          bind:value={port}
          oninput={() => (inputError = "")}
        />
      </div>
      <button
        disabled={monitorPreferences.pending || preferences.watchedPorts.length >= 32}
        class="inline-flex items-center gap-2 rounded-md border border-zinc-700 px-3 py-2 hover:bg-zinc-800"
      >
        {labels.add}<ArrowRight size={14} />
      </button>
    </form>
    {#if inputError}<p class="mt-2 text-amber-300" role="alert">{inputError}</p>{/if}
    {#if preferences.watchedPorts.length >= 32}<p class="mt-2 text-zinc-400">{labels.limit}</p>{/if}
    <ul class="mt-3 divide-y divide-zinc-800">
      {#each preferences.watchedPorts as watch (key(watch))}
        <li class="flex items-center justify-between py-2">
          <span class="font-mono">{description(watch)}</span>
          <button
            type="button"
            class="rounded-md p-2 text-zinc-400 hover:bg-zinc-800"
            title={format(labels.remove, { port: description(watch) })}
            disabled={monitorPreferences.pending}
            onclick={() => remove(watch)}
          >
            <Trash2 size={15} />
          </button>
        </li>
      {:else}
        <li class="py-2 text-zinc-500">{labels.noWatches}</li>
      {/each}
    </ul>
  </section>
{/if}
{#if monitorPreferences.error}
  <p class="text-amber-300" role="alert">{labels.error}</p>
  {#if !monitorPreferences.value}
    <button
      class="self-start rounded-md border border-zinc-700 px-3 py-2 hover:bg-zinc-800"
      onclick={loadPreferences}
    >
      {labels.retry}
    </button>
  {/if}
{:else if !monitorPreferences.value && monitorPreferences.pending}
  <p role="status" class="text-zinc-400">{labels.loading}</p>
{/if}
