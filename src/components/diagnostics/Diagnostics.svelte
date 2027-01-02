<script lang="ts">
  import { ClipboardList, Radio, X } from "@lucide/svelte"
  import { onMount } from "svelte"
  import { t } from "../../locales"
  import { diagnostics, setRecording, watchDiagnostics } from "../../stores/diagnostics.svelte"
  import Button from "../ui/Button.svelte"
  import Report from "./Report.svelte"

  const labels = t.details.diagnostics
  let dialog: HTMLDialogElement
  let active = $derived(diagnostics.status?.startedAtMs != null)
  let report = $derived(diagnostics.status?.report ?? null)
  let busy = $state(false)
  let error = $state("")
  onMount(watchDiagnostics)

  export function show() {
    error = ""
    dialog.showModal()
  }

  async function changeRecording(start: boolean) {
    busy = true
    error = ""
    try {
      await setRecording(start)
    } catch {
      error = start ? labels.startError : labels.stopError
    } finally {
      busy = false
    }
  }
</script>

<Button
  size="icon"
  class={active ? "text-red-400!" : ""}
  title={active ? labels.recording : report ? labels.viewReport : labels.title}
  onclick={show}
>
  {#if active}<Radio size={17} />{:else}<ClipboardList size={17} />{/if}
</Button>
<dialog
  bind:this={dialog}
  aria-labelledby="diagnostics-title"
  class="fixed inset-0 m-auto max-h-[85dvh] w-[min(34rem,calc(100vw-2rem))] overflow-auto rounded-xl border border-zinc-700 bg-(--panel) p-5 text-zinc-100 select-text backdrop:bg-black/60"
>
  <div class="mb-4 flex items-center justify-between">
    <h2 id="diagnostics-title" class="text-lg font-semibold">{labels.title}</h2>
    <Button size="icon" title={t.common.close} onclick={() => dialog.close()}><X size={18} /></Button>
  </div>
  {#if active}
    <p role="status" class="flex items-center gap-2 font-medium text-red-300"><Radio size={17} />{labels.recording}</p>
    <p class="mt-2 text-zinc-400">{labels.recordingHelp}</p>
  {:else if report}
    {#key report.log}<Report {report} />{/key}
  {:else}
    <p class="text-zinc-400">{labels.intro}</p>
  {/if}
  {#if error}<p class="mt-3 text-red-300" role="alert">{error}</p>{/if}
  <button
    class="mt-4 rounded-md border border-zinc-700 px-3 py-2 font-medium hover:bg-zinc-800"
    disabled={busy}
    onclick={() => changeRecording(!active)}
  >{active ? labels.stop : report ? labels.startNew : labels.start}</button>
</dialog>
