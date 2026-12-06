<script lang="ts">
  import { t } from '../lib/i18n.svelte';
  import Icon from '../components/Icon.svelte';
  import Logo from '../components/Logo.svelte';
  import Toggle from '../components/Toggle.svelte';
  import { app } from '../lib/store.svelte';
  import { formatClock, formatDuration } from '../lib/format';
  import type { GameIdentityConfig, IntegrationState } from '../lib/types';

  let now = $state(Date.now());
  let draft = $state<GameIdentityConfig | null>(null);
  let draftInitialized = $state(false);

  $effect(() => {
    const timer = window.setInterval(() => (now = Date.now()), 1_000);
    return () => window.clearInterval(timer);
  });

  function copyIdentity(identity: GameIdentityConfig): GameIdentityConfig {
    return {
      ...identity,
      discord: { ...identity.discord },
      capture: { ...identity.capture },
    };
  }

  $effect(() => {
    const config = app.config;
    if (config && !draftInitialized) {
      draft = copyIdentity(config.gameIdentity);
      draftInitialized = true;
    }
  });

  const identity = $derived(app.status?.identity);
  const sessionActive = $derived(identity?.state === 'sessionActive');
  const elapsed = $derived(
    identity?.sessionStartedAt
      ? Math.max(0, Math.floor((now - identity.sessionStartedAt) / 1_000))
      : 0,
  );

  function integrationLabel(state: IntegrationState | undefined): string {
    switch (state) {
      case 'connected':
        return 'Connected';
      case 'unavailable':
        return 'Unavailable';
      case 'unsupported':
        return 'Unsupported';
      default:
        return 'Unknown';
    }
  }

  const identityStateLabel = $derived(
    identity?.state === 'sessionActive'
      ? 'Session active'
      : identity?.state === 'processRunning'
        ? 'Process running'
        : identity?.state === 'armed'
          ? 'Armed'
          : 'Disabled',
  );

  async function saveDraft(): Promise<void> {
    if (!draft) return;
    const saved = await app.saveIdentityConfig(draft);
    if (saved && app.config) draft = copyIdentity(app.config.gameIdentity);
  }
</script>

<div class="view">
  <header class="view-header">
    <div>
      <div class="eyebrow">{t("Game Identity Engine")}</div>
      <h1 class="view-title">{t("Game Identity")}</h1>
      <p class="view-subtitle">
        One identity, one process, one real session. ABJ tracks the configured executable and
        publishes the identity to Discord only while the session is active.
      </p>
    </div>
    <div class="header-actions">
      <button
        type="button"
        class="btn"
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
      <button
        type="button"
        class="btn"
        disabled={app.isBusy('medal')}
        onclick={() => void app.checkMedal()}
      >
        {#if app.isBusy('medal')}
          <Icon name="refresh" size={13} class="spin" />
        {:else}
          <Icon name="gamepad" size={13} />
        {/if}
        Check Medal
      </button>
      <button
        type="button"
        class="btn"
        class:btn-primary={!identity?.enabled}
        class:btn-danger={identity?.enabled}
        disabled={app.isBusy('identity')}
        onclick={() => void app.setIdentityEnabled(!identity?.enabled)}
      >
        <Icon name={identity?.enabled ? 'pause' : 'play'} size={12} />
        {identity?.enabled ? 'Deactivate identity' : 'Activate identity'}
      </button>
    </div>
  </header>

  <section class="hero-card" aria-label={t("Game identity status")}>
    <div class="hero-main">
      <div class="status-orb" class:live={sessionActive}>
        <Logo size={30} />
      </div>
      <div class="hero-copy">
        <div class="hero-kicker">
          <span class="dot {sessionActive ? 'dot-live' : identity?.enabled ? 'dot-accent' : ''}"></span>
          {identity?.identityId ?? 'abj.example'}
        </div>
        <h2 class="hero-title">{identity?.gameName ?? 'Example Game'}</h2>
        <p class="hero-description">
          {#if sessionActive}
            Session running for {identity?.processName}. Discord presence is managed by the engine
            and will be cleared when the session ends.
          {:else if identity?.enabled}
            Identity armed. The engine starts a session automatically when the configured process
            is running, or you can start one manually.
          {:else}
            Identity disabled. No session will start and no presence will be published.
          {/if}
        </p>
        <div class="hero-badges">
          <span class="badge" class:badge-success={identity?.enabled}>
            <Icon name="spark" size={10} /> Identity {identity?.enabled ? 'enabled' : 'disabled'}
          </span>
          <span class="badge" class:badge-info={sessionActive}>
            <Icon name="clock" size={10} /> Session {identity?.sessionState ?? 'idle'}
          </span>
          <span class="badge" class:badge-success={identity?.discordConnected}>
            <Icon name="discord" size={10} /> Discord
            {identity?.discordConnected ? 'connected' : 'offline'}
          </span>
          <span class="badge">
            <Icon name="gamepad" size={10} /> {identity?.processName ?? 'game.exe'}
            {identity?.processRunning ? `· PID ${identity.processPid}` : '· not running'}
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
            class="btn btn-danger"
            disabled={!sessionActive || app.isBusy('session-stop')}
            onclick={() => void app.stopIdentitySession()}
          >
            <Icon name="pause" size={12} /> {t("End session")}
          </button>
          <button
            type="button"
            class="btn"
            onclick={() => void app.openMedalCapture()}
          >
            <Icon name="external" size={12} /> {t("Open Medal capture")}
          </button>
        </div>
      </div>
    </div>
    <div class="hero-timer-block">
      <div class="timer-label">{t("Session timer")}</div>
      <div class="timer">{formatDuration(elapsed)}</div>
      <div class="timer-caption">
        {identity?.sessionStartedAt
          ? `Started at ${formatClock(identity.sessionStartedAt)}`
          : 'No active session'}
      </div>
      <div class="timer-caption" style="margin-top:3px">
        {identity?.sessionCount ?? 0} sessions this run
      </div>
    </div>
  </section>

  <div class="metric-grid" style="margin-bottom:13px;">
    <article class="metric-card">
      <div class="metric-top">
        <span class="metric-label">{t("Identity state")}</span>
        <span class="metric-icon"><Icon name="spark" size={13} /></span>
      </div>
      <div class="metric-value">{identityStateLabel}</div>
      <div class="metric-meta">{identity?.enabled ? 'Configurable from this view' : 'Inactive'}</div>
    </article>
    <article class="metric-card">
      <div class="metric-top">
        <span class="metric-label">Discord</span>
        <span class="metric-icon"><Icon name="discord" size={13} /></span>
      </div>
      <div class="metric-value">
        {identity?.discordConnected ? 'Handshake OK' : identity?.discordConfigured ? 'Configured' : 'Not configured'}
      </div>
      <div class="metric-meta">{app.status?.discord.lastError || 'Local IPC only'}</div>
    </article>
    <article class="metric-card">
      <div class="metric-top">
        <span class="metric-label">Medal</span>
        <span class="metric-icon"><Icon name="gamepad" size={13} /></span>
      </div>
      <div class="metric-value">{integrationLabel(identity?.medal.state)}</div>
      <div class="metric-meta">
        {identity?.medal.running
          ? `Running · PID ${identity.medal.pid}`
          : identity?.medal.installed
            ? 'Installed · not running'
            : 'Not detected'}
      </div>
    </article>
    <article class="metric-card">
      <div class="metric-top">
        <span class="metric-label">{t("Capture")}</span>
        <span class="metric-icon"><Icon name="activity" size={13} /></span>
      </div>
      <div class="metric-value">
        {identity?.capture.medal === 'connected'
          ? 'Medal capture available'
          : identity?.capture.desktop === 'connected'
            ? 'Desktop capture available'
            : 'Unavailable'}
      </div>
      <div class="metric-meta">{t("ABJ cannot start or verify Medal recording")}</div>
    </article>
  </div>

  <div class="dashboard-grid">
    <section class="panel">
      <header class="panel-header">
        <div class="panel-heading">
          <span class="panel-icon"><Icon name="gamepad" size={14} /></span>
          <div>
            <h2 class="panel-title">{t("Integrations")}</h2>
            <p class="panel-caption">{t("Real state reported by the backend")}</p>
          </div>
        </div>
        <span class="badge">
          <span class="dot {sessionActive ? 'dot-live' : ''}"></span>
          {sessionActive ? 'Session live' : 'Idle'}
        </span>
      </header>
      <div class="panel-body">
        <div class="activity-list">
          <div class="activity-row">
            <span class="activity-marker"><Icon name="discord" size={13} /></span>
            <div class="activity-copy">
              <div class="activity-title">Discord Rich Presence</div>
              <div class="activity-detail">
                {identity?.discordConnected
                  ? 'IPC handshake verified. Activity is managed while the session runs.'
                  : identity?.discordConfigured
                    ? app.status?.discord.lastError || 'Waiting for Discord IPC'
                    : 'Set an Application ID in the identity configuration'}
              </div>
            </div>
            <span class="badge" class:badge-success={identity?.discordConnected}>
              {identity?.discordConnected ? 'Connected' : 'Offline'}
            </span>
          </div>
          <div class="activity-row">
            <span class="activity-marker"><Icon name="gamepad" size={13} /></span>
            <div class="activity-copy">
              <div class="activity-title">Medal</div>
              <div class="activity-detail">{identity?.medal.detail ?? 'Not checked'}</div>
            </div>
            <span class="badge" class:badge-success={identity?.medal.running} class:badge-warning={identity?.medal.installed && !identity?.medal.running}>
              {integrationLabel(identity?.medal.state)}
            </span>
          </div>
          <div class="activity-row">
            <span class="activity-marker"><Icon name="activity" size={13} /></span>
            <div class="activity-copy">
              <div class="activity-title">{t("Capture sources")}</div>
              <div class="activity-detail">{identity?.capture.note ?? 'Capture has not been checked'}</div>
            </div>
            <span class="badge" class:badge-success={identity?.capture.desktop === 'connected'}>
              {integrationLabel(identity?.capture.desktop)}
            </span>
          </div>
          <div class="activity-row">
            <span class="activity-marker"><Icon name="scan" size={13} /></span>
            <div class="activity-copy">
              <div class="activity-title">{t("Process monitor")}</div>
              <div class="activity-detail">
                {identity?.processName} · {identity?.processRunning ? `running with PID ${identity.processPid}` : 'not running'}
              </div>
            </div>
            <span class="badge" class:badge-success={identity?.processRunning}>
              {identity?.processRunning ? 'Found' : 'Waiting'}
            </span>
          </div>
        </div>
        <div class="divider"></div>
        <div class="tech-list">
          <div class="tech-row">
            <span class="tech-key">{t("Medal custom game API")}</span>
            <span class="tech-value">{t("Not exposed by Medal · manual detection only")}</span>
          </div>
          <div class="tech-row">
            <span class="tech-key">{t("Medal running")}</span>
            <span class="tech-value">{identity?.medal.running ? 'yes' : 'no'}</span>
          </div>
          <div class="tech-row">
            <span class="tech-key">{t("Medal installed")}</span>
            <span class="tech-value">{identity?.medal.installed ? 'yes' : 'no'}</span>
          </div>
          <div class="tech-row">
            <span class="tech-key">{t("Desktop capture")}</span>
            <span class="tech-value">{integrationLabel(identity?.capture.desktop)}</span>
          </div>
          <div class="tech-row">
            <span class="tech-key">{t("Window capture")}</span>
            <span class="tech-value">{integrationLabel(identity?.capture.window)}</span>
          </div>
        </div>
      </div>
    </section>

    <section class="panel">
      <header class="panel-header">
        <div class="panel-heading">
          <span class="panel-icon"><Icon name="settings" size={14} /></span>
          <div>
            <h2 class="panel-title">{t("Identity configuration")}</h2>
            <p class="panel-caption">{t("Persisted in AppData")}</p>
          </div>
        </div>
      </header>
      <div class="panel-body">
        {#if draft}
          <div class="form-grid">
            <div class="field span-2">
              <label class="label" for="identity-name">{t("Game name")}</label>
              <input id="identity-name" class="input" bind:value={draft.gameName} maxlength="128" />
            </div>
            <div class="field">
              <label class="label" for="identity-process">{t("Associated process")}</label>
              <input
                id="identity-process"
                class="input mono"
                bind:value={draft.processName}
                spellcheck="false"
                placeholder="game.exe"
              />
            </div>
            <div class="field">
              <label class="label" for="identity-app-id">{t("Discord Application ID")}</label>
              <input
                id="identity-app-id"
                class="input mono"
                bind:value={draft.discord.applicationId}
                spellcheck="false"
                placeholder="123456789012345678"
              />
            </div>
            <div class="field">
              <label class="label" for="identity-details">{t("Discord details")}</label>
              <input id="identity-details" class="input" bind:value={draft.discord.details} maxlength="128" />
            </div>
            <div class="field">
              <label class="label" for="identity-state">{t("Discord state")}</label>
              <input id="identity-state" class="input" bind:value={draft.discord.state} maxlength="128" />
            </div>
            <div class="field">
              <label class="label" for="identity-large">{t("Large image key")}</label>
              <input id="identity-large" class="input mono" bind:value={draft.discord.largeImage} spellcheck="false" />
            </div>
            <div class="field">
              <label class="label" for="identity-small">{t("Small image key")}</label>
              <input id="identity-small" class="input mono" bind:value={draft.discord.smallImage} spellcheck="false" />
            </div>
            <div class="field">
              <label class="label" for="identity-capture-mode">{t("Capture preference")}</label>
              <select id="identity-capture-mode" class="select" bind:value={draft.capture.captureMode}>
                <option value="auto">{t("Auto")}</option>
                <option value="medal">{t("Prefer Medal")}</option>
                <option value="desktop">{t("Desktop / window")}</option>
              </select>
            </div>
            <div class="field">
              <label class="label" for="identity-large-text">{t("Large image tooltip")}</label>
              <input id="identity-large-text" class="input" bind:value={draft.discord.largeText} maxlength="128" />
            </div>
            <div class="field">
              <label class="label" for="identity-small-text">{t("Small image tooltip")}</label>
              <input id="identity-small-text" class="input" bind:value={draft.discord.smallText} maxlength="128" />
            </div>
            <div class="field span-2">
              <div class="toggle-row">
                <div class="toggle-copy">
                  <div class="toggle-title">{t("Start session automatically")}</div>
                  <div class="toggle-note">
                    {t("Starts the identity session as soon as the associated process is detected.")}
                  </div>
                </div>
                <Toggle
                  checked={draft.capture.autoStartSession}
                  label={t("Start session automatically")}
                  onchange={(checked) => {
                    if (draft) draft.capture.autoStartSession = checked;
                  }}
                />
              </div>
              <div class="toggle-row">
                <div class="toggle-copy">
                  <div class="toggle-title">{t("Show elapsed timestamp in Discord")}</div>
                  <div class="toggle-note">{t("Uses the real session start time.")}</div>
                </div>
                <Toggle
                  checked={draft.discord.showTimestamp}
                  label={t("Show elapsed timestamp")}
                  onchange={(checked) => {
                    if (draft) draft.discord.showTimestamp = checked;
                  }}
                />
              </div>
            </div>
          </div>
          <div class="form-actions">
            <span class="form-actions-note">{t("Identity changes are applied immediately.")}</span>
            <button
              type="button"
              class="btn btn-primary"
              disabled={app.isBusy('identity-config')}
              onclick={() => void saveDraft()}
            >
              <Icon name="save" size={12} /> {t("Save identity")}
            </button>
          </div>
        {:else}
          <div class="empty-state">
            <Icon name="refresh" size={18} />
            <span class="empty-state-title">{t('Loading identity configuration…')}</span>
          </div>
        {/if}
      </div>
    </section>
  </div>
</div>
