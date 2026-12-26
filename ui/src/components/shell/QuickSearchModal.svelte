<script lang="ts">
  import { Icon } from '../icons';
  import { appStore } from '../../lib/store.svelte';
  import { formatViewers, normalizeLogin } from '../../lib/format';
  import Modal from '../ui/Modal.svelte';
  import Badge from '../ui/Badge.svelte';

  interface ResultItem {
    key: string;
    login: string;
    display: string;
    meta: string;
    live: boolean;
    viewers: number;
    source: 'live' | 'queue' | 'favorite' | 'open' | 'add';
  }

  let query = $state('');
  let selectedIndex = $state(0);
  let inputEl = $state<HTMLInputElement | null>(null);

  $effect(() => {
    if (appStore.quickSearchOpen) {
      query = '';
      selectedIndex = 0;
      queueMicrotask(() => inputEl?.focus());
    }
  });

  let results = $derived.by<ResultItem[]>(() => {
    const q = query.trim().toLowerCase();
    const norm = normalizeLogin(query);
    const items: ResultItem[] = [];
    const seen = new Set<string>();

    const matches = (login: string, display: string, game?: string) => {
      if (!q) return true;
      return (
        login.includes(q) ||
        display.toLowerCase().includes(q) ||
        (game?.toLowerCase().includes(q) ?? false)
      );
    };

    // 1. Live channels first
    for (const item of appStore.liveChannels) {
      if (!matches(item.login, item.display, item.info.game)) continue;
      seen.add(item.login);
      items.push({
        key: `live:${item.login}`,
        login: item.login,
        display: item.display,
        meta: item.info.game || 'En directo',
        live: true,
        viewers: item.info.viewers,
        source: 'live',
      });
    }

    // 2. Queue channels (offline)
    for (const ch of appStore.queue) {
      const login = ch.name.toLowerCase();
      if (seen.has(login) || !matches(login, ch.display)) continue;
      seen.add(login);
      items.push({
        key: `queue:${login}`,
        login,
        display: ch.display,
        meta: 'En cola · Offline',
        live: false,
        viewers: 0,
        source: 'queue',
      });
    }

    // 3. Favorites not already shown
    for (const fav of appStore.config.favorites) {
      const login = fav.toLowerCase();
      if (seen.has(login) || !matches(login, fav)) continue;
      seen.add(login);
      items.push({
        key: `fav:${login}`,
        login,
        display: fav,
        meta: 'Favorito',
        live: false,
        viewers: 0,
        source: 'favorite',
      });
    }

    // 4. Direct open / add arbitrary Twitch login
    if (norm && !seen.has(norm)) {
      items.push({
        key: `open:${norm}`,
        login: norm,
        display: `Abrir "${norm}"`,
        meta: 'Reproducir en reproductor integrado',
        live: false,
        viewers: 0,
        source: 'open',
      });
      items.push({
        key: `add:${norm}`,
        login: norm,
        display: `Añadir "${norm}" a la cola`,
        meta: 'Guardar en tu lista de canales',
        live: false,
        viewers: 0,
        source: 'add',
      });
    }

    return items.slice(0, 20);
  });

  $effect(() => {
    if (selectedIndex >= results.length) {
      selectedIndex = Math.max(0, results.length - 1);
    }
  });

  async function executeItem(item: ResultItem) {
    appStore.closeQuickSearch();
    if (item.source === 'add') {
      await appStore.addChannel(item.login);
      return;
    }
    await appStore.playEmbedded(item.login);
  }

  function openProfile(item: ResultItem, e: MouseEvent) {
    e.stopPropagation();
    appStore.closeQuickSearch();
    appStore.openChannel(item.login);
  }

  function handleKeyDown(e: KeyboardEvent) {
    if (e.key === 'ArrowDown') {
      e.preventDefault();
      if (results.length > 0) {
        selectedIndex = (selectedIndex + 1) % results.length;
      }
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      if (results.length > 0) {
        selectedIndex = (selectedIndex - 1 + results.length) % results.length;
      }
    } else if (e.key === 'Enter') {
      e.preventDefault();
      const target = results[selectedIndex];
      if (target) {
        void executeItem(target);
      } else {
        const norm = normalizeLogin(query);
        if (norm) {
          appStore.closeQuickSearch();
          void appStore.playEmbedded(norm);
        }
      }
    }
  }
</script>

<Modal
  open={appStore.quickSearchOpen}
  onclose={() => appStore.closeQuickSearch()}
  width="520px"
  hideHeader
>
  <div class="qs-wrap">
    <div class="qs-input-row">
      <Icon name="Search" size={16} strokeWidth={1.85} class="qs-search-icon" />
      <input
        bind:this={inputEl}
        bind:value={query}
        type="text"
        class="qs-input"
        placeholder="Buscar en antena, cola, favoritos o escribir canal..."
        autocomplete="off"
        spellcheck="false"
        onkeydown={handleKeyDown}
      />
      <kbd class="qs-esc mono">Esc</kbd>
    </div>

    <div class="qs-list" role="listbox" aria-label="Resultados rápidos">
      {#if results.length === 0}
        <div class="qs-empty">
          Escribe el nombre de un canal de Twitch para abrirlo o añadirlo.
        </div>
      {:else}
        {#each results as item, i (item.key)}
          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <div
            role="option"
            tabindex="-1"
            aria-selected={i === selectedIndex}
            class="qs-row {i === selectedIndex ? 'is-selected' : ''}"
            onmouseenter={() => (selectedIndex = i)}
            onclick={() => executeItem(item)}
          >
            <div class="qs-icon">
              {#if item.source === 'add'}
                <Icon name="Plus" size={14} strokeWidth={2} />
              {:else}
                <Icon name="Play" size={13} strokeWidth={2} />
              {/if}
            </div>
            <div class="qs-info">
              <div class="qs-name-line">
                <span class="qs-name truncate">{item.display}</span>
                {#if item.live}
                  <Badge variant="live" compact>LIVE</Badge>
                {/if}
              </div>
              <span class="qs-meta truncate">{item.meta}</span>
            </div>
            <div class="qs-right">
              {#if item.live}
                <span class="qs-viewers mono">{formatViewers(item.viewers)}</span>
              {/if}
              {#if item.source !== 'add' && item.source !== 'open'}
                <button
                  type="button"
                  class="qs-profile-btn"
                  title="Ver perfil de {item.login}"
                  onclick={(e) => openProfile(item, e)}
                >
                  <Icon name="User" size={13} strokeWidth={1.75} />
                </button>
              {/if}
            </div>
          </div>
        {/each}
      {/if}
    </div>

    <div class="qs-footer">
      <span class="qs-hint mono">↑↓ navegar</span>
      <span class="qs-hint mono">
        <Icon name="CornerDownLeft" size={11} strokeWidth={1.8} /> reproducir
      </span>
      <span class="qs-hint mono">Esc cerrar</span>
    </div>
  </div>
</Modal>

<style>
  .qs-wrap {
    display: flex;
    flex-direction: column;
    max-height: 70vh;
  }

  .qs-input-row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px 14px;
    border-bottom: 1px solid var(--border);
    color: var(--muted);
  }

  .qs-input {
    flex: 1;
    min-width: 0;
    background: transparent;
    border: none;
    outline: none;
    color: var(--text);
    font-size: 14px;
    font-weight: 500;
  }

  .qs-input:focus-visible {
    outline: none;
  }

  .qs-input::placeholder {
    color: var(--dim);
  }

  .qs-esc {
    font-size: 10px;
    padding: 2px 6px;
    border-radius: 4px;
    background-color: var(--surface-2);
    border: 1px solid var(--border);
    color: var(--dim);
    flex-shrink: 0;
  }

  .qs-list {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 6px;
  }

  .qs-empty {
    padding: 28px 16px;
    text-align: center;
    color: var(--muted);
    font-size: 12.5px;
  }

  .qs-row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 10px;
    border-radius: var(--radius-control);
    border: 1px solid transparent;
    cursor: pointer;
    transition: background-color var(--dur-fast) var(--ease-ui), border-color var(--dur-fast) var(--ease-ui);
  }

  .qs-row.is-selected {
    background-color: var(--surface-2);
    border-color: var(--border-2);
  }

  .qs-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 26px;
    height: 26px;
    border-radius: var(--radius-chip);
    background-color: var(--surface-3);
    color: var(--muted);
    flex-shrink: 0;
  }

  .qs-row.is-selected .qs-icon {
    background-color: var(--accent-weak);
    color: var(--blue);
  }

  .qs-info {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .qs-name-line {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .qs-name {
    font-size: 13px;
    font-weight: 600;
    color: var(--text);
  }

  .qs-meta {
    font-size: 11.5px;
    color: var(--muted);
  }

  .qs-right {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-shrink: 0;
  }

  .qs-viewers {
    font-size: 11px;
    color: var(--muted);
  }

  .qs-profile-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    border-radius: var(--radius-chip);
    border: 1px solid transparent;
    color: var(--dim);
    transition: background-color var(--dur-fast) var(--ease-ui), color var(--dur-fast) var(--ease-ui);
  }

  .qs-profile-btn:hover {
    background-color: var(--surface-3);
    border-color: var(--border);
    color: var(--text);
  }

  .qs-footer {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 8px 14px;
    border-top: 1px solid var(--border);
    background-color: var(--surface-2);
    color: var(--dim);
    font-size: 10.5px;
  }

  .qs-hint {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
</style>
