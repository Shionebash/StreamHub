<script lang="ts" module>
  export interface SegmentOption<V extends string = string> {
    value: V;
    label: string;
    count?: number | null;
  }
</script>

<script lang="ts" generics="T extends string">
  interface Props {
    options: SegmentOption<T>[];
    value: T;
    onchange?: (value: T) => void;
    size?: 'sm' | 'md';
    fullWidth?: boolean;
    ariaLabel?: string;
  }

  let {
    options,
    value,
    onchange,
    size = 'md',
    fullWidth = false,
    ariaLabel,
  }: Props = $props();

  let activeIndex = $derived(
    Math.max(
      0,
      options.findIndex((opt) => opt.value === value)
    )
  );
  let count = $derived(Math.max(1, options.length));
</script>

<div
  class="sh-seg sh-seg-{size} {fullWidth ? 'is-full' : ''}"
  role="tablist"
  aria-label={ariaLabel}
  style:--seg-count={count}
  style:--seg-index={activeIndex}
>
  <span class="sh-seg-thumb" aria-hidden="true"></span>
  {#each options as opt (opt.value)}
    <button
      type="button"
      role="tab"
      aria-selected={opt.value === value}
      class="sh-seg-item {opt.value === value ? 'is-selected' : ''}"
      onclick={() => onchange?.(opt.value)}
    >
      <span>{opt.label}</span>
      {#if opt.count !== undefined && opt.count !== null}
        <span class="sh-seg-count mono">{opt.count}</span>
      {/if}
    </button>
  {/each}
</div>

<style>
  .sh-seg {
    position: relative;
    display: inline-grid;
    grid-template-columns: repeat(var(--seg-count), minmax(0, 1fr));
    align-items: center;
    padding: 2px;
    border-radius: var(--radius-control);
    border: 1px solid var(--border);
    background-color: var(--surface-2);
    overflow: hidden;
  }

  .sh-seg.is-full {
    display: grid;
    width: 100%;
  }

  .sh-seg-thumb {
    position: absolute;
    top: 2px;
    bottom: 2px;
    left: 2px;
    width: calc((100% - 4px) / var(--seg-count));
    border-radius: var(--radius-chip);
    background-color: var(--surface);
    border: 1px solid var(--border-2);
    transform: translateX(calc(var(--seg-index) * 100%));
    transition: transform var(--dur-state) var(--ease-ui);
    pointer-events: none;
  }

  .sh-seg-item {
    position: relative;
    z-index: 1;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
    padding: 0 10px;
    font-weight: 600;
    color: var(--muted);
    white-space: nowrap;
    border-radius: var(--radius-chip);
    transition: color var(--dur-hover) var(--ease-ui);
  }

  .sh-seg-md .sh-seg-item {
    height: 24px;
    font-size: 11.5px;
  }

  .sh-seg-sm .sh-seg-item {
    height: 21px;
    font-size: 11px;
    padding: 0 8px;
  }

  .sh-seg-item:hover:not(.is-selected) {
    color: var(--text);
  }

  .sh-seg-item.is-selected {
    color: var(--text);
  }

  .sh-seg-count {
    font-size: 10px;
    color: var(--dim);
  }

  .sh-seg-item.is-selected .sh-seg-count {
    color: var(--accent);
  }
</style>
