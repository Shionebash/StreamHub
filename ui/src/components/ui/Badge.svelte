<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    variant?: 'live' | 'vod' | 'audio' | 'mint' | 'amber' | 'neutral';
    compact?: boolean;
    class?: string;
    children: Snippet;
  }

  let {
    variant = 'neutral',
    compact = false,
    class: className = '',
    children,
  }: Props = $props();
</script>

<span class="sh-badge sh-badge-{variant} {compact ? 'is-compact' : ''} {className}">
  {@render children()}
</span>

<style>
  .sh-badge {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 2px 6px;
    border-radius: var(--radius-tag);
    font-family: var(--font-mono);
    font-size: 10px;
    font-weight: 700;
    line-height: 1.25;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    flex-shrink: 0;
  }

  .sh-badge.is-compact {
    font-size: 9.5px;
    padding: 1px 5px;
    border-radius: 4px;
  }

  .sh-badge-live {
    background-color: var(--red);
    color: #ffffff;
  }

  .sh-badge-vod {
    background-color: var(--accent);
    color: var(--on-accent);
  }

  .sh-badge-audio {
    background-color: var(--accent-weak);
    color: var(--blue);
    border: 1px solid var(--accent-mid);
  }

  .sh-badge-mint {
    background-color: var(--green-weak);
    color: var(--green);
    border: 1px solid rgba(52, 211, 153, 0.3);
  }

  .sh-badge-amber {
    background-color: var(--gold-weak);
    color: var(--gold);
    border: 1px solid rgba(251, 191, 36, 0.32);
  }

  .sh-badge-neutral {
    background-color: var(--surface-2);
    color: var(--muted);
    border: 1px solid var(--border);
  }
</style>
