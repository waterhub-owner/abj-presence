<script lang="ts">
  import { t } from '../lib/i18n.svelte';
  import Icon from '../components/Icon.svelte';
  import { app } from '../lib/store.svelte';
  import { formatClock, formatDuration, shortId } from '../lib/format';

  let now = $state(Date.now());

  $effect(() => {
    const timer = window.setInterval(() => (now = Date.now()), 1_000);
    return () => window.clearInterval(timer);
  });

  const identity = $derived(app.status?.identity);
  const sessionActive = $derived(identity?.state === 'sessionActive');
  const startedAt = $derived(identity?.sessionStartedAt ?? null);
  const elapsed = $derived(startedAt ? Math.max(0, Math.floor((now - startedAt) / 1_000)) : 0);
  const presenceEnabled = $derived(app.status?.presence.enabled ?? false);

  const heroTitle = $derived(
    sessionActive
      ? `${identity?.gameName ?? 'Game'} session is live`
      : identity?.enabled
        ? 'Identity armed'
        : 'Identity disabled',
  );

  const heroDescription = $derived(
    sessionActive
      ? 'The Game Identity Engine is tracking this session. Discord presence follows the real session state and is cleared when it ends.'
      : identity?.enabled
        ? identity.processRunning
          ? 'The monitored process is running. Start a session or enable automatic start.'
          : 'ABJ is waiting for the configured process before it starts a session.'
        : 'Enable the identity to arm the engine. Nothing is published to Discord while it is disabled.',
  );

  const rpcLabel = $derived(
    app.presenceActive ? 'Published' : app.status?.presence.lastError ? 'Error' : 'Idle',
  );
</script>

<div class="view">
  <header class="view-header">
    <div>
      <div class="eyebrow">{t("Command center")}</div>
      <h1 class="view-title">{t("Dashboard")}</h1>
      <p class="view-subtitle">
        Live state of the Game Identity Engine, the Discord IPC connection and your capture
        integrations.
      </p>
    </div>
    <div class="header-actions">
      <button type="button" class="btn" onclick={() => void app.openLogs()}>
        <Icon name="terminal" size={13} /> {t("Logs")}
      </button>
      <button
        type="button"
        class="btn btn-primary"
        disabled={!identity?.discordConfigured || app.isBusy('discord-test')}
        onclick={() => void app.testDiscord()}
      >
        {#if app.isBusy('discord-test')}
          <Icon name="refresh" size={13} class="spin" />
        {:else}
          <Icon name="plug" size={13} />
        {/if}
        Test Discord
      </button>
    </div>
  </header>

  <section class="hero-card" aria-label={t("Identity status")}>
    <div class="hero-main">
      <div class="status-orb" class:live={sessionActive}>
        <Icon name={sessionActive ? 'activity' : 'gamepad'} size={25} />
      </div>
      <div class="hero-copy">
        <div class="hero-kicker">
          <span class="dot {sessionActive ? 'dot-live' : identity?.enabled ? 'dot-accent' : ''}"></span>
          {t("Game Identity Engine")}
        </div>
        <h2 class="hero-title">{heroTitle}</h2>
        <p class="hero-description">{heroDescription}</p>
        <div class="hero-badges">
          <span class="badge" class:badge-success={identity?.processRunning}>
            <Icon name="gamepad" size={10} /> {identity?.processName ?? 'game_scarlett_master.exe'}
            {identity?.processRunning ? 'running' : 'idle'}
          </span>
          <span class="badge" class:badge-success={app.discordConnected}>
            <Icon name="discord" size={10} /> Discord {app.discordConnected ? 'verified' : 'offline'}
          </span>
          <span class="badge" class:badge-info={app.presenceActive}>
            <Icon name="activity" size={10} /> RPC {rpcLabel}
          </span>
          <span class="badge">
            <Icon name="spark" size={10} /> {identity?.gameName ?? 'Grand Theft Auto VI'}
          </span>
        </div>
        <div class="hero-actions">
          <button
            type="button"
            class="btn btn-primary"
            disabled={sessionActive || app.isBusy('session-start') || !identity?.enabled || !identity?.processRunning}
            onclick={() => void app.startIdentitySession()}
          >
            <Icon name="play" size={12} /> {t("Start session")}
          </button>
          <button
            type="button"
            class="btn"
            disabled={!sessionActive || app.isBusy('session-stop')}
            onclick={() => void app.stopIdentitySession()}
          >
            <Icon name="pause" size={12} /> {t("End session")}
          </button>
          <button type="button" class="btn" onclick={() => app.setSection('game-identity')}>
            <Icon name="settings" size={12} /> {t("Identity")}
          </button>
        </div>
      </div>
    </div>
    <div class="hero-timer-block">
      <div class="timer-label">{t("Session timer")}</div>
      <div class="timer" aria-live="off">{formatDuration(elapsed)}</div>
      <div class="timer-caption">
        {startedAt ? `Started at ${formatClock(startedAt)}` : 'Starts with a real session'}
      </div>
      <div class="timer-caption" style="margin-top:3px">
        {identity?.sessionCount ?? 0} sessions this run
      </div>
    </div>
  </section>

  <div class="metric-grid">
    <article class="metric-card">
      <div class="metric-top">
        <span class="metric-label">{t("Identity")}</span>
        <span class="metric-icon"><Icon name="spark" size={13} /></span>
      </div>
      <div class="metric-value">
        {identity?.enabled ? (sessionActive ? 'Session active' : 'Armed') : 'Disabled'}
      </div>
      <div class="metric-meta">{identity?.identityId ?? 'abj.gta6'}</div>
    </article>
    <article class="metric-card">
      <div class="metric-top">
        <span class="metric-label">Discord</span>
        <span class="metric-icon"><Icon name="discord" size={13} /></span>
      </div>
      <div class="metric-value">{app.discordConnected ? 'Handshake OK' : 'Disconnected'}</div>
      <div class="metric-meta">
        {app.discordConnected
          ? app.status?.discord.userName || 'IPC verified'
          : app.status?.discord.lastError || 'Waiting for Discord'}
      </div>
    </article>
    <article class="metric-card">
      <div class="metric-top">
        <span class="metric-label">Rich Presence</span>
        <span class="metric-icon"><Icon name="activity" size={13} /></span>
      </div>
      <div class="metric-value">{rpcLabel}</div>
      <div class="metric-meta">
        {app.presenceActive
          ? shortId(identity?.identityId ?? '')
          : app.status?.presence.lastError || 'No activity published'}
      </div>
    </article>
    <article class="metric-card">
      <div class="metric-top">
        <span class="metric-label">Medal</span>
        <span class="metric-icon"><Icon name="gamepad" size={13} /></span>
      </div>
      <div class="metric-value">
        {identity?.medal.running
          ? 'Running'
          : identity?.medal.installed
            ? 'Installed'
            : 'Not detected'}
      </div>
      <div class="metric-meta">
        Capture {identity?.capture.medal === 'connected' ? 'available' : 'not verified'}
      </div>
    </article>
  </div>

  <div class="dashboard-grid">
    <section class="panel">
      <header class="panel-header">
        <div class="panel-heading">
          <span class="panel-icon"><Icon name="activity" size={14} /></span>
          <div>
            <h2 class="panel-title">{t("Runtime activity")}</h2>
            <p class="panel-caption">{t("Verified state from the Rust backend")}</p>
          </div>
        </div>
        <span class="badge" class:badge-success={sessionActive}>
          <span class="dot {sessionActive ? 'dot-live' : ''}"></span>
          {sessionActive ? 'Live' : 'Idle'}
        </span>
      </header>
      <div class="panel-body">
        <div class="activity-list">
          <div class="activity-row">
            <span class="activity-marker"><Icon name="gamepad" size={13} /></span>
            <div class="activity-copy">
              <div class="activity-title">{identity?.processName ?? 'game_scarlett_master.exe'} process</div>
              <div class="activity-detail">
                {identity?.processRunning
                  ? `Detected with PID ${identity.processPid}`
                  : 'No matching process is running'}
              </div>
            </div>
            <span class="badge" class:badge-success={identity?.processRunning}>
              {identity?.processRunning ? 'Found' : 'Waiting'}
            </span>
          </div>
          <div class="activity-row">
            <span class="activity-marker"><Icon name="plug" size={13} /></span>
            <div class="activity-copy">
              <div class="activity-title">{t("Discord IPC handshake")}</div>
              <div class="activity-detail">
                {app.discordConnected
                  ? `READY received${app.status?.discord.connectedAt ? ` at ${formatClock(app.status.discord.connectedAt)}` : ''}`
                  : app.status?.discord.lastError || 'Discord is not connected'}
              </div>
            </div>
            <span class="badge" class:badge-success={app.discordConnected}>
              {app.discordConnected ? 'Verified' : 'Offline'}
            </span>
          </div>
          <div class="activity-row">
            <span class="activity-marker"><Icon name="activity" size={13} /></span>
            <div class="activity-copy">
              <div class="activity-title">{t("Game Identity session")}</div>
              <div class="activity-detail">
                {sessionActive
                  ? `${identity?.gameName} is active and presence ${app.presenceActive ? 'is published' : 'is pending'}`
                  : identity?.lastError || 'No session is currently running'}
              </div>
            </div>
            <span class="badge" class:badge-info={sessionActive}>
              {identity?.sessionState ?? 'idle'}
            </span>
          </div>
          <div class="activity-row">
            <span class="activity-marker"><Icon name="clock" size={13} /></span>
            <div class="activity-copy">
              <div class="activity-title">{t("Detection interval")}</div>
              <div class="activity-detail">
                Polling every {Math.round((app.status?.monitor.intervalMs ?? 2000) / 1000)} seconds
                {app.status?.monitor.paused ? ' · monitor paused' : ''}
              </div>
            </div>
            <span class="badge">{app.status?.monitor.intervalMs ?? 2000} ms</span>
          </div>
        </div>
      </div>
    </section>

    <section class="panel">
      <header class="panel-header">
        <div class="panel-heading">
          <span class="panel-icon"><Icon name="spark" size={14} /></span>
          <div>
            <h2 class="panel-title">{t("Quick actions")}</h2>
            <p class="panel-caption">{t("Jump to a real operation")}</p>
          </div>
        </div>
      </header>
      <div class="panel-body">
        <div class="quick-actions">
          <button type="button" class="quick-action" onclick={() => app.setSection('game-identity')}>
            <Icon name="gamepad" size={15} />
            <span class="quick-action-label">{t("Game Identity")}</span>
            <span class="quick-action-note">{t("Identity, process, Discord and capture")}</span>
          </button>
          <button type="button" class="quick-action" onclick={() => app.setSection('detection')}>
            <Icon name="scan" size={15} />
            <span class="quick-action-label">{t("Detection")}</span>
            <span class="quick-action-note">{t("Process monitor and polling interval")}</span>
          </button>
          <button type="button" class="quick-action" onclick={() => app.setSection('test-center')}>
            <Icon name="flask" size={15} />
            <span class="quick-action-label">{t("Test Center")}</span>
            <span class="quick-action-note">{t("IPC, handshake and activity probes")}</span>
          </button>
          <button type="button" class="quick-action" onclick={() => void app.openLogs()}>
            <Icon name="terminal" size={15} />
            <span class="quick-action-label">{t("Logs")}</span>
            <span class="quick-action-note">{t("Inspect backend events and errors")}</span>
          </button>
        </div>
        <div class="divider"></div>
        <div class="toggle-row">
          <div class="toggle-copy">
            <div class="toggle-title">{t("Rich Presence publishing")}</div>
            <div class="toggle-note">
              {t("Master switch for publishing any activity to Discord.")}
            </div>
          </div>
          <button
            type="button"
            class="btn btn-sm"
            disabled={app.isBusy('presence')}
            onclick={() => void app.togglePresence()}
          >
            {presenceEnabled ? 'Disable' : 'Enable'}
          </button>
        </div>
      </div>
    </section>
  </div>
</div>
