<script lang="ts">
  import { onMount } from 'svelte';
  import { Icon } from '../icons';
  import { chatStore } from '../../lib/chatStore.svelte';
  import SegmentedControl, { type SegmentOption } from '../ui/SegmentedControl.svelte';
  import type { EmoteOrigin } from '../../lib/types';

  type SourceFilter = 'all' | EmoteOrigin;

  interface Props {
    channel: string;
    onSelect: (code: string, keepOpen: boolean) => void;
    onClose: () => void;
  }

  let { channel, onSelect, onClose }: Props = $props();

  let source = $state<SourceFilter>('all');
  let query = $state('');
  let limit = $state(220);
  let searchEl = $state<HTMLInputElement | null>(null);

  let allEmotes = $derived(chatStore.emotesByChannel[channel] ?? []);

  let filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return allEmotes.filter((e) => {
      if (source !== 'all' && e.origin !== source) return false;
      if (q && !e.name.toLowerCase().includes(q)) return false;
      return true;
    });
  });

  let visible = $derived(filtered.slice(0, limit));
  let hasMore = $derived(filtered.length > limit);

  let sourceOptions = $derived<SegmentOption<SourceFilter>[]>([
    { value: 'all', label: 'Todos' },
    { value: '7TV', label: '7TV' },
    { value: 'Twitch', label: 'Twitch' },
    { value: 'BTTV', label: 'BTTV' },
    { value: 'FFZ', label: 'FFZ' },
  ]);

  onMount(() => {
    searchEl?.focus();
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.stopPropagation();
        onClose();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  });

  function handleSourceChange(next: SourceFilter) {
    source = next;
    limit = 220;
  }

  function handleQueryInput() {
    limit = 220;
  }
</script>

<div class="emote-popover anim-modal-in" role="dialog" aria-label="Selector de emotes">
  <div class="emote-head">
    <span class="emote-title">Emotes</span>
    <span class="emote-count mono">{filtered.length}</span>
    <button type="button" class="pop-close" title="Cerrar" aria-label="Cerrar" onclick={onClose}>
      <Icon name="X" size={14} strokeWidth={1.75} />
    </button>
  </div>

  <div class="emote-controls">
    <SegmentedControl
      options={sourceOptions}
      value={source}
      onchange={handleSourceChange}
      size="sm"
      fullWidth
      ariaLabel="Filtrar emotes por origen"
    />

    <div class="emote-search-wrap">
      <Icon name="Search" size={13} strokeWidth={1.75} class="emote-search-icon" />
      <input
        bind:this={searchEl}
        bind:value={query}
        oninput={handleQueryInput}
        type="text"
        class="sh-input emote-search"
        placeholder="Buscar emote..."
        aria-label="Buscar emote"
      />
      {#if query}
        <button
          type="button"
          class="clear-btn"
          aria-label="Limpiar búsqueda"
          onclick={() => {
            query = '';
            limit = 220;
            searchEl?.focus();
          }}
        >
          <Icon name="X" size={12} strokeWidth={1.75} />
        </button>
      {/if}
    </div>
  </div>

  <div class="emote-grid-scroll">
    {#if visible.length === 0}
      <div class="emote-empty">
        {#if allEmotes.length === 0}
          Sin emotes cargados para #{channel}.
        {:else}
          Sin emotes que coincidan con el filtro.
        {/if}
      </div>
    {:else}
      <div class="emote-grid">
        {#each visible as emote (`${emote.origin}:${emote.owner}:${emote.name}`)}
          <button
            type="button"
            class="emote-cell"
            title="{emote.name} · {emote.origin}"
            onclick={(e) => onSelect(emote.name, e.shiftKey)}
          >
            <img
              src={chatStore.emoteUrl(channel, emote.url)}
              alt={emote.name}
              loading="lazy"
              decoding="async"
            />
          </button>
        {/each}
      </div>
      {#if hasMore}
        <button type="button" class="load-more-btn" onclick={() => (limit += 220)}>
          Mostrar más ({filtered.length - limit} restantes)
        </button>
      {/if}
    {/if}
  </div>

  <div class="emote-foot">
    <span>Clic: insertar · Shift+clic: insertar varios</span>
  </div>
</div>

<style>
  .emote-popover {
    position: absolute;
    bottom: calc(100% + 6px);
    left: 8px;
    right: 8px;
    height: 310px;
    max-height: 55vh;
    z-index: var(--z-popover);
    display: flex;
    flex-direction: column;
    border-radius: var(--radius-card);
    background-color: var(--surface);
    border: 1px solid var(--border-2);
    box-shadow: 0 12px 28px rgba(0, 0, 0, 0.42);
    overflow: hidden;
  }

  .emote-head {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 8px 10px 6px;
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
  }

  .emote-title {
    font-size: 12px;
    font-weight: 700;
    color: var(--text);
  }

  .emote-count {
    font-size: 10.5px;
    color: var(--dim);
    margin-right: auto;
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

  .emote-controls {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 10px;
    border-bottom: 1px solid var(--border);
    background-color: var(--surface-2);
    flex-shrink: 0;
  }

  .emote-search-wrap {
    position: relative;
    display: flex;
    align-items: center;
  }

  .emote-search-wrap :global(.emote-search-icon) {
    position: absolute;
    left: 8px;
    color: var(--dim);
    pointer-events: none;
  }

  .emote-search {
    width: 100%;
    height: 28px;
    padding: 0 26px 0 26px;
    font-size: 12px;
    background-color: var(--surface);
  }

  .clear-btn {
    position: absolute;
    right: 6px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 18px;
    height: 18px;
    border-radius: 4px;
    color: var(--dim);
  }

  .clear-btn:hover {
    color: var(--text);
    background-color: var(--surface-3);
  }

  .emote-grid-scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 8px;
  }

  .emote-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(38px, 1fr));
    gap: 4px;
  }

  .emote-cell {
    display: flex;
    align-items: center;
    justify-content: center;
    height: 36px;
    padding: 3px;
    border-radius: var(--radius-chip);
    border: 1px solid transparent;
    transition: background-color var(--dur-fast) var(--ease-ui), border-color var(--dur-fast) var(--ease-ui);
  }

  .emote-cell:hover {
    background-color: var(--surface-2);
    border-color: var(--border-2);
  }

  .emote-cell img {
    max-width: 28px;
    max-height: 28px;
    object-fit: contain;
  }

  .emote-empty {
    display: flex;
    align-items: center;
    justify-content: center;
    height: 100%;
    min-height: 120px;
    font-size: 12px;
    color: var(--dim);
    text-align: center;
    padding: 12px;
  }

  .load-more-btn {
    display: block;
    width: 100%;
    margin-top: 8px;
    height: 28px;
    border-radius: var(--radius-chip);
    background-color: var(--surface-2);
    border: 1px solid var(--border);
    color: var(--muted);
    font-size: 11.5px;
    font-weight: 600;
  }

  .load-more-btn:hover {
    color: var(--text);
    border-color: var(--border-2);
  }

  .emote-foot {
    padding: 5px 10px;
    border-top: 1px solid var(--border);
    font-size: 10.5px;
    color: var(--dim);
    flex-shrink: 0;
  }
</style>
