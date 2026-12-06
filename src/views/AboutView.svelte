<script lang="ts">
  import { t } from '../lib/i18n.svelte';
  import Icon from '../components/Icon.svelte';
  import Logo from '../components/Logo.svelte';
  import { app } from '../lib/store.svelte';
</script>

<div class="view">
  <header class="view-header">
    <div>
      <div class="eyebrow">{t("Product information")}</div>
      <h1 class="view-title">{t("About")}</h1>
      <p class="view-subtitle">{t("Technical details, credits and license information.")}</p>
    </div>
  </header>

  <section class="about-hero">
    <Logo size={82} class="about-logo" />
    <div class="about-copy">
      <h2 class="about-name">
        ABJ
        <span class="about-version">v{app.appInfo?.version ?? '1.0.0'}</span>
      </h2>
      <p class="about-description">
        An independent Windows companion that runs the Game Identity Engine, detects a
        configurable process and publishes a Discord Rich Presence activity over Discord's local
        IPC channel. It does not modify the game, inject code, use bots, or store Discord user
        tokens.
      </p>
      <div class="hero-badges">
        <span class="badge badge-info"><Icon name="shield" size={10} /> {t("Read-only detection")}</span>
        <span class="badge"><Icon name="discord" size={10} /> Discord IPC</span>
        <span class="badge"><Icon name="lock" size={10} /> {t("No tokens")}</span>
      </div>
    </div>
  </section>

  <div class="about-grid">
    <section class="panel">
      <header class="panel-header">
        <div class="panel-heading">
          <span class="panel-icon"><Icon name="activity" size={14} /></span>
          <div>
            <h2 class="panel-title">{t("Technical information")}</h2>
            <p class="panel-caption">{t("Build and runtime environment")}</p>
          </div>
        </div>
      </header>
      <div class="panel-body">
        <div class="tech-list">
          <div class="tech-row">
            <span class="tech-key">{t("Application")}</span>
            <span class="tech-value">{app.appInfo?.name ?? 'ABJ'} {app.appInfo?.version ?? ''}</span>
          </div>
          <div class="tech-row">
            <span class="tech-key">Tauri</span>
            <span class="tech-value">{app.appInfo?.tauriVersion ?? '2.x'}</span>
          </div>
          <div class="tech-row">
            <span class="tech-key">{t("Build profile")}</span>
            <span class="tech-value">{app.appInfo?.buildProfile ?? 'debug'}</span>
          </div>
          <div class="tech-row">
            <span class="tech-key">{t("Platform")}</span>
            <span class="tech-value">{app.appInfo?.platform ?? 'windows'} · {app.appInfo?.architecture ?? 'x86_64'}</span>
          </div>
          <div class="tech-row">
            <span class="tech-key">{t("Data directory")}</span>
            <span class="tech-value">{app.appInfo?.dataDir ?? 'AppData'}</span>
          </div>
          <div class="tech-row">
            <span class="tech-key">{t("Log directory")}</span>
            <span class="tech-value">{app.appInfo?.logDir ?? 'AppData'}</span>
          </div>
          <div class="tech-row">
            <span class="tech-key">{t("License")}</span>
            <span class="tech-value">{app.appInfo?.license ?? 'MIT'}</span>
          </div>
        </div>
        <div class="form-actions">
          <button type="button" class="btn" onclick={() => void app.openConfigFolder()}>
            <Icon name="folder" size={12} /> {t("Open data folder")}
          </button>
          <button type="button" class="btn" onclick={() => void app.openLogsFolder()}>
            <Icon name="terminal" size={12} /> {t("Open logs")}
          </button>
        </div>
      </div>
    </section>

    <section class="panel">
      <header class="panel-header">
        <div class="panel-heading">
          <span class="panel-icon"><Icon name="spark" size={14} /></span>
          <div>
            <h2 class="panel-title">{t("Credits \u0026 licenses")}</h2>
            <p class="panel-caption">{t("Open-source foundations")}</p>
          </div>
        </div>
      </header>
      <div class="panel-body">
        <div class="credit-block">
          <div class="credit-title">ABJ</div>
          <div class="credit-copy">
            {t("Designed and implemented as an independent desktop application. MIT License.")}
          </div>
        </div>
        <div class="credit-block">
          <div class="credit-title">Rust & Tauri 2</div>
          <div class="credit-copy">
            Native backend, window management, tray integration and IPC. Licensed under
            MIT/Apache-2.0.
          </div>
        </div>
        <div class="credit-block">
          <div class="credit-title">Svelte 5, TypeScript, Vite & Tailwind CSS</div>
          <div class="credit-copy">
            Reactive interface and build tooling. Svelte and Vite are MIT licensed; Tailwind CSS
            is MIT licensed.
          </div>
        </div>
        <div class="credit-block">
          <div class="credit-title">Discord Rich Presence</div>
          <div class="credit-copy">
            Local IPC protocol implemented directly against Discord's named pipes. Discord is a
            trademark of Discord Inc. This project is not affiliated with Discord.
          </div>
        </div>
        <div class="credit-block">
          <div class="credit-title">Third-party names</div>
          <div class="credit-copy">
            Game names, logos and trademarks belong to their respective owners. ABJ only uses
            the identity labels and executable names configured by the user; no game files are
            accessed or modified.
          </div>
        </div>
      </div>
    </section>
  </div>
</div>
