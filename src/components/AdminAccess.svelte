<script lang="ts">
  import { ShieldCheck, ShieldAlert } from "@lucide/svelte"
  import { t } from "../locales"
  import { access, restartAdmin, toggleAdmin } from "../stores/access.svelte"
  import { update } from "../stores/updates.svelte"

  let { settings = false }: { settings?: boolean } = $props()
  const disabled = $derived(
    access.busy || update.status === "progress" || update.status === "installing",
  )
</script>

{#if access.status}
  <div class={["access", { settings }]}>
    {#if !access.status.elevated}
      <span class="notice" role="status">
        <ShieldAlert size={15} />{access.error || t.access.limited}
      </span>
      <button type="button" class="restart" {disabled} onclick={restartAdmin}>
        <ShieldCheck size={14} />{access.busy ? t.access.waiting : t.access.restart}
      </button>
    {:else if settings}
      <span class="flex items-center gap-2 text-emerald-300">
        <ShieldCheck size={16} />{t.access.granted}
      </span>
      {#if access.error}<span role="alert">{access.error}</span>{/if}
    {/if}
    {#if settings}
      <label>
        <input
          type="checkbox"
          checked={access.status.always}
          {disabled}
          onchange={(e) => {
            e.currentTarget.checked = !!access.status?.always
            void toggleAdmin()
          }}
        />
        {t.access.always}
      </label>
      <p>{t.access.hint}</p>
    {/if}
  </div>
{/if}

<style>
  .access,
  .notice,
  .restart,
  label {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .access {
    gap: 14px;
  }
  .notice {
    color: #f6c784;
  }
  .restart {
    background: #193329;
    color: #8ef1c6;
    border: 1px solid #335c49;
    border-radius: 7px;
    padding: 4px 10px;
    font-weight: 550;
  }
  .restart:hover {
    background: #224636;
  }
  .settings {
    align-items: flex-start;
    flex-direction: column;
    gap: 10px;
  }
  label {
    cursor: pointer;
    width: auto;
    height: auto;
    padding: 0;
    border: 0;
    background: none;
    color: #eee;
    margin-top: 6px;
  }
  input {
    flex: none;
    accent-color: #66e8ae;
    width: 15px;
    height: 15px;
    outline-offset: 3px;
  }
  input:focus-visible {
    outline: 2px solid #66e8ae;
  }
  p {
    color: #aaaab4;
    line-height: 1.55;
  }
</style>
