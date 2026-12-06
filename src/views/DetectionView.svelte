<script lang="ts">
  import { t } from '../lib/i18n.svelte';
  import Icon from '../components/Icon.svelte';
  import Toggle from '../components/Toggle.svelte';
  import { app } from '../lib/store.svelte';
  import { formatClock, formatDateTime, relativeTime } from '../lib/format';

  let intervalDraft = $state(2000);

  $effect(() => {
    const config = app.config;
    if (config) intervalDraft = config.detection.intervalMs;
  });

  const autoDetection = $derived(app.config?.detection.autoDetection ?? true);
  const process = $derived(app.status?.process);
  const monitor = $derived(app.status?.monitor);
  const identity = $derived(app.status?.identity);
  const processName = $derived(identity?.processName ?? 'game_scarlett_master.exe');

  async function commitInterval(): Promise<void> {
    await app.setDetectionInterval(intervalDraft);
  }
</script>

<div class="view">
  <header class="view-header">
    <div>
      <div class="eyebrow">{t("Process intelligence")}</div>
      <h1 class="view-title">{t("Detection")}</h1>
      <p class="view-subtitle">
        ABJ monitors exactly one executable, {processName}. Other processes are ignored and
        the game is never modified or injected.
      </p>
    </div>
    <div class="header-actions">
      <button type="button" class="btn" onclick={() => void app.openLogs()}>
        <Icon name="terminal" size={13} /> {t("Session logs")}
      </button>
    </div>
  </header>

  <section class="panel" style="margin-bottom:13px;">
    <div class="panel-body">
      <div class="detection-hero">
        <div class="process-glyph" class:live={process?.running}>
          <Icon name="gamepad" size={25} />
        </div>
        <div class="detection-copy">
          <div class="detection-name">
            {processName}
            <span class="badge" class:badge-success={process?.running}>
              {process?.running ? 'Running' : 'Not detected'}
            </span>
          </div>
          <div class="detection-path">{t("Process name match · case-insensitive · own PID excluded")}</div>
          <div class="detection-meta">
            <div class="detection-meta-item">
              <span class="detection-meta-label">PID</span>
              <span class="detection-meta-value">{process?.pid ?? '—'}</span>
            </div>
            <div class="detection-meta-item">
              <span class="detection-meta-label">{t("Last check")}</span>
              <span class="detection-meta-value">{relativeTime(process?.lastCheckedAt ?? null)}</span>
            </div>
            <div class="detection-meta-item">
              <span class="detection-meta-label">{t("Sessions")}</span>
              <span class="detection-meta-value">{process?.sessionCount ?? 0}</span>
            </div>
            <div class="detection-meta-item">
              <span class="detection-meta-label">{t("Monitor")}</span>
              <span class="detection-meta-value">
                {monitor?.paused ? 'PAUSED' : monitor?.running ? 'ACTIVE' : 'OFFLINE'}
              </span>
            </div>
          </div>
        </div>
      </div>

      <div class="toggle-row" style="margin-top:9px;">
        <div class="toggle-copy">
          <div class="toggle-title">{t("Automatic detection")}</div>
          <div class="toggle-note">
            Poll for {processName} and manage the identity session automatically. Disabling this
            pauses the monitor and clears any published activity.
          </div>
        </div>
        <Toggle
          checked={autoDetection}
          label={t("Automatic detection")}
          disabled={app.isBusy('detection')}
          onchange={(checked) => void app.setAutoDetection(checked)}
        />
      </div>

      <div class="interval-row">
        <div class="toggle-copy">
          <div class="toggle-title">{t("Check interval")}</div>
          <div class="toggle-note">
            How often the backend refreshes the process list. Shorter intervals react faster;
            longer intervals use fewer resources.
          </div>
        </div>
        <div class="interval-control">
          <input
            class="range"
            type="range"
            min="1000"
            max="30000"
            step="500"
            aria-label={t("Detection interval")}
            bind:value={intervalDraft}
            onchange={() => void commitInterval()}
          />
          <span class="interval-value">{intervalDraft / 1000}s</span>
        </div>
      </div>
    </div>
  </section>

  <div class="dashboard-grid">
    <section class="panel">
      <header class="panel-header">
        <div class="panel-heading">
          <span class="panel-icon"><Icon name="clock" size={14} /></span>
          <div>
            <h2 class="panel-title">{t("Session timeline")}</h2>
            <p class="panel-caption">{t("Real start and end events from the monitor")}</p>
          </div>
        </div>
        <span class="badge" class:badge-success={process?.running}>
          {process?.running ? 'Current' : 'Idle'}
        </span>
      </header>
      <div class="panel-body">
        <div class="session-timeline">
          {#if process?.running && process.sessionStartedAt}
            <div class="timeline-item">
              <span class="timeline-dot live"></span>
              <div>
                <div class="timeline-title">{identity?.gameName ?? 'Game'} session active</div>
                <div class="timeline-meta">
                  Started {formatDateTime(process.sessionStartedAt)} · PID {process.sessionPid}
                </div>
              </div>
            </div>
          {/if}
          {#if process?.sessionEndedAt}
            <div class="timeline-item">
              <span class="timeline-dot"></span>
              <div>
                <div class="timeline-title">{t("Previous session ended")}</div>
                <div class="timeline-meta">{formatDateTime(process.sessionEndedAt)}</div>
              </div>
            </div>
          {/if}
          {#if !process?.sessionStartedAt && !process?.sessionEndedAt}
            <div class="timeline-item">
              <span class="timeline-dot"></span>
              <div>
                <div class="timeline-title">{t("No sessions recorded yet")}</div>
                <div class="timeline-meta">
                  {t("Start a session from Game Identity to record the first one.")}
                </div>
              </div>
            </div>
          {/if}
        </div>
      </div>
    </section>

    <section class="panel">
      <header class="panel-header">
        <div class="panel-heading">
          <span class="panel-icon"><Icon name="shield" size={14} /></span>
          <div>
            <h2 class="panel-title">{t("Detection safety")}</h2>
            <p class="panel-caption">{t("What ABJ does and does not do")}</p>
          </div>
        </div>
      </header>
      <div class="panel-body">
        <div class="tech-list">
          <div class="tech-row">
            <span class="tech-key">{t("Target")}</span>
            <span class="tech-value">{processName} only</span>
          </div>
          <div class="tech-row">
            <span class="tech-key">{t("Access")}</span>
            <span class="tech-value">{t("Process list · read-only")}</span>
          </div>
          <div class="tech-row">
            <span class="tech-key">{t("Injection")}</span>
            <span class="tech-value">{t("Never")}</span>
          </div>
          <div class="tech-row">
            <span class="tech-key">{t("Game files")}</span>
            <span class="tech-value">{t("Never modified")}</span>
          </div>
          <div class="tech-row">
            <span class="tech-key">{t("Last process check")}</span>
            <span class="tech-value">{formatClock(process?.lastCheckedAt ?? null)}</span>
          </div>
        </div>
      </div>
    </section>
  </div>
</div>
