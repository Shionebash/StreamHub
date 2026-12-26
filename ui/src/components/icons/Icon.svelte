<script lang="ts">
  import { ICON_DATA, type IconName, type IconPrimitive, type IconTone } from './iconData';

  interface Props {
    name: IconName;
    size?: number;
    strokeWidth?: number;
    fill?: string;
    class?: string;
  }

  let {
    name,
    size = 16,
    strokeWidth = 1.8,
    fill,
    class: className = '',
  }: Props = $props();

  let primitives = $derived<readonly IconPrimitive[]>(ICON_DATA[name]);

  const TONE_VARS: Record<IconTone, string> = {
    base: 'var(--icon-fill)',
    muted: 'var(--icon-fill-muted)',
    accent: 'var(--icon-fill-accent)',
    live: 'var(--icon-fill-live)',
    gold: 'var(--icon-fill-gold)',
    mint: 'var(--icon-fill-mint)',
    solid: 'currentColor',
  };

  function resolveFill(prim: IconPrimitive): string {
    if (!prim.fill) return 'none';
    if (prim.primaryFill) {
      if (fill === 'currentColor') return 'currentColor';
      if (fill === 'none') return 'var(--icon-fill-muted)';
    }
    return TONE_VARS[prim.fill];
  }

  function resolveStroke(prim: IconPrimitive): string {
    return prim.stroke === false ? 'none' : 'currentColor';
  }
</script>

<svg
  class="sh-icon {className}"
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  {#each primitives as prim}
    {#if prim.tag === 'path'}
      <path
        d={prim.d}
        fill={resolveFill(prim)}
        stroke={resolveStroke(prim)}
        stroke-width={prim.stroke === false ? undefined : (prim.strokeWidth ?? strokeWidth)}
      />
    {:else if prim.tag === 'rect'}
      <rect
        x={prim.x}
        y={prim.y}
        width={prim.width}
        height={prim.height}
        rx={prim.rx}
        ry={prim.ry}
        fill={resolveFill(prim)}
        stroke={resolveStroke(prim)}
        stroke-width={prim.stroke === false ? undefined : (prim.strokeWidth ?? strokeWidth)}
      />
    {:else if prim.tag === 'circle'}
      <circle
        cx={prim.cx}
        cy={prim.cy}
        r={prim.r}
        fill={resolveFill(prim)}
        stroke={resolveStroke(prim)}
        stroke-width={prim.stroke === false ? undefined : (prim.strokeWidth ?? strokeWidth)}
      />
    {:else if prim.tag === 'polygon'}
      <polygon
        points={prim.points}
        fill={resolveFill(prim)}
        stroke={resolveStroke(prim)}
        stroke-width={prim.stroke === false ? undefined : (prim.strokeWidth ?? strokeWidth)}
      />
    {:else if prim.tag === 'polyline'}
      <polyline
        points={prim.points}
        fill={resolveFill(prim)}
        stroke={resolveStroke(prim)}
        stroke-width={prim.stroke === false ? undefined : (prim.strokeWidth ?? strokeWidth)}
      />
    {:else if prim.tag === 'line'}
      <line
        x1={prim.x1}
        y1={prim.y1}
        x2={prim.x2}
        y2={prim.y2}
        stroke={resolveStroke(prim)}
        stroke-width={prim.stroke === false ? undefined : (prim.strokeWidth ?? strokeWidth)}
      />
    {/if}
  {/each}
</svg>

<style>
  .sh-icon {
    display: inline-block;
    flex-shrink: 0;
    vertical-align: middle;
  }
</style>
