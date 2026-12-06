<script lang="ts">
  interface Props {
    size?: number;
    class?: string;
  }

  let { size = 32, class: className = '' }: Props = $props();
</script>

<svg
  class={className}
  width={size}
  height={size}
  viewBox="0 0 64 64"
  fill="none"
  aria-hidden="true"
>
  <rect x="1" y="1" width="62" height="62" rx="17" fill="currentColor" fill-opacity=".08" />
  <rect
    x="1"
    y="1"
    width="62"
    height="62"
    rx="17"
    stroke="currentColor"
    stroke-opacity=".28"
  />
  <path
    d="M19 48 31.2 15h2.6L46 48h-7.4l-2.2-6.6h-8.6L25.4 48H19Zm10.6-13h5.4l-2.7-8.2-2.7 8.2Z"
    fill="currentColor"
  />
  <path
    d="M19 52h27"
    stroke="currentColor"
    stroke-width="2"
    stroke-linecap="round"
    stroke-opacity=".55"
  />
</svg>
