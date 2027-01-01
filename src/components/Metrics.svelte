<script lang="ts">
  import { t } from "../locales"
  import { ArrowDownLeft, ArrowUpRight, Waypoints, Cable } from "@lucide/svelte"
  import { network } from "../stores/network.svelte"
  import { rate } from "../utils/network"
  const metrics = [
    ["connections", t.common.connections, Waypoints, "#b7a3ff"],
    ["ports", t.common.openPorts, Cable, "#71bdff"],
    ["down", t.common.down, ArrowDownLeft, "#58e2ad"],
    ["up", t.common.up, ArrowUpRight, "#ffb479"],
  ] as const
  function points(values: number[]) {
    const max = Math.max(...values, 1)
    return values
      .map((v, i) => [100 - (values.length - 1 - i) * 1.69, 32 - (28 * v) / max].join(","))
      .join(" ")
  }
</script>

<section class="grid grid-cols-4 border-b border-zinc-800 py-4">
  {#each metrics as [field, title, Icon, color]}
    {@const value = network.history.at(-1)?.[field]}
    {@const traffic = field === "down" || field === "up"}
    {@const missing = traffic && !network.frame?.live}
    <div class="metric" style:color>
      <div class="flex items-center gap-2">
        <Icon size={16} /><span class="text-zinc-400">{title}</span>
      </div>
      <strong>
        {value === undefined ? "–" : traffic ? rate(value, !!network.frame?.live) : value}
      </strong>
      {#if missing}<small>{t.dashboard.inactive}</small>
      {:else}
        {@const line = points(network.history.map((h) => h[field]))}
        <svg viewBox="0 0 100 36" aria-hidden="true">
          <defs>
            <linearGradient id={field} x2="0" y2="1">
              <stop stop-color={color} stop-opacity=".15" /><stop
                offset="1"
                stop-color={color}
                stop-opacity="0"
              />
            </linearGradient>
          </defs>
          <polygon points={"0,36 " + line + " 100,36"} fill={"url(#" + field + ")"} /><polyline
            points={line}
            fill="none"
            stroke={color}
            stroke-width="1.4"
            stroke-linejoin="round"
          />
        </svg>
      {/if}
    </div>
  {/each}
</section>

<style>
  .metric {
    position: relative;
    padding: 0 26px;
    border-right: 1px solid #27272a;
  }
  .metric:last-child {
    border: 0;
  }
  strong {
    display: block;
    color: white;
    font-size: clamp(20px, 1.9vw, 26px);
    font-weight: 550;
    letter-spacing: -0.04em;
    margin-top: 3px;
  }
  svg,
  small {
    position: absolute;
    right: 9%;
    bottom: 6px;
    color: #9999a4;
  }
  svg {
    width: 30%;
    overflow: visible;
  }
</style>
