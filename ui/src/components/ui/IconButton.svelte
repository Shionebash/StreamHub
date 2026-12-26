<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';

  interface Props extends HTMLButtonAttributes {
    size?: 28 | 32;
    active?: boolean;
    danger?: boolean;
    ghost?: boolean;
    title: string;
    children: Snippet;
  }

  let {
    size = 28,
    active = false,
    danger = false,
    ghost = false,
    type = 'button',
    disabled = false,
    title,
    class: className = '',
    children,
    ...rest
  }: Props = $props();
</script>

<button
  {type}
  {disabled}
  {title}
  aria-label={rest['aria-label'] ?? title}
  style:width="{size}px"
  style:height="{size}px"
  class="sh-icon-btn {active ? 'is-active' : ''} {danger ? 'is-danger' : ''} {ghost ? 'is-ghost' : ''} {className}"
  {...rest}
>
  {@render children()}
</button>

<style>
  .sh-icon-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    border-radius: var(--radius-control);
    border: 1px solid var(--border);
    background-color: var(--surface-2);
    color: var(--muted);
    transition:
      background-color var(--dur-fast) var(--ease-ui),
      border-color var(--dur-fast) var(--ease-ui),
      color var(--dur-fast) var(--ease-ui),
      transform var(--dur-fast) var(--ease-ui);
  }

  .sh-icon-btn.is-ghost {
    background-color: transparent;
    border-color: transparent;
  }

  .sh-icon-btn:hover:not(:disabled) {
    background-color: var(--surface-3);
    border-color: var(--border-2);
    color: var(--text);
  }

  .sh-icon-btn:active:not(:disabled) {
    transform: scale(0.95);
  }

  .sh-icon-btn.is-active {
    background-color: var(--accent-weak);
    border-color: var(--accent);
    color: var(--text);
    --icon-fill: var(--icon-fill-accent);
  }

  .sh-icon-btn.is-danger:hover:not(:disabled) {
    background-color: var(--red-weak);
    border-color: rgba(232, 69, 44, 0.5);
    color: var(--red);
    --icon-fill: var(--icon-fill-live);
  }

  .sh-icon-btn:disabled {
    opacity: 0.42;
    cursor: not-allowed;
  }
</style>
