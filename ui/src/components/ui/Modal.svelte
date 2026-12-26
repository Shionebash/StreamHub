<script lang="ts">
  import type { Snippet } from 'svelte';
  import { Icon } from '../icons';
  import IconButton from './IconButton.svelte';

  interface Props {
    open: boolean;
    onclose: () => void;
    title?: string;
    subtitle?: string;
    width?: string;
    maxHeight?: string;
    hideHeader?: boolean;
    children: Snippet;
    headerActions?: Snippet;
  }

  let {
    open,
    onclose,
    title,
    subtitle,
    width = '560px',
    maxHeight = '82vh',
    hideHeader = false,
    children,
    headerActions,
  }: Props = $props();

  function handleBackdropClick(e: MouseEvent) {
    if (e.target === e.currentTarget) {
      onclose();
    }
  }
</script>

{#if open}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="sh-modal-backdrop" onclick={handleBackdropClick}>
    <div
      class="sh-modal anim-modal-in"
      role="dialog"
      aria-modal="true"
      aria-label={title}
      style:width="min({width}, calc(100vw - 32px))"
      style:max-height={maxHeight}
    >
      {#if !hideHeader}
        <header class="sh-modal-header">
          <div class="sh-modal-titles">
            {#if title}
              <h2 class="sh-modal-title truncate">{title}</h2>
            {/if}
            {#if subtitle}
              <p class="sh-modal-sub truncate">{subtitle}</p>
            {/if}
          </div>
          <div class="sh-modal-actions">
            {#if headerActions}
              {@render headerActions()}
            {/if}
            <IconButton title="Cerrar (Esc)" ghost onclick={onclose}>
              <Icon name="X" size={15} strokeWidth={1.75} />
            </IconButton>
          </div>
        </header>
      {/if}
      <div class="sh-modal-body">
        {@render children()}
      </div>
    </div>
  </div>
{/if}

<style>
  .sh-modal-backdrop {
    position: fixed;
    inset: 0;
    z-index: var(--z-modal);
    display: flex;
    align-items: flex-start;
    justify-content: center;
    padding: 64px 16px 24px;
    background-color: var(--backdrop);
    animation: sh-fade-in var(--dur-state) var(--ease-ui);
  }

  .sh-modal {
    display: flex;
    flex-direction: column;
    overflow: hidden;
    border-radius: var(--radius-card);
    border: 1px solid var(--border-2);
    background-color: var(--surface);
    color: var(--text);
  }

  .sh-modal-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 12px 14px;
    border-bottom: 1px solid var(--border);
    background-color: var(--surface);
    flex-shrink: 0;
  }

  .sh-modal-titles {
    min-width: 0;
    flex: 1;
  }

  .sh-modal-title {
    font-size: 14px;
    font-weight: 700;
    line-height: 1.25;
  }

  .sh-modal-sub {
    margin-top: 2px;
    font-size: 11.5px;
    color: var(--muted);
  }

  .sh-modal-actions {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
  }

  .sh-modal-body {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
</style>
