<script lang="ts">
  import { t } from '../lib/i18n.svelte';
  import Icon from '../components/Icon.svelte';
  import { app } from '../lib/store.svelte';
  import type { TestResult, TestStatus } from '../lib/types';

  interface Stage {
    id: string;
    label: string;
    description: string;
  }

  const stages: Stage[] = [
    { id: 'detection', label: 'Process detection', description: 'Verify the process monitor and identity process state.' },
    { id: 'discord', label: 'Discord availability', description: 'Check whether a local Discord process exists.' },
    { id: 'capture', label: 'Capture integration', description: 'Check whether Medal is running for capture.' },
    { id: 'ipc', label: 'IPC transport', description: 'Open one of the discord-ipc-0…9 named pipes.' },
    { id: 'handshake', label: 'Handshake / READY', description: 'Send the client ID handshake and require a READY response.' },
    { id: 'set_activity', label: 'SET_ACTIVITY', description: 'Publish a probe activity and wait for Discord’s acknowledgement.' },
    { id: 'clear_activity', label: 'CLEAR_ACTIVITY', description: 'Remove the probe activity and verify the response.' },
    { id: 'reconnect', label: 'Reconnection', description: 'Close the probe connection and perform a second handshake.' },
  ];

  const placeholder = (stage: Stage): TestResult => ({
    id: stage.id,
    label: stage.label,
    status: 'skipped',
    detail: 'Not tested yet. Run the suite to perform a real check.',
    durationMs: 0,
  });

  const displayResults = $derived(
    stages.map(
      (stage) => app.lastTestResults.find((result) => result.id === stage.id) ?? placeholder(stage),
    ),
  );

  const counts = $derived({
    passed: displayResults.filter((result) => result.status === 'passed').length,
    failed: displayResults.filter((result) => result.status === 'failed').length,
    unavailable: displayResults.filter((result) => result.status === 'unavailable').length,
    skipped: displayResults.filter((result) => result.status === 'skipped').length,
  });

  function statusLabel(status: TestStatus): string {
    if (status === 'passed') return 'Correct';
    if (status === 'failed') return 'Error';
    if (status === 'unavailable') return 'Unavailable';
    return 'Not tested';
  }

  function statusIcon(status: TestStatus): 'check' | 'close' | 'alert' | 'clock' {
    if (status === 'passed') return 'check';
    if (status === 'failed') return 'close';
    if (status === 'unavailable') return 'alert';
    return 'clock';
  }
</script>

<div class="view">
  <header class="view-header">
    <div>
      <div class="eyebrow">{t("Diagnostics")}</div>
      <h1 class="view-title">{t("Test Center")}</h1>
      <p class="view-subtitle">
        Each stage performs a real operation against the current backend and Discord IPC. No
        result is marked correct unless the expected response was received.
      </p>
    </div>
    <div class="header-actions">
      <button
        type="button"
        class="btn"
        disabled={app.isBusy('preview')}
        title={t("Shows the configured activity in Discord for 15 seconds, then clears it")}
        onclick={() => void app.previewActivity()}
      >
        {#if app.isBusy('preview')}
          <Icon name="refresh" size={13} class="spin" /> {t("Previewing…")}
        {:else}
          <Icon name="spark" size={13} /> {t("Preview activity")}
        {/if}
      </button>
      <button
        type="button"
        class="btn btn-primary"
        disabled={app.testRunning}
        onclick={() => void app.runTestSuite()}
      >
        {#if app.testRunning}
          <Icon name="refresh" size={13} class="spin" /> Running…
        {:else}
          <Icon name="flask" size={13} /> Run test suite
        {/if}
      </button>
    </div>
  </header>

  <div class="test-summary">
    <div class="test-summary-copy">
      <span class="dot {app.testRunning ? 'dot-accent' : counts.failed > 0 ? 'dot-error' : counts.passed > 0 ? 'dot-live' : ''}"></span>
      {#if app.testRunning}
        Executing live probes…
      {:else if app.lastTestResults.length > 0}
        {counts.passed} correct · {counts.failed} error · {counts.unavailable} unavailable · {counts.skipped} not tested
      {:else}
        Suite not executed yet
      {/if}
    </div>
    <div style="display:flex;gap:6px;flex-wrap:wrap;">
      <span class="badge">App ID {app.config?.discord.applicationId || app.config?.gameIdentity.discord.applicationId ? 'configured' : 'missing'}</span>
      <span class="badge" class:badge-success={app.processOnline}>
        {app.status?.identity.processName ?? 'game_scarlett_master.exe'} {app.processOnline ? 'running' : 'idle'}
      </span>
      <span class="badge" class:badge-success={app.discordConnected}>
        Handshake {app.discordConnected ? 'active' : 'inactive'}
      </span>
      <span class="badge" class:badge-success={app.status?.identity.medal.running}>
        Medal {app.status?.identity.medal.running ? 'running' : 'offline'}
      </span>
    </div>
  </div>

  <div class="test-grid">
    {#each displayResults as result (result.id)}
      <article class="test-card {result.status}">
        <div class="test-status-icon">
          <Icon name={statusIcon(result.status)} size={14} />
        </div>
        <div class="test-copy">
          <div class="test-name">
            {result.label}
            <span class="badge" class:badge-success={result.status === 'passed'} class:badge-error={result.status === 'failed'} class:badge-warning={result.status === 'unavailable'}>
              {statusLabel(result.status)}
            </span>
          </div>
          <div class="test-detail">{result.detail}</div>
        </div>
        <span class="test-timing">{result.durationMs > 0 ? `${result.durationMs} ms` : '—'}</span>
      </article>
    {/each}
  </div>
</div>
