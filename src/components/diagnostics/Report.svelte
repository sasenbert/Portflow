<script lang="ts">
  import { invoke } from "@tauri-apps/api/core"
  import { FolderOpen, Sparkles } from "@lucide/svelte"
  import { project } from "../../config/project"
  import { format, locale, t } from "../../locales"
  import type { DiagnosticReport } from "../../stores/diagnostics.svelte"
  import { rate } from "../../utils/network"

  let { report }: { report: DiagnosticReport } = $props()
  const labels = t.details.diagnostics
  const number = new Intl.NumberFormat(locale)
  const date = new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeStyle: "medium" })
  const seconds = new Intl.NumberFormat(locale, { style: "unit", unit: "second" })
  const size = new Intl.NumberFormat(locale, { style: "unit", unit: "kilobyte", maximumFractionDigits: 1 })
  let outcome = $state<"copied" | "copyError" | "folderError" | "">("")
  let prompt = $derived(format(labels.prompt.join("\n"), {
    app: project.name,
    version: report.appVersion,
    started: new Date(report.startedAtMs).toISOString(),
    duration: report.durationMs,
    elevated: report.elevated ? labels.yes : labels.no,
    reason: labels.endReasons[report.endReason],
    samples: report.samples,
    errors: report.captureErrors,
    traffic: report.trafficSamples,
    alerts: report.alerts,
    ports: report.peakPorts,
    connections: report.peakConnections,
    down: report.trafficSamples ? report.peakDown : labels.unavailable,
    up: report.trafficSamples ? report.peakUp : labels.unavailable,
    folder: report.folder,
    log: report.log,
  }))

  async function copyPrompt() {
    try {
      await navigator.clipboard.writeText(prompt)
      outcome = "copied"
    } catch {
      outcome = "copyError"
    }
  }

  async function openFolder() {
    try {
      await invoke("open_diagnostics_folder")
      outcome = ""
    } catch {
      outcome = "folderError"
    }
  }
</script>

<section class="space-y-4">
  <div>
    <h3 class="font-semibold">{labels.summary}</h3>
    <p class="mt-1 text-zinc-400">{labels.endReasons[report.endReason]}</p>
  </div>
  <dl class="grid grid-cols-2 gap-3 rounded-lg border border-zinc-800 p-3">
    {#each [
      [labels.started, date.format(report.startedAtMs)],
      [labels.duration, seconds.format(Math.round(report.durationMs / 1000))],
      [labels.samples, number.format(report.samples)],
      [labels.errors, number.format(report.captureErrors)],
      [labels.trafficSamples, number.format(report.trafficSamples)],
      [labels.alerts, number.format(report.alerts)],
      [labels.peakPorts, number.format(report.peakPorts)],
      [labels.peakConnections, number.format(report.peakConnections)],
      [t.common.down, rate(report.peakDown, report.trafficSamples > 0)],
      [t.common.up, rate(report.peakUp, report.trafficSamples > 0)],
      [labels.admin, report.elevated ? labels.yes : labels.no],
      [labels.fileSize, size.format(report.bytes / 1000)],
    ] as [label, value]}
      <div>
        <dt class="text-xs text-zinc-400">{label}</dt>
        <dd class="mt-0.5">{value}</dd>
      </div>
    {/each}
  </dl>
  <dl class="space-y-2 [overflow-wrap:anywhere]">
    <div><dt class="text-zinc-400">{labels.folder}</dt><dd class="font-mono text-xs">{report.folder}</dd></div>
    <div><dt class="text-zinc-400">{labels.log}</dt><dd class="font-mono text-xs">{report.log}</dd></div>
  </dl>
  <div class="flex flex-wrap gap-2">
    <button class="inline-flex items-center gap-2 rounded-md border border-zinc-700 px-3 py-2" onclick={openFolder}>
      <FolderOpen size={15} />{labels.openFolder}
    </button>
    <button class="inline-flex items-center gap-2 rounded-md bg-emerald-300 px-3 py-2 font-semibold text-zinc-950 hover:bg-emerald-200 hover:text-zinc-950" onclick={copyPrompt}>
      <Sparkles size={15} />{labels.ai}
    </button>
  </div>
  <p class="text-xs text-zinc-400">{labels.share}</p>
  {#if outcome}
    <p role="status">{labels[outcome]}</p>
    {#if outcome === "copyError"}
      <textarea class="w-full rounded-md border border-zinc-700 p-2" readonly value={prompt} rows={7} aria-label={labels.ai} onfocus={(event) => event.currentTarget.select()}></textarea>
    {/if}
  {/if}
</section>
