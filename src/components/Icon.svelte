<script lang="ts">
  import type { IconName } from '../lib/icon-types';

  interface Props {
    name: IconName;
    size?: number;
    strokeWidth?: number;
    class?: string;
  }

  let { name, size = 16, strokeWidth = 1.7, class: className = '' }: Props = $props();
</script>

<svg
  class={className}
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width={strokeWidth}
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  {#if name === 'dashboard'}
    <rect x="3" y="3" width="7" height="7" rx="1.5" />
    <rect x="14" y="3" width="7" height="7" rx="1.5" />
    <rect x="3" y="14" width="7" height="7" rx="1.5" />
    <rect x="14" y="14" width="7" height="7" rx="1.5" />
  {:else if name === 'discord'}
    <path d="M8.2 6.1A15 15 0 0 0 5 7.6C2.9 11.1 2.2 14.5 2.6 17.6a15 15 0 0 0 4.5 2.3l1.1-1.8a10 10 0 0 1-1.5-.7l.4-.3a10.7 10.7 0 0 0 9.8 0l.4.3a12 12 0 0 1-1.5.7l1.1 1.8a15 15 0 0 0 4.5-2.3c.5-3.7-.8-7.1-2.5-10a15 15 0 0 0-3.1-1.5l-.8 1.6a13 13 0 0 0-4-.6 13 13 0 0 0-4 .6L8.2 6Z" />
    <circle cx="8.8" cy="13.1" r="1.4" fill="currentColor" stroke="none" />
    <circle cx="15.2" cy="13.1" r="1.4" fill="currentColor" stroke="none" />
  {:else if name === 'scan'}
    <path d="M4 8V5a1 1 0 0 1 1-1h3M16 4h3a1 1 0 0 1 1 1v3M20 16v3a1 1 0 0 1-1 1h-3M8 20H5a1 1 0 0 1-1-1v-3" />
    <path d="M7.5 12h9M12 7.5v9" />
  {:else if name === 'flask'}
    <path d="M9 3h6M10 3v5.3L5.2 17a2 2 0 0 0 1.8 3h10a2 2 0 0 0 1.8-3L14 8.3V3" />
    <path d="M7.2 15h9.6" />
  {:else if name === 'settings'}
    <circle cx="12" cy="12" r="3" />
    <path d="M19.4 15a1.7 1.7 0 0 0 .3 1.9l.1.1-2.8 2.8-.1-.1a1.7 1.7 0 0 0-1.9-.3 1.7 1.7 0 0 0-1 1.6v.2h-4V21a1.7 1.7 0 0 0-1-1.6 1.7 1.7 0 0 0-1.9.3l-.1.1L4.2 17l.1-.1a1.7 1.7 0 0 0 .3-1.9A1.7 1.7 0 0 0 3 14H2.8v-4H3a1.7 1.7 0 0 0 1.6-1 1.7 1.7 0 0 0-.3-1.9L4.2 7 7 4.2l.1.1a1.7 1.7 0 0 0 1.9.3A1.7 1.7 0 0 0 10 3v-.2h4V3a1.7 1.7 0 0 0 1 1.6 1.7 1.7 0 0 0 1.9-.3l.1-.1L19.8 7l-.1.1a1.7 1.7 0 0 0-.3 1.9 1.7 1.7 0 0 0 1.6 1h.2v4H21a1.7 1.7 0 0 0-1.6 1Z" />
  {:else if name === 'info'}
    <circle cx="12" cy="12" r="9" />
    <path d="M12 11v5M12 8h.01" />
  {:else if name === 'play'}
    <path d="m8 5 11 7-11 7V5Z" fill="currentColor" stroke="none" />
  {:else if name === 'pause'}
    <path d="M8 5v14M16 5v14" stroke-width="3" />
  {:else if name === 'refresh'}
    <path d="M20 11a8 8 0 1 0-2.3 6.3M20 4v7h-7" />
  {:else if name === 'check'}
    <path d="m5 12.5 4.5 4.5L19 7" />
  {:else if name === 'close'}
    <path d="M6 6l12 12M18 6 6 18" />
  {:else if name === 'alert'}
    <path d="M10.3 4.2 2.8 17a2 2 0 0 0 1.7 3h15a2 2 0 0 0 1.7-3L13.7 4.2a2 2 0 0 0-3.4 0Z" />
    <path d="M12 9v4M12 17h.01" />
  {:else if name === 'clock'}
    <circle cx="12" cy="12" r="9" />
    <path d="M12 7v5l3 2" />
  {:else if name === 'chevron-right'}
    <path d="m9 5 7 7-7 7" />
  {:else if name === 'terminal'}
    <rect x="3" y="4" width="18" height="16" rx="2" />
    <path d="m7 9 3 3-3 3M13 15h4" />
  {:else if name === 'folder'}
    <path d="M3 7a2 2 0 0 1 2-2h5l2 2h7a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7Z" />
  {:else if name === 'trash'}
    <path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5M14 11v5" />
  {:else if name === 'save'}
    <path d="M5 3h12l3 3v15H4V4a1 1 0 0 1 1-1Z" />
    <path d="M8 3v6h8V3M8 21v-7h8v7" />
  {:else if name === 'plug'}
    <path d="m9 3 3 3-3 3-3-3 3-3ZM15 9l3 3-3 3-3-3 3-3ZM6 15l3 3 3-3-3-3-3 3ZM3 21l3-3M17 7l3-3" />
  {:else if name === 'gamepad'}
    <path d="M7 7h10a5 5 0 0 1 4.7 6.7l-1.2 3.4a2.5 2.5 0 0 1-4.2.9L14 15h-4l-2.3 3a2.5 2.5 0 0 1-4.2-.9l-1.2-3.4A5 5 0 0 1 7 7Z" />
    <path d="M8 10v4M6 12h4M15 11h.01M18 13h.01" />
  {:else if name === 'shield'}
    <path d="M12 3 4 6v5c0 5 3.4 8.6 8 10 4.6-1.4 8-5 8-10V6l-8-3Z" />
    <path d="m9 12 2 2 4-4" />
  {:else if name === 'wifi'}
    <path d="M2.5 9a15 15 0 0 1 19 0M5.5 12.5a10 10 0 0 1 13 0M8.7 16a5 5 0 0 1 6.6 0M12 20h.01" />
  {:else if name === 'minimize'}
    <path d="M5 12h14" />
  {:else if name === 'maximize'}
    <rect x="5" y="5" width="14" height="14" rx="1" />
  {:else if name === 'restore'}
    <rect x="8" y="4" width="12" height="12" rx="1" />
    <path d="M16 16v3a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V9a1 1 0 0 1 1-1h3" />
  {:else if name === 'external'}
    <path d="M14 4h6v6M20 4l-9 9M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5" />
  {:else if name === 'spark'}
    <path d="m12 3 1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8L12 3ZM19 16l.9 2.1L22 19l-2.1.9L19 22l-.9-2.1L16 19l2.1-.9L19 16Z" />
  {:else if name === 'activity'}
    <path d="M3 12h4l2.5-6 5 12 2.5-6h4" />
  {:else if name === 'lock'}
    <rect x="4" y="10" width="16" height="11" rx="2" />
    <path d="M8 10V7a4 4 0 0 1 8 0v3M12 14v3" />
  {:else if name === 'power'}
    <path d="M12 3v9M6.3 6.3a8 8 0 1 0 11.4 0" />
  {/if}
</svg>
