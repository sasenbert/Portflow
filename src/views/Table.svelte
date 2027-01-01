<script lang="ts">
  import { t } from "../locales"
  import type { Row, Selection } from "../types"
  import { key, endpoint, rate, protocol, related, totals } from "../utils/network"
  import { network } from "../stores/network.svelte"
  let { rows, ports, select }: { rows: Row[]; ports: boolean; select: (s: Selection) => void } =
    $props()
  let sort = $state<"name" | "port" | "up" | "down">("port")
  let dir = $state(1)
  function order(k: typeof sort) {
    dir = k === sort ? -dir : k === "port" || k === "name" ? 1 : -1
    sort = k
  }
  let entries = $derived.by(() => {
    let connections = network.frame?.rows.filter((r) => r.peer) ?? []
    return rows
      .filter((r) => !!r.peer !== ports)
      .map((r) => (ports ? { ...r, ...totals(connections.filter((c) => related(r, c))) } : r))
      .sort((a, b) => dir * (sort === "name" ? a.name.localeCompare(b.name) : a[sort] - b[sort]))
  })
  const columns = $derived([
    ["port", t.dashboard.port],
    ["name", t.dashboard.program],
    ["", t.dashboard.protocol],
    ["", t.dashboard.service],
    ["", ports ? t.dashboard.address : t.common.remote],
    ["down", t.common.down],
    ["up", t.common.up],
  ] as const)
</script>

<div class="overflow-auto h-full">
  <table>
    <thead>
      <tr>
        {#each columns as [field, title]}
          <th>
            {#if field}<button onclick={() => order(field)}>
                {title}
                {sort === field ? (dir === 1 ? "↑" : "↓") : ""}
              </button>{:else}{title}{/if}
          </th>
        {/each}
      </tr>
    </thead>
    <tbody>
      {#each entries as r (key(r))}
        <tr onclick={() => select({ kind: "socket", row: r })}>
          <td>
            <button
              class="text-white font-semibold"
              onclick={(e) => {
                e.stopPropagation()
                select({ kind: "socket", row: r })
              }}
            >
              {r.port}
            </button>
          </td>
          <td>{r.name} <small>{t.common.pid} {r.pid}</small></td><td>{protocol(r)}</td><td>
            {r.service ?? "–"}
          </td><td>{r.peer ? endpoint(r.peer, r.remote) : r.local}</td>
          <td>{rate(r.down, !!network.frame?.live)}</td><td>{rate(r.up, !!network.frame?.live)}</td>
        </tr>
      {:else}<tr><td colspan="7">{t.common.empty}</td></tr>{/each}
    </tbody>
  </table>
</div>

<style>
  table {
    width: 100%;
    text-align: left;
    white-space: nowrap;
    color: #c5c5ce;
  }
  thead {
    position: sticky;
    top: 0;
    background: var(--panel);
    color: #aaaab4;
  }
  th,
  td {
    padding: 9px 16px;
    font-weight: 450;
    border-bottom: 1px solid #27272b;
  }
  tbody tr {
    cursor: pointer;
    content-visibility: auto;
    contain-intrinsic-size: auto 45px;
  }
  tbody tr:hover {
    background: #1b1b20;
  }
  small {
    color: var(--muted);
    margin-left: 5px;
    font: 11px var(--mono);
  }
  th {
    font-weight: 550;
    font-size: 12px;
  }
  td:first-child,
  td:nth-child(5) {
    font: 13px var(--mono);
  }
  td:nth-child(5) {
    user-select: text;
  }
  td:nth-child(n + 6),
  th:nth-child(n + 6) {
    text-align: right;
  }
  th:first-child,
  td:first-child {
    padding-left: 24px;
  }
  th:last-child,
  td:last-child {
    padding-right: 24px;
  }
  @media (max-width: 1000px) {
    th,
    td {
      padding-inline: 10px;
    }
  }
</style>
