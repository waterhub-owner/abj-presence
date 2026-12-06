<script lang="ts">
  import { t } from '../lib/i18n.svelte';
  import type { IconName } from '../lib/icon-types';
  import { app } from '../lib/store.svelte';
  import type { SectionId } from '../lib/types';
  import Icon from './Icon.svelte';
  import Logo from './Logo.svelte';

  interface NavItem {
    id: SectionId;
    label: string;
    icon: IconName;
  }

  const navItems: NavItem[] = [
    { id: 'dashboard', label: 'Dashboard', icon: 'dashboard' },
    { id: 'game-identity', label: 'Game Identity', icon: 'gamepad' },
    { id: 'discord', label: 'Discord', icon: 'discord' },
    { id: 'detection', label: 'Detection', icon: 'scan' },
    { id: 'test-center', label: 'Test Center', icon: 'flask' },
    { id: 'settings', label: 'Settings', icon: 'settings' },
    { id: 'about', label: 'About', icon: 'info' },
  ];

  const monitorLabel = $derived(
    t(
      app.status?.monitor.paused
        ? 'Monitor paused'
        : app.status?.monitor.running
          ? 'Monitor active'
          : 'Monitor offline',
    ),
  );

  const discordLabel = $derived(t(app.discordConnected ? 'Discord ready' : 'Discord offline'));
</script>

<aside class="sidebar">
  <div class="brand">
    <Logo size={31} class="brand-logo" />
    <div class="brand-copy">
      <span class="brand-name">ABJ</span>
      <span class="brand-tag">{t("Presence")}</span>
    </div>
  </div>

  <div class="nav-label">{t("Workspace")}</div>
  <nav aria-label={t("Main navigation")}>
    <ul class="nav-list">
      {#each navItems as item (item.id)}
        <li>
          <button
            type="button"
            class="nav-item"
            class:active={app.activeSection === item.id}
            aria-current={app.activeSection === item.id ? 'page' : undefined}
            onclick={() => app.setSection(item.id)}
          >
            <Icon name={item.icon} size={15} />
            <span>{t(item.label)}</span>
          </button>
        </li>
      {/each}
    </ul>
  </nav>

  <div class="sidebar-spacer"></div>

  <div class="sidebar-card">
    <div class="sidebar-card-top">
      <span class="sidebar-card-label">{t("Runtime")}</span>
      <span
        class="dot {app.status?.monitor.paused
          ? 'dot-warning'
          : app.status?.monitor.running
            ? 'dot-live'
            : 'dot-error'}"
      ></span>
    </div>
    <div class="sidebar-card-value">
      <Icon name="activity" size={12} />
      {monitorLabel}
    </div>
    <div class="sidebar-card-value" style="margin-top: 7px;">
      <Icon name="discord" size={12} />
      {discordLabel}
    </div>
    <div class="sidebar-card-value" style="margin-top: 7px;">
      <Icon name="gamepad" size={12} />
      {t(
        app.status?.identity?.state === 'sessionActive'
          ? 'Identity session live'
          : app.status?.identity?.enabled
            ? 'Identity armed'
            : 'Identity disabled',
      )}
    </div>
  </div>

  <div class="sidebar-footer">
    <span>ABJ</span>
    <span class="mono">v{app.appInfo?.version ?? '1.0.0'}</span>
  </div>
</aside>
