<script lang="ts">
  interface Props {
    checked: boolean;
    onchange?: (checked: boolean) => void;
    disabled?: boolean;
    label?: string;
    id?: string;
  }

  let {
    checked = $bindable(false),
    onchange,
    disabled = false,
    label,
    id,
  }: Props = $props();

  function toggle() {
    if (disabled) return;
    const next = !checked;
    checked = next;
    onchange?.(next);
  }
</script>

<button
  {id}
  type="button"
  role="switch"
  aria-checked={checked}
  aria-label={label}
  {disabled}
  class="sh-switch {checked ? 'is-on' : ''}"
  onclick={toggle}
>
  <span class="sh-switch-knob" aria-hidden="true"></span>
</button>

<style>
  .sh-switch {
    position: relative;
    display: inline-flex;
    align-items: center;
    width: 36px;
    height: 20px;
    padding: 2px;
    flex-shrink: 0;
    border-radius: 999px;
    border: 1px solid var(--border-2);
    background-color: var(--surface-3);
    transition:
      background-color var(--dur-state) var(--ease-ui),
      border-color var(--dur-state) var(--ease-ui);
  }

  .sh-switch.is-on {
    background-color: var(--accent);
    border-color: var(--accent);
  }

  .sh-switch:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }

  .sh-switch-knob {
    width: 14px;
    height: 14px;
    border-radius: 999px;
    background-color: var(--text);
    transform: translateX(0);
    transition:
      transform var(--dur-state) var(--ease-ui),
      background-color var(--dur-state) var(--ease-ui);
  }

  .sh-switch.is-on .sh-switch-knob {
    background-color: var(--on-accent);
    transform: translateX(16px);
  }
</style>
