<script lang="ts">
  import { t } from '../lib/i18n.svelte';
  import Icon from '../components/Icon.svelte';
  import Toggle from '../components/Toggle.svelte';
  import { app } from '../lib/store.svelte';
  import type { AppConfig, LogLevel } from '../lib/types';

  const logLevels: LogLevel[] = ['error', 'warn', 'info', 'debug', 'trace'];
  const accentPresets = [
    { name: 'Magenta', value: '#ff4fd8' },
    { name: 'Cyan', value: '#22d3ee' },
    { name: 'Violet', value: '#a78bfa' },
    { name: 'Emerald', value: '#34d399' },
    { name: 'Amber', value: '#fbbf24' },
    { name: 'Rose', value: '#fb7185' },
    { name: 'Blue', value: '#60a5fa' },
    { name: 'Orange', value: '#fb923c' },
  ];
  let confirmReset = $state(false);

  async function update(patch: Partial<AppConfig>): Promise<void> {
    if (!app.config) return;
    await app.saveConfig({ ...app.config, ...patch });
  }

  async function setAccent(accent: string): Promise<void> {
    if (!app.config) return;
    await update({ appearance: { ...app.config.appearance, accent } });
  }

  async function setReducedEffects(reducedEffects: boolean): Promise<void> {
    if (!app.config) return;
    await update({ appearance: { ...app.config.appearance, reducedEffects } });
  }

  function changeAccent(event: Event): void {
    const value = (event.currentTarget as HTMLInputElement).value;
    void setAccent(value);
  }

  function changeLogLevel(event: Event): void {
    const value = (event.currentTarget as HTMLSelectElement).value as LogLevel;
    void update({ logLevel: value });
  }

  function changeLanguage(event: Event): void {
    const value = (event.currentTarget as HTMLSelectElement).value as AppConfig['language'];
    void update({ language: value });
  }

  async function reset(): Promise<void> {
    if (!confirmReset) {
      confirmReset = true;
      return;
    }
    confirmReset = false;
    await app.resetConfig();
  }
</script>

<div class="view">
  <header class="view-header">
    <div>
      <div class="eyebrow">{t("Preferences")}</div>
      <h1 class="view-title">{t("Settings")}</h1>
      <p class="view-subtitle">
        Startup, tray behavior, detection and logging. Preferences are stored locally in your
        AppData folder.
      </p>
    </div>
    <div class="header-actions">
      <button type="button" class="btn" onclick={() => void app.openConfigFolder()}>
        <Icon name="folder" size={13} /> {t("Data folder")}
      </button>
      <button type="button" class="btn" onclick={() => void app.openLogsFolder()}>
        <Icon name="terminal" size={13} /> {t("Logs folder")}
      </button>
    </div>
  </header>

  <div class="settings-grid">
    <section class="panel">
      <header class="panel-header">
        <div class="panel-heading">
          <span class="panel-icon"><Icon name="spark" size={14} /></span>
          <div>
            <h2 class="panel-title">{t("Appearance")}</h2>
            <p class="panel-caption">{t("Accent color and motion")}</p>
          </div>
        </div>
        <span class="badge badge-info">{app.config?.appearance.accent ?? '#ff4fd8'}</span>
      </header>
      <div class="panel-body">
        <div class="field">
          <span class="label">{t("Accent color")}</span>
          <div class="theme-swatches">
            {#each accentPresets as preset (preset.value)}
              <button
                type="button"
                class="theme-swatch"
                class:selected={app.config?.appearance.accent === preset.value}
                style="--swatch: {preset.value}"
                title={preset.name}
                aria-label={`Use ${preset.name} accent`}
                onclick={() => void setAccent(preset.value)}
              ></button>
            {/each}
          </div>
          <div class="theme-color-row">
            <input
              class="theme-color-input"
              type="color"
              aria-label={t("Custom accent color")}
              value={app.config?.appearance.accent ?? '#ff4fd8'}
              onchange={changeAccent}
            />
            <div>
              <div class="toggle-title">{t("Custom color")}</div>
              <div class="toggle-note">
                {t("Pick any color. It is validated as #RRGGBB and saved to AppData.")}
              </div>
            </div>
          </div>
        </div>
        <div class="select-row">
          <div class="select-row-copy">
            <div class="toggle-title">{t("Language")}</div>
            <div class="toggle-note">
              {t("Interface language. Technical log details remain in English.")}
            </div>
          </div>
          <select
            class="select"
            aria-label="Language"
            value={app.config?.language ?? 'es'}
            onchange={changeLanguage}
          >
            <option value="es">Español</option>
            <option value="en">English</option>
          </select>
        </div>
        <div class="toggle-row">
          <div class="toggle-copy">
            <div class="toggle-title">{t("Reduced effects")}</div>
            <div class="toggle-note">
              {t("Disables glow animations and transitions for a calmer interface.")}
            </div>
          </div>
          <Toggle
            checked={app.config?.appearance.reducedEffects ?? false}
            label={t("Reduced effects")}
            onchange={(checked) => void setReducedEffects(checked)}
          />
        </div>
      </div>
    </section>

    <section class="panel">
      <header class="panel-header">
        <div class="panel-heading">
          <span class="panel-icon"><Icon name="refresh" size={14} /></span>
          <div>
            <h2 class="panel-title">{t('Updates')}</h2>
            <p class="panel-caption">{t('GitHub releases')}</p>
          </div>
        </div>
        <span
          class="badge"
          class:badge-success={app.updateInfo && !app.updateInfo.updateAvailable}
          class:badge-info={app.updateInfo?.updateAvailable}
        >
          {app.updateInfo?.updateAvailable
            ? `v${app.updateInfo.latestVersion}`
            : app.updateInfo
              ? t('Up to date')
              : `v${app.appInfo?.version ?? '1.0.0'}`}
        </span>
      </header>
      <div class="panel-body">
        <div class="tech-list">
          <div class="tech-row">
            <span class="tech-key">{t('Installed version')}</span>
            <span class="tech-value">v{app.appInfo?.version ?? '1.0.0'}</span>
          </div>
          <div class="tech-row">
            <span class="tech-key">{t('Latest version')}</span>
            <span class="tech-value">{app.updateInfo ? `v${app.updateInfo.latestVersion}` : '—'}</span>
          </div>
          <div class="tech-row">
            <span class="tech-key">{t('Source')}</span>
            <span class="tech-value">github.com/waterhub-owner/abj-presence</span>
          </div>
        </div>
        {#if app.updateInfo?.notes}
          <pre class="update-notes">{app.updateInfo.notes}</pre>
        {/if}
        <div class="form-actions">
          <button
            type="button"
            class="btn"
            disabled={app.updateChecking}
            onclick={() => void app.checkUpdates()}
          >
            <Icon name="refresh" size={12} class={app.updateChecking ? 'spin' : ''} />
            {t('Check for updates')}
          </button>
          <button
            type="button"
            class="btn btn-primary"
            disabled={!app.updateInfo?.updateAvailable || !app.updateInfo?.assetName}
            onclick={() => void app.installUpdate()}
          >
            <Icon name="external" size={12} /> {t('Update now')}
          </button>
        </div>
      </div>
    </section>

    <section class="panel">
      <header class="panel-header">
        <div class="panel-heading">
          <span class="panel-icon"><Icon name="power" size={14} /></span>
          <div>
            <h2 class="panel-title">{t("Startup \u0026 tray")}</h2>
            <p class="panel-caption">{t("Windows integration")}</p>
          </div>
        </div>
      </header>
      <div class="panel-body">
        <div class="toggle-row">
          <div class="toggle-copy">
            <div class="toggle-title">{t("Start with Windows")}</div>
            <div class="toggle-note">
              Adds a reversible entry to the current user's Run key. No administrator rights
              required.
            </div>
          </div>
          <Toggle
            checked={app.autostart?.enabled ?? false}
            label={t("Start with Windows")}
            disabled={!app.autostart?.supported || app.isBusy('autostart')}
            onchange={(checked) => void app.setAutostart(checked)}
          />
        </div>

        <div class="toggle-row">
          <div class="toggle-copy">
            <div class="toggle-title">{t("Minimize to tray")}</div>
            <div class="toggle-note">
              Closing the window hides it in the notification area instead of exiting. Quit from
              the tray menu or the About section.
            </div>
          </div>
          <Toggle
            checked={app.config?.minimizeToTray ?? true}
            label={t("Minimize to tray")}
            disabled={app.isBusy('config')}
            onchange={(checked) => void update({ minimizeToTray: checked })}
          />
        </div>

        <div class="toggle-row">
          <div class="toggle-copy">
            <div class="toggle-title">{t("Launch minimized")}</div>
            <div class="toggle-note">
              Start ABJ directly in the notification area, useful together with Windows
              autostart.
            </div>
          </div>
          <Toggle
            checked={app.config?.launchMinimized ?? false}
            label={t("Launch minimized")}
            disabled={app.isBusy('config')}
            onchange={(checked) => void update({ launchMinimized: checked })}
          />
        </div>

        <div class="toggle-row">
          <div class="toggle-copy">
            <div class="toggle-title">{t("Start detection automatically")}</div>
            <div class="toggle-note">
              Begin monitoring the configured process when ABJ starts. You can also pause it from the
              Detection section.
            </div>
          </div>
          <Toggle
            checked={app.config?.detection.autoDetection ?? true}
            label={t("Start detection automatically")}
            disabled={app.isBusy('detection')}
            onchange={(checked) => void app.setAutoDetection(checked)}
          />
        </div>
      </div>
    </section>

    <section class="panel">
      <header class="panel-header">
        <div class="panel-heading">
          <span class="panel-icon"><Icon name="terminal" size={14} /></span>
          <div>
            <h2 class="panel-title">{t("Logging")}</h2>
            <p class="panel-caption">{t("Local diagnostics")}</p>
          </div>
        </div>
      </header>
      <div class="panel-body">
        <div class="select-row">
          <div class="select-row-copy">
            <div class="toggle-title">{t("Log level")}</div>
            <div class="toggle-note">{t("Controls the verbosity written to the log files.")}</div>
          </div>
          <select class="select" aria-label={t("Log level")} value={app.config?.logLevel ?? 'info'} onchange={changeLogLevel}>
            {#each logLevels as level (level)}
              <option value={level}>{level.toUpperCase()}</option>
            {/each}
          </select>
        </div>

        <div class="select-row">
          <div class="select-row-copy">
            <div class="toggle-title">{t("Log files")}</div>
            <div class="toggle-note">
              Daily logs with timestamp, level, component and message. Kept locally under
              AppData.
            </div>
          </div>
          <button type="button" class="btn btn-sm" onclick={() => void app.openLogs()}>
            <Icon name="terminal" size={11} /> {t("Open")}
          </button>
        </div>

        <div class="select-row">
          <div class="select-row-copy">
            <div class="toggle-title">{t("Configuration file")}</div>
            <div class="toggle-note mono" style="max-width:280px;overflow-wrap:anywhere;">
              {app.appInfo?.dataDir ?? 'AppData'} / config.json
            </div>
          </div>
          <button type="button" class="btn btn-sm" onclick={() => void app.openConfigFolder()}>
            <Icon name="folder" size={11} /> {t("Open")}
          </button>
        </div>
      </div>
    </section>

    <section class="panel danger-zone">
      <header class="panel-header">
        <div class="panel-heading">
          <span class="panel-icon" style="color:#ff9bad;background:rgba(251,113,133,.08);border-color:rgba(251,113,133,.15);">
            <Icon name="alert" size={14} />
          </span>
          <div>
            <h2 class="panel-title">{t("Reset")}</h2>
            <p class="panel-caption">{t("Restore defaults")}</p>
          </div>
        </div>
      </header>
      <div class="panel-body">
        <div class="danger-row">
          <div>
            <div class="danger-title">{t("Reset all configuration")}</div>
            <div class="danger-note">
              Clears the Application ID, activity texts, art keys, detection interval and
              preferences. Logs are not deleted.
            </div>
          </div>
          {#if confirmReset}
            <div style="display:flex;gap:6px;">
              <button type="button" class="btn btn-sm" onclick={() => (confirmReset = false)}>
                {t("Cancel")}
              </button>
              <button
                type="button"
                class="btn btn-sm btn-danger"
                disabled={app.isBusy('reset')}
                onclick={() => void reset()}
              >
                {t("Confirm reset")}
              </button>
            </div>
          {:else}
            <button
              type="button"
              class="btn btn-sm btn-danger"
              disabled={app.isBusy('reset')}
              onclick={() => void reset()}
            >
              <Icon name="refresh" size={11} /> {t("Reset")}
            </button>
          {/if}
        </div>

        <div class="danger-row">
          <div>
            <div class="danger-title">{t("Quit ABJ")}</div>
            <div class="danger-note">
              Clears the published presence, closes the Discord IPC connection and stops the
              process monitor.
            </div>
          </div>
          <button type="button" class="btn btn-sm btn-danger" onclick={() => void app.quit()}>
            <Icon name="power" size={11} /> {t("Quit")}
          </button>
        </div>
      </div>
    </section>

    <section class="panel">
      <header class="panel-header">
        <div class="panel-heading">
          <span class="panel-icon"><Icon name="info" size={14} /></span>
          <div>
            <h2 class="panel-title">{t("Current configuration")}</h2>
            <p class="panel-caption">{t("Read-only summary")}</p>
          </div>
        </div>
      </header>
      <div class="panel-body">
        <div class="tech-list">
          <div class="tech-row">
            <span class="tech-key">Application ID</span>
            <span class="tech-value">{app.config?.gameIdentity.discord.applicationId || 'not configured'}</span>
          </div>
          <div class="tech-row">
            <span class="tech-key">{t("Detection interval")}</span>
            <span class="tech-value">{app.config?.detection.intervalMs ?? 2000} ms</span>
          </div>
          <div class="tech-row">
            <span class="tech-key">{t("Presence")}</span>
            <span class="tech-value">{app.config?.presenceEnabled ? 'enabled' : 'disabled'}</span>
          </div>
          <div class="tech-row">
            <span class="tech-key">{t("Autostart entry")}</span>
            <span class="tech-value">{app.autostart?.enabled ? 'present' : 'absent'}</span>
          </div>
          <div class="tech-row">
            <span class="tech-key">{t("Log level")}</span>
            <span class="tech-value">{app.config?.logLevel ?? 'info'}</span>
          </div>
        </div>
      </div>
    </section>
  </div>
</div>
