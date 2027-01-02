<script lang="ts">
  import {
    Activity,
    ClipboardCopy,
    Network,
    Radio,
    SlidersHorizontal,
    Stethoscope,
  } from "@lucide/svelte"
  import { format, t } from "../../locales"
  import { checkHealth, health } from "../../stores/health.svelte"
  import { project } from "../../config/project"
  import CheckResults from "./CheckResults.svelte"
  import ConnectionTest from "./ConnectionTest.svelte"
  import MonitorSettings from "./MonitorSettings.svelte"
  import WindowsTools from "./WindowsTools.svelte"
  import { date, findings, seconds } from "./format"

  type Section = "overview" | "connection" | "settings"
  let {
    section = $bindable<Section>("overview"),
    inspect,
    record,
  }: { section: Section; inspect: (pid: number) => void; record: () => void } = $props()

  const labels = t.health
  const views = [
    ["overview", Stethoscope, labels.overview],
    ["connection", Network, labels.connectionTab],
    ["settings", SlidersHorizontal, labels.settingsTab],
  ] as const
  let copy = $state<"done" | "failed" | "">("")
  let report = $derived(
    health.check
      ? [
          format(labels.report, { app: project.name, version: project.version }),
          ...findings(health.check).map(
            (finding) => `${finding.label}: ${finding.result}. ${finding.detail}`,
          ),
          JSON.stringify({ system: health.check, connectionTest: health.probe }, null, 2),
        ].join("\n")
      : "",
  )

  async function copyReport() {
    try {
      await navigator.clipboard.writeText(report)
      copy = "done"
    } catch {
      copy = "failed"
    }
  }

  function runCheck() {
    copy = ""
    void checkHealth()
  }
</script>

<div class="min-h-0 flex-1 overflow-y-auto">
  <div class="mx-auto max-w-[1320px] px-5 pt-5 pb-6 sm:px-7">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <h1 class="text-[24px] leading-tight font-semibold tracking-tight">{labels.title}</h1>
      <button
        onclick={record}
        class="inline-flex items-center gap-2 rounded-md border border-zinc-700 px-3 py-2 font-medium hover:bg-zinc-800"
      >
        <Radio size={16} class="text-zinc-400" />{t.details.diagnostics.title}
      </button>
    </div>
    <div class="mt-5 flex flex-wrap gap-1 border-b border-zinc-800 pb-2" aria-label={labels.title}>
      {#each views as [view, Icon, text]}
        <button
          aria-pressed={section === view}
          class={[
            "flex items-center gap-2 rounded-md border px-3 py-2 font-medium",
            section === view
              ? "border-zinc-700 bg-zinc-800 text-zinc-100"
              : "border-transparent text-zinc-400 hover:bg-zinc-900",
          ]}
          onclick={() => (section = view)}
        >
          <Icon size={16} />{text}
        </button>
      {/each}
    </div>

    <div class="mt-4 grid items-start gap-4 grid-cols-[minmax(0,1fr)_minmax(190px,24%)]">
      <div class="flex min-w-0 flex-col gap-3">
        {#if section === "overview"}
          <section class="rounded-xl border border-zinc-800 bg-zinc-900/45 p-5">
            <div class="flex flex-wrap items-start justify-between gap-3">
              <div>
                <h2 class="flex items-center gap-2 text-base font-semibold">
                  <Activity size={17} class="text-emerald-300" />{labels.check}
                </h2>
                <p class="mt-1 max-w-md text-zinc-400">{labels.checkHelp}</p>
              </div>
              <button
                onclick={runCheck}
                disabled={health.checking}
                class="rounded-md bg-emerald-300 px-3 py-2 font-semibold whitespace-nowrap text-zinc-950 hover:bg-emerald-200 hover:text-zinc-950"
              >
                {health.checking ? labels.running : health.check ? labels.rerun : labels.run}
              </button>
            </div>
            {#if health.checking}<p role="status" class="mt-3 text-[12px] text-zinc-400">
                {labels.pending}
              </p>{/if}
            {#if health.checkError}<p role="alert" class="mt-3 text-amber-300">
                {labels.checkError}
              </p>{/if}
            {#if health.check}
              <div
                class="mt-4 flex flex-wrap items-center justify-between gap-2 border-t border-zinc-800 pt-3"
              >
                <p class="text-[12px] text-zinc-400">
                  {format(labels.sampled, {
                    at: date.format(health.check.atMs),
                    duration: seconds.format(health.check.durationMs / 1000),
                  })}
                </p>
                <button
                  onclick={copyReport}
                  class="flex items-center gap-2 rounded-md px-2 py-1 text-zinc-300 hover:bg-zinc-800"
                >
                  <ClipboardCopy size={15} />{labels.copy}
                </button>
              </div>
              {#if copy}<p role="status" class="mt-2 text-[12px] text-zinc-400">
                  {copy === "done" ? t.common.copied : t.common.copyError}
                  {labels.share}
                </p>{/if}
              {#if copy === "failed"}
                <textarea
                  class="mt-2 w-full rounded-md border border-zinc-700 p-2"
                  readonly
                  value={report}
                  rows={5}
                  aria-label={labels.copy}
                  onfocus={(event) => event.currentTarget.select()}></textarea>
              {/if}
            {/if}
          </section>
          {#if health.check}<CheckResults check={health.check} {inspect} />{/if}
        {:else if section === "connection"}
          <ConnectionTest />
        {:else}
          <MonitorSettings />
        {/if}
      </div>
      <aside class="min-w-0">
        <WindowsTools />
      </aside>
    </div>
  </div>
</div>
