<script lang="ts">
  import {
    CircleHelp,
    EthernetPort,
    ExternalLink,
    Network,
    Router,
    ShieldCheck,
  } from "@lucide/svelte"
  import { t } from "../../locales"
  import { openSettings, type SettingsPage } from "../../stores/health.svelte"

  let failed = $state(false)
  const links = [
    ["network", Router, t.health.tools.network],
    ["adapters", EthernetPort, t.health.tools.adapters],
    ["proxy", Network, t.health.tools.proxy],
    ["vpn", ShieldCheck, t.health.tools.vpn],
    ["help", CircleHelp, t.health.tools.help],
  ] as const

  async function open(page: SettingsPage) {
    failed = false
    try {
      await openSettings(page)
    } catch {
      failed = true
    }
  }
</script>

<section class="rounded-xl border border-zinc-800 bg-zinc-900/45 p-4">
  <h3 class="font-semibold">{t.health.tools.title}</h3>
  <div class="mt-2 grid gap-1">
    {#each links as [page, Icon, text]}
      <button
        onclick={() => open(page)}
        class="flex items-center gap-2.5 rounded-md px-2 py-2 text-left text-zinc-300 hover:bg-zinc-800"
      >
        <Icon size={16} class="text-zinc-400" />{text}<ExternalLink
          size={13}
          class="ml-auto text-zinc-500"
        />
      </button>
    {/each}
  </div>
  {#if failed}<p class="mt-2 text-amber-300" role="alert">{t.health.tools.error}</p>{/if}
</section>
