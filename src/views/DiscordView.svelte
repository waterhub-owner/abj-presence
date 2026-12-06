<script lang="ts">
  import { t } from '../lib/i18n.svelte';
  import Icon from '../components/Icon.svelte';
  import Toggle from '../components/Toggle.svelte';
  import { app } from '../lib/store.svelte';
  import type { DiscordConfig } from '../lib/types';

  const emptyDraft: DiscordConfig = {
    applicationId: '',
    activityName: 'Grand Theft Auto VI',
    details: 'Playing Grand Theft Auto VI',
    state: 'Vice City, Leonida',
    largeImage: '',
    largeText: '',
    smallImage: '',
    smallText: '',
    showTimestamp: true,
    serverUrl: '',
    serverLabel: 'Join server',
  };

  let draft = $state<DiscordConfig>({ ...emptyDraft });
  let initialized = $state(false);
  let validationError = $state<string | null>(null);

  $effect(() => {
    const config = app.config;
    if (config && !initialized) {
      draft = { ...config.gameIdentity.discord };
      initialized = true;
    }
  });

  const savedApplicationId = $derived(app.config?.gameIdentity.discord.applicationId ?? '');

  const previewName = $derived(draft.activityName.trim() || 'Grand Theft Auto VI');
  const previewDetails = $derived(draft.details.trim() || 'Playing Grand Theft Auto VI');
  const previewState = $derived(draft.state.trim() || 'Vice City, Leonida');

  function validate(requireId: boolean): boolean {
    validationError = null;
    const id = draft.applicationId.trim();
    if (requireId && !id) {
      validationError = 'Application ID is required to test the Discord connection.';
      return false;
    }
    if (id && (!/^\d+$/.test(id) || id.length < 17 || id.length > 20)) {
      validationError = 'Application ID must contain 17–20 digits.';
      return false;
    }
    if (draft.details.length > 128 || draft.state.length > 128) {
      validationError = 'Details and state are limited to 128 characters.';
      return false;
    }
    if (draft.largeText.length > 128 || draft.smallText.length > 128) {
      validationError = 'Image tooltip texts are limited to 128 characters.';
      return false;
    }
    if (draft.activityName.length > 128) {
      validationError = 'Activity name is limited to 128 characters.';
      return false;
    }
    if (draft.serverUrl.trim() && !draft.serverUrl.trim().startsWith('https://')) {
      validationError = 'The server link must start with https://.';
      return false;
    }
    if (draft.serverLabel.length > 64) {
      validationError = 'The button label is limited to 64 characters.';
      return false;
    }
    return true;
  }

  async function save(): Promise<void> {
    if (!app.config || !validate(false)) return;
    const saved = await app.saveIdentityConfig({
      ...app.config.gameIdentity,
      discord: { ...draft, applicationId: draft.applicationId.trim() },
    });
    if (saved) validationError = null;
  }

  async function saveAndTest(): Promise<void> {
    if (!app.config || !validate(true)) return;
    const saved = await app.saveIdentityConfig({
      ...app.config.gameIdentity,
      discord: { ...draft, applicationId: draft.applicationId.trim() },
    });
    if (saved) await app.testDiscord();
  }

  async function saveAndPreview(): Promise<void> {
    if (!app.config || !validate(true)) return;
    const saved = await app.saveIdentityConfig({
      ...app.config.gameIdentity,
      discord: { ...draft, applicationId: draft.applicationId.trim() },
    });
    if (saved) await app.previewActivity();
  }
</script>

<div class="view">
  <header class="view-header">
    <div>
      <div class="eyebrow">Rich Presence</div>
      <h1 class="view-title">Discord</h1>
      <p class="view-subtitle">
        Configure the activity ABJ publishes over Discord's local IPC for the active game
        identity. Art asset keys must match the assets uploaded to your Discord application.
      </p>
    </div>
    <div class="header-actions">
      <button
        type="button"
        class="btn"
        disabled={app.isBusy('preview') || app.isBusy('discord-test')}
        title={t("Shows the activity in Discord for 15 seconds, then clears it")}
        onclick={() => void saveAndPreview()}
      >
        {#if app.isBusy('preview')}
          <Icon name="refresh" size={13} class="spin" />
        {:else}
          <Icon name="spark" size={13} />
        {/if}
        {t("Preview 15s")}
      </button>
      <button
        type="button"
        class="btn"
        disabled={app.isBusy('config') || app.isBusy('discord-test')}
        onclick={() => void saveAndTest()}
      >
        {#if app.isBusy('discord-test')}
          <Icon name="refresh" size={13} class="spin" />
        {:else}
          <Icon name="plug" size={13} />
        {/if}
        Test connection
      </button>
      <button
        type="button"
        class="btn btn-primary"
        disabled={app.isBusy('config')}
        onclick={() => void save()}
      >
        <Icon name="save" size={13} /> {t("Save configuration")}
      </button>
    </div>
  </header>

  <div class="discord-layout">
    <section class="panel">
      <header class="panel-header">
        <div class="panel-heading">
          <span class="panel-icon"><Icon name="discord" size={14} /></span>
          <div>
            <h2 class="panel-title">{t("Activity configuration")}</h2>
            <p class="panel-caption">{t("Saved to your local ABJ data folder")}</p>
          </div>
        </div>
        <span class="badge" class:badge-success={Boolean(savedApplicationId)}>
          {savedApplicationId ? 'Configured' : 'Not configured'}
        </span>
      </header>
      <div class="panel-body">
        <div class="form-grid">
          <div class="field span-2">
            <label class="label" for="application-id">
              Application ID
              <span class="label-optional">Discord Developer Portal</span>
            </label>
            <input
              id="application-id"
              class="input mono"
              bind:value={draft.applicationId}
              placeholder="123456789012345678"
              autocomplete="off"
              spellcheck="false"
            />
            <span class="hint">
              The numeric Application ID from your Discord application. ABJ uses it for the
              IPC handshake; it does not need a bot or a user token.
            </span>
          </div>

          <div class="field span-2">
            <label class="label" for="activity-name">{t("Activity name")}</label>
            <input
              id="activity-name"
              class="input"
              maxlength="128"
              bind:value={draft.activityName}
              placeholder="Grand Theft Auto VI"
            />
          </div>

          <div class="field">
            <label class="label" for="details">{t("Primary text")} <span class="label-optional">{t("Details")}</span></label>
            <textarea
              id="details"
              class="textarea"
              maxlength="128"
              bind:value={draft.details}
              placeholder={t("Playing Grand Theft Auto VI")}
            ></textarea>
            <span class="hint">{draft.details.length}/128</span>
          </div>

          <div class="field">
            <label class="label" for="state">{t("Secondary text")} <span class="label-optional">{t("State")}</span></label>
            <textarea
              id="state"
              class="textarea"
              maxlength="128"
              bind:value={draft.state}
              placeholder="Vice City, Leonida"
            ></textarea>
            <span class="hint">{draft.state.length}/128</span>
          </div>

          <div class="field">
            <label class="label" for="large-image">{t("Large image key")}</label>
            <input
              id="large-image"
              class="input mono"
              bind:value={draft.largeImage}
              placeholder="gta6_logo"
              spellcheck="false"
            />
          </div>

          <div class="field">
            <label class="label" for="large-text">{t("Large image tooltip")}</label>
            <input
              id="large-text"
              class="input"
              maxlength="128"
              bind:value={draft.largeText}
              placeholder="Grand Theft Auto VI"
            />
          </div>

          <div class="field">
            <label class="label" for="small-image">{t("Small image key")}</label>
            <input
              id="small-image"
              class="input mono"
              bind:value={draft.smallImage}
              placeholder="abj_badge"
              spellcheck="false"
            />
          </div>

          <div class="field">
            <label class="label" for="small-text">{t("Small image tooltip")}</label>
            <input
              id="small-text"
              class="input"
              maxlength="128"
              bind:value={draft.smallText}
              placeholder={t("Tracked by ABJ")}
            />
          </div>

          <div class="span-2">
            <div class="toggle-row">
              <div class="toggle-copy">
                <div class="toggle-title">{t("Show elapsed timer")}</div>
                <div class="toggle-note">
                  Adds the session start timestamp to the Discord activity while the identity
                  session is active.
                </div>
              </div>
              <Toggle
                checked={draft.showTimestamp}
                label={t("Show elapsed timer")}
                onchange={(checked) => (draft.showTimestamp = checked)}
              />
            </div>
          </div>

          <div class="field span-2">
            <label class="label" for="server-url">
              {t("Game server link")}
              <span class="label-optional">{t("Discord button")}</span>
            </label>
            <input
              id="server-url"
              class="input mono"
              bind:value={draft.serverUrl}
              placeholder="https://discord.gg/your-server"
              spellcheck="false"
            />
            <span class="hint">
              When someone clicks your activity in Discord, this link opens as a button. It must
              start with https:// and point to your GTA server (Discord invite, server page or
              launcher).
            </span>
          </div>

          <div class="field span-2">
            <label class="label" for="server-label">{t("Button label")}</label>
            <input
              id="server-label"
              class="input"
              maxlength="64"
              bind:value={draft.serverLabel}
              placeholder={t("Join server")}
            />
          </div>
        </div>

        {#if validationError}
          <div class="field-error" role="alert" style="margin-top: 13px;">{validationError}</div>
        {/if}

        <div class="form-actions">
          <span class="form-actions-note">
            {t("Changes are applied to new or reconnected presence sessions.")}
          </span>
          <button
            type="button"
            class="btn"
            disabled={app.isBusy('config') || app.isBusy('discord-test')}
            onclick={() => void saveAndTest()}
          >
            <Icon name="plug" size={12} /> {t("Save \u0026 test")}
          </button>
          <button
            type="button"
            class="btn btn-primary"
            disabled={app.isBusy('config')}
            onclick={() => void save()}
          >
            <Icon name="save" size={12} /> {t("Save")}
          </button>
        </div>
      </div>
    </section>

    <div style="display:flex;flex-direction:column;gap:13px;">
      <section class="discord-preview">
        <div class="preview-label"><Icon name="discord" size={11} /> {t("Discord preview")}</div>
        <div class="discord-card">
          <div class="discord-assets">
            <div class="discord-large-art">{draft.largeImage.trim() || 'LARGE ART'}</div>
            <div class="discord-small-art">{draft.smallImage.trim() || 'SM'}</div>
          </div>
          <div class="discord-copy">
            <div class="discord-activity-name">{previewName}</div>
            <div class="discord-line">{previewDetails}</div>
            <div class="discord-line dim">{previewState}</div>
            {#if draft.showTimestamp}
              <div class="discord-elapsed"><Icon name="clock" size={9} /> {t("elapsed 00:00")}</div>
            {/if}
            {#if draft.serverUrl.trim()}
              <div class="discord-button">
                <Icon name="external" size={9} />
                {draft.serverLabel.trim() || 'Join server'}
              </div>
            {/if}
          </div>
        </div>
        <p class="preview-note">
          {t("The art boxes show the configured keys:")}
          <span class="asset-key">{draft.largeImage || 'none'}</span>
          <span class="asset-key">{draft.smallImage || 'none'}</span>.
          Discord only displays them if those exact assets exist in your application.
        </p>
      </section>

      <section class="panel">
        <header class="panel-header">
          <div class="panel-heading">
            <span class="panel-icon"><Icon name="shield" size={14} /></span>
            <div>
              <h2 class="panel-title">{t("Connection facts")}</h2>
              <p class="panel-caption">{t("No bot, token or OAuth required")}</p>
            </div>
          </div>
        </header>
        <div class="panel-body">
          <div class="tech-list">
            <div class="tech-row">
              <span class="tech-key">{t("Transport")}</span>
              <span class="tech-value">Named pipe · discord-ipc-0…9</span>
            </div>
            <div class="tech-row">
              <span class="tech-key">{t("Handshake")}</span>
              <span class="tech-value">{t("READY response required")}</span>
            </div>
            <div class="tech-row">
              <span class="tech-key">{t("Activity")}</span>
              <span class="tech-value">SET_ACTIVITY / CLEAR_ACTIVITY</span>
            </div>
            <div class="tech-row">
              <span class="tech-key">Application ID</span>
              <span class="tech-value">{draft.applicationId || 'not set'}</span>
            </div>
          </div>
        </div>
      </section>
    </div>
  </div>
</div>
