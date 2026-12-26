<script lang="ts">
  interface Props {
    size?: number;
    thickness?: number;
    color?: string;
    label?: string;
  }

  let {
    size = 16,
    thickness = 2,
    color = 'currentColor',
    label = 'Cargando',
  }: Props = $props();
</script>

<span
  class="sh-spinner"
  role="status"
  aria-label={label}
  style:width="{size}px"
  style:height="{size}px"
  style:border-width="{thickness}px"
  style:border-top-color={color}
></span>

<style>
  .sh-spinner {
    display: inline-block;
    border-radius: 999px;
    border-style: solid;
    border-color: var(--border-2);
    animation: sh-spin 0.72s linear infinite;
    flex-shrink: 0;
  }
</style>
