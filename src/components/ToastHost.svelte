<script lang="ts">
  import { t } from '../lib/i18n.svelte';
  import { app } from '../lib/store.svelte';
  import Icon from './Icon.svelte';
</script>

<div class="toast-stack" aria-live="polite">
  {#each app.toasts as toast (toast.id)}
    <div class="toast toast-{toast.kind}" role="status">
      <div class="toast-icon">
        <Icon
          name={toast.kind === 'success' ? 'check' : toast.kind === 'error' ? 'alert' : 'info'}
          size={13}
        />
      </div>
      <div class="toast-copy">
        <div class="toast-title">{toast.title}</div>
        {#if toast.message}
          <div class="toast-message">{toast.message}</div>
        {/if}
      </div>
      <button
        type="button"
        class="toast-close"
        aria-label={t("Dismiss notification")}
        onclick={() => app.dismissToast(toast.id)}
      >
        <Icon name="close" size={12} />
      </button>
    </div>
  {/each}
</div>
