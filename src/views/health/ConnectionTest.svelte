<script lang="ts">
  import { CheckCircle2, Plug, TriangleAlert } from "@lucide/svelte"
  import { invoke } from "@tauri-apps/api/core"
  import { format, t } from "../../locales"
  import { health, testConnection } from "../../stores/health.svelte"
  import { milliseconds, winError } from "./format"

  const labels = t.health.connection
  let recovery = $state<"" | "pending" | "success" | "admin" | "failed">("")
  let result = $derived(health.probe)

  function submit(event: SubmitEvent) {
    event.preventDefault()
    recovery = ""
    if (health.draftPort !== undefined) void testConnection(health.draftHost, health.draftPort)
  }

  async function clearCache() {
    recovery = "pending"
    try {
      await invoke("clear_dns_cache")
      recovery = "success"
    } catch (reason) {
      recovery = reason === "admin" ? "admin" : "failed"
    }
  }
</script>

<section class="rounded-xl border border-zinc-800 bg-zinc-900/45 p-5">
  <h3 class="text-base font-semibold">{labels.title}</h3>
  <p class="mt-1 max-w-prose text-zinc-400">{labels.intro}</p>
  <form class="mt-4 flex flex-wrap items-end gap-2" onsubmit={submit}>
    <div class="grid min-w-40 grow gap-1">
      <span class="text-[12px] text-zinc-400" id="probe-host-label">{labels.host}</span>
      <input
        aria-labelledby="probe-host-label"
        class="rounded-md border border-zinc-700 bg-zinc-900 px-2.5 py-2"
        type="text"
        required
        maxlength="253"
        bind:value={health.draftHost}
        placeholder={labels.placeholder}
        autocapitalize="off"
        spellcheck="false"
      />
    </div>
    <div class="grid gap-1">
      <span class="text-[12px] text-zinc-400" id="probe-port-label">{t.dashboard.port}</span>
      <input
        aria-labelledby="probe-port-label"
        class="w-24 rounded-md border border-zinc-700 bg-zinc-900 px-2.5 py-2"
        type="number"
        min="1"
        max="65535"
        required
        bind:value={health.draftPort}
      />
    </div>
    <button
      class="inline-flex items-center gap-2 whitespace-nowrap rounded-md bg-emerald-300 px-3 py-2 font-semibold text-zinc-950 hover:bg-emerald-200 hover:text-zinc-950"
      disabled={health.probing || recovery === "pending"}
    >
      <Plug size={15} />{health.probing ? labels.running : labels.run}
    </button>
  </form>
  {#if health.probing}<p role="status" class="mt-3 text-zinc-400">{labels.pending}</p>{/if}
  {#if health.probeError}<p class="mt-3 text-amber-300" role="alert">
      {labels.errors[health.probeError]}
    </p>{/if}
</section>

{#if result}
  <section
    class="space-y-4 rounded-xl border border-zinc-800 bg-zinc-900/45 p-5"
    aria-live="polite"
  >
    <div>
      <h3 class="flex items-center gap-2 font-semibold">
        {#if result.connected}<CheckCircle2 class="text-emerald-300" size={17} />{labels.connected}
        {:else}<TriangleAlert class="text-amber-300" size={17} />{result.addresses.length
            ? labels.unreachable
            : labels.lookupFailed}{/if}
      </h3>
      <p class="mt-1 text-zinc-400">
        {format(labels.target, { host: result.host, port: result.port })}
      </p>
    </div>
    <dl class="space-y-3 select-text">
      <div>
        <dt class="text-[12px] text-zinc-400">{labels.lookup}</dt>
        <dd class="mt-1">
          {result.resolveMs === null ? labels.direct : milliseconds.format(result.resolveMs)}
          {#if result.resolveError}<span class="ml-1 text-[12px] text-zinc-400">
              {winError(result.resolveError)}
            </span>{/if}
        </dd>
        {#if result.addresses.length}
          <dd class="mt-1 break-all font-mono text-[12px]">{result.addresses.join(" · ")}</dd>
        {/if}
      </div>
      {#if result.connected && result.connectMs !== null}
        <div>
          <dt class="text-[12px] text-zinc-400">{labels.handshake}</dt>
          <dd class="mt-1">{result.connected} · {milliseconds.format(result.connectMs)}</dd>
        </div>
      {/if}
      {#if result.attempts.length}
        <div>
          <dt class="text-[12px] text-zinc-400">{labels.attempts}</dt>
          {#each result.attempts as attempt}
            <dd class="mt-1 flex justify-between gap-2">
              <span class="font-mono text-[12px]">{attempt.address}</span><span>
                {labels.errors[attempt.error]}
              </span>
            </dd>
          {/each}
        </div>
      {/if}
    </dl>
    <p class="text-[12px] text-zinc-400">
      {result.connected
        ? labels.successHelp
        : result.addresses.length
          ? labels.tcpHelp
          : labels.dnsHelp}
    </p>
  </section>
  {#if !result.addresses.length}
    <section class="rounded-xl border border-zinc-800 bg-zinc-900/45 p-5">
      <h3 class="font-semibold">{labels.recovery.title}</h3>
      <p class="mt-1 text-zinc-400">{labels.recovery.help}</p>
      <button
        onclick={clearCache}
        disabled={recovery === "pending"}
        class="mt-3 rounded-md border border-zinc-700 px-3 py-2 hover:bg-zinc-800"
      >
        {recovery === "pending" ? labels.recovery.clearing : labels.recovery.clear}
      </button>
      {#if recovery && recovery !== "pending"}
        <p role="status" class="mt-2 text-zinc-300">{labels.recovery[recovery]}</p>
      {/if}
    </section>
  {/if}
{/if}
