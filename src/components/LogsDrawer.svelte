<script lang="ts">
  import { t } from '../lib/i18n.svelte';
  import { app } from '../lib/store.svelte';
  import type { LogLevel } from '../lib/types';
  import Icon from './Icon.svelte';

  type Filter = LogLevel | 'all';

  const filters: Filter[] = ['all', 'error', 'warn', 'info', 'debug'];
  let filter = $state<Filter>('all');

  const filtered = $derived(
    filter === 'all' ? app.logs : app.logs.filter((entry) => entry.level === filter),
  );

  function close(): void {
    app.logsOpen = false;
  }

  function handleKey(event: KeyboardEvent): void {
    if (event.key === 'Escape' && app.logsOpen) close();
  }

  function clock(iso: string): string {
    const date = new Date(iso);
    return Number.isNaN(date.getTime())
      ? '--:--:--'
      : date.toLocaleTimeString('en-GB', { hour12: false });
  }
</script>

<svelte:window onkeydown={handleKey} />

{#if app.logsOpen}
  <div class="drawer-backdrop">
    <button
      type="button"
      class="drawer-backdrop-close"
      aria-label={t("Close logs")}
      onclick={close}
    ></button>
    <div
      class="logs-drawer"
      role="dialog"
      aria-modal="true"
      aria-label={t("Application logs")}
      tabindex="-1"
    >
      <header class="drawer-header">
        <div>
          <div class="drawer-title">
            <Icon name="terminal" size={15} />
            {t("Application logs")}
          </div>
          <div class="drawer-subtitle">{t("Live output from the Rust backend")}</div>
        </div>
        <button type="button" class="btn btn-icon btn-ghost" aria-label={t("Close logs")} onclick={close}>
          <Icon name="close" size={14} />
        </button>
      </header>

      <div class="drawer-toolbar">
        {#each filters as level (level)}
          <button
            type="button"
            class="log-filter"
            class:active={filter === level}
            onclick={() => (filter = level)}
          >
            {level === 'all' ? 'All' : level.toUpperCase()}
          </button>
        {/each}
        <span style="flex:1"></span>
        <button
          type="button"
          class="btn btn-sm btn-ghost"
          title={t("Refresh")}
          onclick={() => void app.refreshLogs()}
        >
          <Icon name="refresh" size={11} /> {t("Refresh")}
        </button>
        <button
          type="button"
          class="btn btn-sm btn-ghost"
          title={t("Open logs folder")}
          onclick={() => void app.openLogsFolder()}
        >
          <Icon name="folder" size={11} /> {t("Folder")}
        </button>
        <button
          type="button"
          class="btn btn-sm btn-ghost"
          title={t("Clear logs")}
          onclick={() => void app.clearLogs()}
        >
          <Icon name="trash" size={11} /> {t("Clear")}
        </button>
      </div>

      <div class="log-list">
        {#if filtered.length === 0}
          <div class="log-empty">
            {filter === 'all'
              ? 'No log entries yet. Backend activity will appear here.'
              : `No ${filter.toUpperCase()} entries.`}
          </div>
        {:else}
          {#each filtered as entry (entry.id)}
            <div class="log-row">
              <span class="log-time">{clock(entry.timestamp)}</span>
              <span class="log-level {entry.level}">{entry.level}</span>
              <span class="log-message">
                <span class="log-component">[{entry.component}]</span>
                {entry.message}
              </span>
            </div>
          {/each}
        {/if}
      </div>
    </div>
  </div>
{/if}
