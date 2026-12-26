<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';

  interface Props extends HTMLButtonAttributes {
    variant?: 'primary' | 'secondary' | 'ghost' | 'danger';
    size?: 'sm' | 'md';
    active?: boolean;
    block?: boolean;
    children?: Snippet;
    icon?: Snippet;
  }

  let {
    variant = 'secondary',
    size = 'md',
    active = false,
    block = false,
    type = 'button',
    disabled = false,
    class: className = '',
    children,
    icon,
    ...rest
  }: Props = $props();
</script>

<button
  {type}
  {disabled}
  class="sh-btn sh-btn-{variant} sh-btn-{size} {active ? 'is-active' : ''} {block ? 'is-block' : ''} {className}"
  {...rest}
>
  {#if icon}
    <span class="sh-btn-icon" aria-hidden="true">
      {@render icon()}
    </span>
  {/if}
  {#if children}
    <span class="sh-btn-label">{@render children()}</span>
  {/if}
</button>

<style>
  .sh-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    border-radius: var(--radius-control);
    border: 1px solid transparent;
    font-weight: 600;
    line-height: 1.1;
    white-space: nowrap;
    cursor: pointer;
    transition:
      background-color var(--dur-fast) var(--ease-ui),
      border-color var(--dur-fast) var(--ease-ui),
      color var(--dur-fast) var(--ease-ui),
      transform var(--dur-fast) var(--ease-ui);
  }

  .sh-btn:active:not(:disabled) {
    transform: scale(0.98);
  }

  .sh-btn:disabled {
    opacity: 0.48;
    cursor: not-allowed;
  }

  .sh-btn-md {
    height: 30px;
    padding: 0 12px;
    font-size: 12px;
  }

  .sh-btn-sm {
    height: 26px;
    padding: 0 9px;
    font-size: 11.5px;
    border-radius: var(--radius-chip);
  }

  .is-block {
    width: 100%;
  }

  .sh-btn-primary {
    background-color: var(--accent);
    border-color: var(--accent);
    color: var(--on-accent);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.16);
    --icon-fill: color-mix(in srgb, var(--on-accent) 22%, transparent);
    --icon-fill-accent: color-mix(in srgb, var(--on-accent) 26%, transparent);
    --icon-fill-muted: color-mix(in srgb, var(--on-accent) 18%, transparent);
    --icon-fill-live: color-mix(in srgb, var(--on-accent) 22%, transparent);
    --icon-fill-gold: color-mix(in srgb, var(--on-accent) 22%, transparent);
    --icon-fill-mint: color-mix(in srgb, var(--on-accent) 22%, transparent);
  }

  .sh-btn-primary:hover:not(:disabled) {
    filter: brightness(1.07);
  }

  .sh-btn-secondary {
    background-color: var(--surface-2);
    border-color: var(--border);
    color: var(--text);
  }

  .sh-btn-secondary:hover:not(:disabled) {
    background-color: var(--surface-3);
    border-color: var(--border-2);
  }

  .sh-btn-secondary.is-active {
    background-color: var(--accent-weak);
    border-color: var(--accent);
    color: var(--text);
  }

  .sh-btn-ghost {
    background-color: transparent;
    border-color: transparent;
    color: var(--muted);
  }

  .sh-btn-ghost:hover:not(:disabled) {
    background-color: var(--surface-2);
    color: var(--text);
  }

  .sh-btn-ghost.is-active {
    background-color: var(--accent-weak);
    border-color: var(--accent);
    color: var(--text);
  }

  .sh-btn-danger {
    background-color: var(--red-weak);
    border-color: rgba(232, 69, 44, 0.35);
    color: var(--red);
  }

  .sh-btn-danger:hover:not(:disabled) {
    background-color: var(--red);
    border-color: var(--red);
    color: #ffffff;
  }

  .sh-btn-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .sh-btn-label {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
</style>
