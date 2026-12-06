<script lang="ts">
  import { t } from '../lib/i18n.svelte';
  import { onMount } from 'svelte';
  import { api } from '../lib/api';
  import { app } from '../lib/store.svelte';
  import Icon from './Icon.svelte';
  import Logo from './Logo.svelte';

  let maximized = $state(false);

  const sectionLabels: Record<string, string> = {
    dashboard: 'Overview',
    'game-identity': 'Game Identity',
    discord: 'Discord RPC',
    detection: 'Detection',
    'test-center': 'Test Center',
    settings: 'Settings',
    about: 'About',
  };

  const sectionLabel = $derived(t(sectionLabels[app.activeSection] ?? 'Presence'));

  onMount(() => {
    api
      .windowIsMaximized()
      .then((value) => (maximized = value))
      .catch(() => {});
  });

  async function minimize(): Promise<void> {
    await api.windowMinimize().catch(() => {});
  }

  async function toggleMaximize(): Promise<void> {
    try {
      maximized = await api.windowToggleMaximize();
    } catch {
      maximized = false;
    }
  }

  async function closeWindow(): Promise<void> {
    await api.windowClose().catch(() => {});
  }
</script>

<header class="titlebar">
  <div
    class="titlebar-drag"
    data-tauri-drag-region
    role="presentation"
    ondblclick={() => void toggleMaximize()}
  >
    <Logo size={19} class="titlebar-logo" />
    <span class="titlebar-name" data-tauri-drag-region>ABJ</span>
    <span class="titlebar-context" data-tauri-drag-region>{sectionLabel}</span>
    <span class="titlebar-status">
      <span
        class="dot {app.status?.monitor.paused
          ? 'dot-warning'
          : app.status?.monitor.running
            ? 'dot-live'
            : 'dot-error'}"
      ></span>
      {app.status?.monitor.paused ? 'PAUSED' : 'MONITORING'}
    </span>
  </div>
  <div class="window-controls">
    <button type="button" class="window-btn" aria-label={t("Minimize")} onclick={() => void minimize()}>
      <Icon name="minimize" size={13} />
    </button>
    <button
      type="button"
      class="window-btn"
      aria-label={maximized ? 'Restore' : 'Maximize'}
      onclick={() => void toggleMaximize()}
    >
      <Icon name={maximized ? 'restore' : 'maximize'} size={12} />
    </button>
    <button
      type="button"
      class="window-btn close"
      aria-label={t("Close")}
      onclick={() => void closeWindow()}
    >
      <Icon name="close" size={14} />
    </button>
  </div>
</header>
