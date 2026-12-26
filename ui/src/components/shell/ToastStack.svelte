<script lang="ts">
  import { Icon } from '../icons';
  import { appStore } from '../../lib/store.svelte';
</script>

{#if appStore.toasts.length > 0}
  <div class="toast-stack" role="region" aria-live="polite" aria-label="Notificaciones">
    {#each appStore.toasts as toast (toast.id)}
      <div class="toast toast-{toast.level} anim-toast-in" role="status">
        <span class="toast-icon" aria-hidden="true">
          {#if toast.level === 'success'}
            <Icon name="CheckCircle2" size={15} strokeWidth={1.9} />
          {:else if toast.level === 'error'}
            <Icon name="CircleAlert" size={15} strokeWidth={1.9} />
          {:else}
            <Icon name="Info" size={15} strokeWidth={1.9} />
          {/if}
        </span>
        <span class="toast-msg">{toast.message}</span>
        <button
          type="button"
          class="toast-close"
          aria-label="Cerrar notificación"
          onclick={() => appStore.dismissToast(toast.id)}
        >
          <Icon name="X" size={13} strokeWidth={1.9} />
        </button>
        <span
          class="toast-drain"
          style:animation-duration="{toast.durationMs}ms"
          aria-hidden="true"
        ></span>
      </div>
    {/each}
  </div>
{/if}

<style>
  .toast-stack {
    position: fixed;
    right: 14px;
    bottom: 14px;
    z-index: var(--z-toast);
    display: flex;
    flex-direction: column;
    gap: 8px;
    width: min(360px, calc(100vw - 28px));
    pointer-events: none;
  }

  .toast {
    position: relative;
    display: flex;
    align-items: flex-start;
    gap: 9px;
    padding: 10px 10px 12px 11px;
    border-radius: var(--radius-control);
    border: 1px solid var(--border-2);
    background-color: var(--surface);
    color: var(--text);
    overflow: hidden;
    pointer-events: auto;
  }

  .toast-icon {
    display: inline-flex;
    margin-top: 1px;
    flex-shrink: 0;
  }

  .toast-info .toast-icon {
    color: var(--blue);
  }

  .toast-success .toast-icon {
    color: var(--green);
  }

  .toast-error .toast-icon {
    color: var(--red);
  }

  .toast-msg {
    flex: 1;
    min-width: 0;
    font-size: 12.5px;
    line-height: 1.35;
    overflow-wrap: anywhere;
  }

  .toast-close {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 20px;
    height: 20px;
    border-radius: 5px;
    color: var(--dim);
    flex-shrink: 0;
    transition: background-color var(--dur-fast) var(--ease-ui), color var(--dur-fast) var(--ease-ui);
  }

  .toast-close:hover {
    background-color: var(--surface-2);
    color: var(--text);
  }

  .toast-drain {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    height: 2px;
    transform-origin: left center;
    background-color: var(--accent);
    animation-name: sh-drain;
    animation-timing-function: linear;
    animation-fill-mode: forwards;
  }

  .toast-success .toast-drain {
    background-color: var(--green);
  }

  .toast-error .toast-drain {
    background-color: var(--red);
  }
</style>
