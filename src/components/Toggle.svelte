<script lang="ts">
  interface Props {
    checked: boolean;
    label: string;
    disabled?: boolean;
    onchange?: (checked: boolean) => void;
  }

  let { checked, label, disabled = false, onchange }: Props = $props();
</script>

<button
  type="button"
  class="toggle"
  role="switch"
  aria-label={label}
  aria-checked={checked}
  {disabled}
  onclick={() => onchange?.(!checked)}
>
  <span class="toggle-thumb"></span>
</button>
