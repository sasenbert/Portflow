<script lang="ts">
  import { Bell, List, Settings2 } from "@lucide/svelte"
  import { locale, t } from "../locales"
  import { network, readAlerts } from "../stores/network.svelte"

  let { settings }: { settings: () => void } = $props()
  let activity = $state(false)
  const date = new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeStyle: "medium" })
  const tabs = [
    [false, Bell, t.common.alerts],
    [true, List, t.common.activity],
  ] as const
  let entries = $derived(
    network.alerts.filter((entry) => (activity ? !entry.attention : entry.attention)),
  )
  $effect(() => {
    if (!activity) readAlerts()
  })
</script>

<div class="mb-4 flex gap-2 rounded-lg border border-zinc-800 bg-zinc-900/60 p-1">
  {#each tabs as [isActivity, Icon, text]}
    <button
      aria-pressed={activity === isActivity}
      class={[
        "flex flex-1 items-center justify-center gap-2 rounded-md py-2",
        activity === isActivity ? "bg-zinc-800 font-medium" : "text-zinc-400 hover:bg-zinc-800/60",
      ]}
      onclick={() => (activity = isActivity)}
    >
      <Icon size={15} />{text}
    </button>
  {/each}
</div>
<p class="text-zinc-400">{activity ? t.details.activityHelp : t.details.history}</p>
{#if !activity}
  <button class="my-3 flex items-center gap-2 text-emerald-300" onclick={settings}>
    <Settings2 size={15} />{t.details.manageWatches}
  </button>
{/if}
<ul class="mt-3 divide-y divide-zinc-800">
  {#each entries as alert (alert.id)}
    <li class="py-2.5">
      {alert.message}
      <small class="block text-zinc-400">{date.format(alert.atMs)}</small>
    </li>
  {:else}
    <li class="py-2 text-zinc-500">{activity ? t.details.noActivity : t.details.noAlerts}</li>
  {/each}
</ul>
