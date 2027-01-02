<script lang="ts">
  import { AlertCircle, CheckCircle2, CircleMinus, ChevronRight } from "@lucide/svelte"
  import { format, t } from "../../locales"
  import type { HealthCheck } from "../../stores/health.svelte"
  import { findings, linkSpeed, number, seconds, winError } from "./format"

  let { check, inspect }: { check: HealthCheck; inspect: (pid: number) => void } = $props()
  const labels = t.health.measurement
  const icons = { good: CheckCircle2, attention: AlertCircle, unknown: CircleMinus }
  let assessments = $derived(
    findings(check).map((finding) => ({ finding, Icon: icons[finding.tone] })),
  )
  let states = $derived(check.socketStates?.totals)
  let showDown = $state(false)
  let visible = $derived((check.adapters ?? []).filter((adapter) => showDown || adapter.up))
  let hiddenCount = $derived(
    (check.adapters?.length ?? 0) - (check.adapters?.filter((a) => a.up).length ?? 0),
  )
  const adapterName = (index: number) =>
    check.adapters?.find((adapter) => adapter.index === index)?.name ||
    format(labels.interfaceIndex, { index })
</script>

<div class="grid gap-3 md:grid-cols-3">
  {#each assessments as { finding, Icon }}
    <section class="rounded-xl border border-zinc-800 bg-zinc-900/45 p-4">
      <h3 class="flex items-center gap-2 text-[12px] font-medium text-zinc-400">
        <Icon
          size={16}
          class={finding.tone === "good"
            ? "text-emerald-300"
            : finding.tone === "attention"
              ? "text-amber-300"
              : "text-zinc-400"}
        />
        {finding.label}
      </h3>
      <p class="mt-2 text-[15px] font-semibold">{finding.result}</p>
      <p class="mt-1 text-[12px] leading-relaxed text-zinc-400">{finding.detail}</p>
    </section>
  {/each}
</div>

<section class="overflow-hidden rounded-xl border border-zinc-800 bg-zinc-900/45">
  <div class="flex items-center justify-between gap-3 border-b border-zinc-800 px-4 py-3">
    <h3 class="font-semibold">{labels.adapters}</h3>
    {#if hiddenCount}
      <button
        onclick={() => (showDown = !showDown)}
        class="rounded-md border border-zinc-700 px-2.5 py-1 text-[12px] text-zinc-300 hover:bg-zinc-800"
      >
        {showDown
          ? labels.hideInactive
          : format(labels.showInactive, { count: number.format(hiddenCount) })}
      </button>
    {/if}
  </div>
  {#each visible as adapter (adapter.index)}
    <details class="group border-b border-zinc-800 last:border-b-0">
      <summary
        class="flex cursor-pointer list-none items-center gap-3 px-4 py-3 hover:bg-zinc-800/50"
      >
        <ChevronRight size={16} class="shrink-0 text-zinc-500 group-open:rotate-90" />
        <span class="min-w-0 flex-1">
          <span class="block truncate font-medium">
            {adapter.name || adapterName(adapter.index)}
          </span>
          <span class="block truncate text-[12px] text-zinc-400" title={adapter.description}>
            {adapter.description}
          </span>
        </span>
        {#if adapter.up && adapter.receiveLinkBps}
          <span class="hidden whitespace-nowrap text-[12px] text-zinc-400 sm:inline">
            {linkSpeed(adapter.receiveLinkBps)}
          </span>
        {/if}
        <span
          class={[
            "rounded px-2 py-0.5 text-[12px]",
            adapter.up ? "bg-emerald-400/10 text-emerald-300" : "bg-zinc-800 text-zinc-400",
          ]}
        >
          {adapter.up ? labels.up : labels.down}
        </span>
      </summary>
      <dl class="grid grid-cols-2 gap-3 border-t border-zinc-800 px-6 py-3 text-[12px] select-text">
        <div class="col-span-2">
          <dt class="text-zinc-400">{labels.addresses}</dt>
          <dd class="mt-1 wrap-anywhere font-mono">
            {adapter.addresses?.join(" · ") ||
              (adapter.addresses ? labels.noAddresses : t.common.unavailable)}
          </dd>
        </div>
        {#each [[labels.linkReceive, linkSpeed(adapter.receiveLinkBps)], [labels.linkSend, linkSpeed(adapter.sendLinkBps)], [labels.mtu, adapter.mtu ? number.format(adapter.mtu) : t.common.unavailable], [labels.interfaceId, number.format(adapter.index)], [labels.trafficSample, adapter.delta ? format( labels.bytePair, { received: number.format(adapter.delta.received), sent: number.format(adapter.delta.sent) } ) : t.common.unavailable], [labels.errorsSample, adapter.delta ? format( labels.errorPair, { errors: number.format(adapter.delta.receiveErrors + adapter.delta.sendErrors), discards: number.format(adapter.delta.receiveDiscards + adapter.delta.sendDiscards) } ) : t.common.unavailable]] as [label, value]}
          <div>
            <dt class="text-zinc-400">{label}</dt>
            <dd class="mt-1">{value}</dd>
          </div>
        {/each}
      </dl>
    </details>
  {:else}
    <p class="px-4 py-3 text-zinc-400">
      {check.adapters ? labels.noAdapters : winError(check.adapterError)}
    </p>
  {/each}
</section>

<details class="group rounded-xl border border-zinc-800 bg-zinc-900/45">
  <summary class="flex cursor-pointer list-none items-center gap-2 px-4 py-3 font-semibold">
    <ChevronRight size={16} class="text-zinc-500 group-open:rotate-90" />{labels.routes}
  </summary>
  <div class="space-y-3 border-t border-zinc-800 px-4 py-3">
    {#if check.defaultRoutes?.length}
      <div class="grid grid-cols-[auto_1fr_1fr_auto] items-baseline gap-x-3 gap-y-2 select-text">
        <span class="text-[12px] text-zinc-400">{labels.family}</span>
        <span class="text-[12px] text-zinc-400">{labels.interfaceId}</span>
        <span class="text-[12px] text-zinc-400">{labels.gateway}</span>
        <span class="text-[12px] text-zinc-400">{labels.routeMetric}</span>
        {#each check.defaultRoutes as route}
          <span>IPv{route.family}</span>
          <span>{adapterName(route.interfaceIndex)}</span>
          <span class="wrap-anywhere font-mono text-[12px]">{route.gateway ?? labels.onLink}</span>
          <span>{number.format(route.routeMetric)}</span>
        {/each}
      </div>
      <p class="text-[12px] text-zinc-400">{labels.routeMetricHelp}</p>
    {:else}
      <p class="text-zinc-400">
        {check.defaultRoutes ? labels.noRoutes : winError(check.routeError)}
      </p>
    {/if}
  </div>
</details>

<details class="group rounded-xl border border-zinc-800 bg-zinc-900/45">
  <summary class="flex cursor-pointer list-none items-center gap-2 px-4 py-3 font-semibold">
    <ChevronRight size={16} class="text-zinc-500 group-open:rotate-90" />{labels.tcp}
  </summary>
  <div class="space-y-4 border-t border-zinc-800 px-4 py-3">
    <p class="text-[12px] text-zinc-400">
      {format(labels.tcpWindow, { duration: seconds.format(check.durationMs / 1000) })}
    </p>
    <dl class="grid grid-cols-2 gap-3">
      {#each check.tcp as counters, i}
        <div class="rounded-md border border-zinc-800 p-3">
          <dt class="font-medium">IPv{i ? 6 : 4}</dt>
          <dd class="mt-1 text-[12px] text-zinc-400">
            {counters
              ? format(labels.tcpCounts, {
                  sent: number.format(counters.sentSegments),
                  retransmitted: number.format(counters.retransmittedSegments),
                  failed: number.format(counters.failedOpens),
                  resets: number.format(counters.resets),
                })
              : t.common.unavailable}
          </dd>
        </div>
      {/each}
    </dl>
    {#if check.socketStates && states}
      <dl class="grid grid-cols-4 gap-3">
        {#each [[labels.established, number.format(states.established)], [labels.synSent, number.format(states.synSent)], [labels.closeWait, number.format(states.closeWait)], [labels.timeWait, number.format(states.timeWait)]] as [label, value]}
          <div>
            <dt class="text-[12px] text-zinc-400">{label}</dt>
            <dd class="text-base font-medium">{value}</dd>
          </div>
        {/each}
      </dl>
      {#if check.socketStates.owners.length}
        <h4 class="font-medium">{labels.owners}</h4>
        <div class="divide-y divide-zinc-800">
          {#each check.socketStates.owners as owner (owner.pid)}
            <button
              type="button"
              class="flex w-full items-center gap-2 px-1 py-2 text-left hover:bg-zinc-800"
              title={labels.inspect}
              onclick={() => inspect(owner.pid)}
            >
              <span class="min-w-0 flex-1 truncate">
                {owner.name ?? format(labels.pid, { pid: owner.pid })}
              </span>
              <span class="text-right text-[12px] text-zinc-400">
                {format(labels.ownerCounts, {
                  syn: number.format(owner.synSent),
                  close: number.format(owner.closeWait),
                })}
              </span>
              <ChevronRight size={14} class="shrink-0 text-zinc-500" />
            </button>
          {/each}
        </div>
      {/if}
      <p class="text-[12px] text-zinc-400">{labels.stateHelp}</p>
    {:else}
      <p class="text-zinc-400">{winError(check.socketError)}</p>
    {/if}
  </div>
</details>
