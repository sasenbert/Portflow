<script lang="ts">
  import { displayVersion } from "../config/project"
  import { Download, RefreshCw } from "@lucide/svelte"
  import { t, format } from "../locales"
  import { update, checkUpdate, installUpdate } from "../stores/updates.svelte"
  const copy = t.updates
  let seconds = $state(0)
  $effect(() => {
    const deadline = update.until
    const refresh = () => (seconds = Math.max(0, Math.ceil((deadline - Date.now()) / 1000)))
    if (!refresh()) return
    const timer = setInterval(() => {
      if (!refresh()) clearInterval(timer)
    }, 1000)
    return () => clearInterval(timer)
  })
</script>

<section>
  <strong>{copy.title}</strong>
  {#if update.status === "available"}
    <p role="status" class="text-emerald-300">
      {format(copy.available, { version: displayVersion(update.version) })}
    </p>
    <p>{copy.prompt}</p>
    <button onclick={installUpdate}><Download size={15} />{copy.install}</button>
  {:else if update.status === "progress"}
    <p>{copy.progress} {update.percent ? update.percent + "%" : ""}</p>
    <progress aria-label={copy.progress} max="100" value={update.percent || undefined}></progress>
  {:else if update.status === "installing"}
    <p>{copy.installing}</p>
  {:else}
    {#if update.status === "current"}<p role="status">
        {copy.current}
      </p>{:else if update.status === "error"}<p>
        {update.error}
      </p>{/if}
    {#if update.status === "cached"}<p>{copy.recheck}</p>{/if}
    <button disabled={update.running || seconds > 0} onclick={checkUpdate}>
      <RefreshCw
        size={14}
        class={update.running ? "motion-safe:animate-spin" : ""}
      />{update.running ? copy.checking : seconds ? format(copy.cooldown, { seconds }) : copy.check}
    </button>
  {/if}
</section>

<style>
  section {
    border-block: 1px solid #2b2b30;
    padding: 16px 0;
    margin-top: 18px;
  }
  p {
    margin-top: 7px;
    line-height: 1.55;
  }
  p:not(.text-emerald-300) {
    color: #aaaab4;
  }
  progress {
    width: 100%;
    accent-color: #62e6ae;
    margin-top: 8px;
  }
  button {
    display: flex;
    align-items: center;
    gap: 8px;
    background: #1f2724;
    border: 1px solid #314c41;
    color: #8cebc3;
    padding: 8px 12px;
    border-radius: 7px;
    margin-top: 12px;
  }
  button:disabled {
    opacity: 0.72;
  }
  button:hover:enabled {
    background: #283831;
  }
</style>
