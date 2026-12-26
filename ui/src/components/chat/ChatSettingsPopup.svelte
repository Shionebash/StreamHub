<script lang="ts">
  import { onMount } from 'svelte';
  import { Icon } from '../icons';
  import { appStore } from '../../lib/store.svelte';
  import { chatStore } from '../../lib/chatStore.svelte';
  import ToggleSwitch from '../ui/ToggleSwitch.svelte';
  import Button from '../ui/Button.svelte';

  interface Props {
    channel: string | null;
    onClose: () => void;
    onOpenChatterino?: () => void;
  }

  let { channel, onClose, onOpenChatterino }: Props = $props();

  let fontSize = $derived(appStore.config.chat_font || 13);
  let hasChatterino = $derived(Boolean(appStore.config.chatterino?.trim()));

  onMount(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.stopPropagation();
        onClose();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  });

  function setFontSize(e: Event) {
    const val = Number((e.currentTarget as HTMLInputElement).value);
    if (!Number.isNaN(val)) {
      appStore.updateConfig({ chat_font: Math.max(11, Math.min(18, val)) });
    }
  }

  function clearCurrentChat() {
    if (!channel) return;
    chatStore.clearChannel(channel);
    appStore.showToast(`Chat de #${channel} limpiado`, 'info', 2200);
    onClose();
  }
</script>

<div class="settings-popover anim-modal-in" role="dialog" aria-label="Ajustes del chat">
  <div class="pop-head">
    <span class="pop-title">Ajustes del chat</span>
    <button type="button" class="pop-close" title="Cerrar" aria-label="Cerrar" onclick={onClose}>
      <Icon name="X" size={14} strokeWidth={1.75} />
    </button>
  </div>

  <div class="pop-body">
    <label class="slider-row">
      <div class="slider-meta">
        <span>Tamaño de fuente</span>
        <span class="mono slider-val">{fontSize}px</span>
      </div>
      <input
        type="range"
        min="11"
        max="18"
        step="1"
        value={fontSize}
        oninput={setFontSize}
        class="font-slider"
      />
    </label>

    <div class="divider"></div>

    <div class="toggle-list">
      <div class="toggle-row">
        <span>Insignias</span>
        <ToggleSwitch
          checked={appStore.config.chat_badges}
          label="Mostrar insignias"
          onchange={(v) => appStore.updateConfig({ chat_badges: v })}
        />
      </div>

      <div class="toggle-row">
        <span>Hora</span>
        <ToggleSwitch
          checked={appStore.config.chat_time}
          label="Mostrar hora"
          onchange={(v) => appStore.updateConfig({ chat_time: v })}
        />
      </div>

      <div class="toggle-row">
        <span>Filas alternas</span>
        <ToggleSwitch
          checked={appStore.config.chat_alt}
          label="Filas alternas"
          onchange={(v) => appStore.updateConfig({ chat_alt: v })}
        />
      </div>

      <div class="toggle-row">
        <span>Solo texto</span>
        <ToggleSwitch
          checked={appStore.config.text_only}
          label="Modo solo texto sin emotes"
          onchange={(v) => appStore.updateConfig({ text_only: v })}
        />
      </div>
    </div>

    <div class="divider"></div>

    <div class="pop-actions">
      <Button variant="secondary" size="sm" block disabled={!channel} onclick={clearCurrentChat}>
        {#snippet icon()}<Icon name="Trash2" size={13} strokeWidth={1.75} />{/snippet}
        Limpiar chat
      </Button>

      {#if hasChatterino && onOpenChatterino}
        <Button
          variant="secondary"
          size="sm"
          block
          onclick={() => {
            onOpenChatterino();
            onClose();
          }}
        >
          {#snippet icon()}<Icon name="ExternalLink" size={13} strokeWidth={1.75} />{/snippet}
          Abrir Chatterino
        </Button>
      {/if}
    </div>
  </div>
</div>

<style>
  .settings-popover {
    position: absolute;
    bottom: calc(100% + 6px);
    right: 8px;
    width: min(248px, calc(100% - 16px));
    z-index: var(--z-popover);
    border-radius: var(--radius-card);
    background-color: var(--surface);
    border: 1px solid var(--border-2);
    box-shadow: 0 12px 28px rgba(0, 0, 0, 0.42);
    overflow: hidden;
  }

  .pop-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 10px 6px;
    border-bottom: 1px solid var(--border);
  }

  .pop-title {
    font-size: 12px;
    font-weight: 700;
    color: var(--text);
  }

  .pop-close {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 22px;
    height: 22px;
    border-radius: 5px;
    color: var(--muted);
  }

  .pop-close:hover {
    background-color: var(--surface-2);
    color: var(--text);
  }

  .pop-body {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 10px;
  }

  .slider-row {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .slider-meta {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 12px;
    color: var(--text);
  }

  .slider-val {
    font-size: 11px;
    color: var(--accent);
    font-weight: 700;
  }

  .font-slider {
    width: 100%;
    accent-color: var(--accent);
    cursor: pointer;
  }

  .divider {
    height: 1px;
    background-color: var(--border);
  }

  .toggle-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .toggle-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 12px;
    color: var(--text);
  }

  .pop-actions {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
</style>
