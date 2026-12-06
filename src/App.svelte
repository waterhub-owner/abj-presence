<script lang="ts">
  import { t } from './lib/i18n.svelte';
  import { onMount } from 'svelte';
  import Icon from './components/Icon.svelte';
  import LogsDrawer from './components/LogsDrawer.svelte';
  import Logo from './components/Logo.svelte';
  import Sidebar from './components/Sidebar.svelte';
  import TitleBar from './components/TitleBar.svelte';
  import ToastHost from './components/ToastHost.svelte';
  import { app } from './lib/store.svelte';
  import { hexToRgb } from './lib/format';
  import AboutView from './views/AboutView.svelte';
  import Dashboard from './views/Dashboard.svelte';
  import DetectionView from './views/DetectionView.svelte';
  import DiscordView from './views/DiscordView.svelte';
  import GameIdentity from './views/GameIdentity.svelte';
  import SettingsView from './views/SettingsView.svelte';
  import TestCenter from './views/TestCenter.svelte';

  onMount(() => {
    void app.init();
    return () => {
      void app.dispose();
    };
  });

  $effect(() => {
    const appearance = app.config?.appearance;
    if (!appearance) return;
    const root = document.documentElement;
    const rgb = hexToRgb(appearance.accent);
    if (rgb) root.style.setProperty('--accent-rgb', `${rgb.r} ${rgb.g} ${rgb.b}`);
    root.classList.toggle('reduced-effects', appearance.reducedEffects);
  });
</script>

<div class="app-shell">
  <TitleBar />

  <div class="app-body">
    <Sidebar />

    <main class="main-area">
      {#if app.startupError}
        <div class="content-scroll">
          <div class="error-panel">
            <Logo size={46} />
            <h2>{t("ABJ could not start")}</h2>
            <p>{app.startupError}</p>
          </div>
        </div>
      {:else if !app.ready}
        <div class="loading-screen">
          <div class="loading-ring"></div>
          <span>Starting the presence engine…</span>
        </div>
      {:else}
        <div class="content-scroll">
          {#if app.activeSection === 'dashboard'}
            <Dashboard />
          {:else if app.activeSection === 'game-identity'}
            <GameIdentity />
          {:else if app.activeSection === 'discord'}
            <DiscordView />
          {:else if app.activeSection === 'detection'}
            <DetectionView />
          {:else if app.activeSection === 'test-center'}
            <TestCenter />
          {:else if app.activeSection === 'settings'}
            <SettingsView />
          {:else if app.activeSection === 'about'}
            <AboutView />
          {/if}
        </div>
      {/if}

      <footer class="status-rail">
        <div class="status-rail-group">
          <span class="status-rail-item">
            <span class="dot {app.status?.monitor.paused ? 'dot-warning' : app.ready ? 'dot-live' : 'dot-error'}"></span>
            <strong>
              {app.status?.monitor.paused
                ? 'Monitor paused'
                : app.ready
                  ? 'Engine ready'
                  : 'Starting'}
            </strong>
          </span>
          <span class="status-rail-item optional">
            <Icon name="gamepad" size={10} />
            {app.status?.identity?.processName ?? 'game_scarlett_master.exe'} {app.processOnline ? 'running' : 'idle'}
          </span>
          <span class="status-rail-item optional">
            <Icon name="discord" size={10} />
            Discord {app.discordConnected ? 'verified' : 'offline'}
          </span>
        </div>
        <div class="status-rail-group">
          <span class="status-rail-item optional">
            <Icon name="shield" size={10} /> Only {app.status?.identity?.processName ?? 'the configured process'} is monitored
          </span>
          <span class="status-rail-version">ABJ v{app.appInfo?.version ?? '1.0.0'}</span>
        </div>
      </footer>
    </main>
  </div>

  <LogsDrawer />
  <ToastHost />
</div>
