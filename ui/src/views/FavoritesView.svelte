<script lang="ts">
  import { Icon } from '../components/icons';
  import { appStore } from '../lib/store.svelte';
  import { chatStore } from '../lib/chatStore.svelte';
  import { formatViewers, resolveThumb } from '../lib/format';
  import IconButton from '../components/ui/IconButton.svelte';
  import SegmentedControl from '../components/ui/SegmentedControl.svelte';
  import Badge from '../components/ui/Badge.svelte';

  type FavFilter = 'all' | 'live' | 'offline';
  let filter = $state<FavFilter>('all');
  let query = $state('');

  let queueSet = $derived(new Set(appStore.queue.map((c) => c.name.toLowerCase())));

  let allItems = $derived.by(() => {
    const items = appStore.config.favorites.map((raw) => {
      const login = raw.toLowerCase();
      const qEntry = appStore.queue.find((c) => c.name.toLowerCase() === login);
      const info = appStore.live[login] ?? null;
      return {
        login,
        display: qEntry?.display || raw,
        info,
        isLive: Boolean(info?.live),
        inQueue: queueSet.has(login),
        avatar: appStore.avatars[login] ?? null,
      };
    });
    items.sort((a, b) => {
      if (a.isLive !== b.isLive) return a.isLive ? -1 : 1;
      if (a.isLive && b.isLive) return (b.info?.viewers ?? 0) - (a.info?.viewers ?? 0);
      return a.display.localeCompare(b.display);
    });
    return items;
  });

  let liveCount = $derived(allItems.filter((i) => i.isLive).length);
  let offlineCount = $derived(allItems.length - liveCount);

  let filterOptions = $derived([
    { value: 'all' as FavFilter, label: 'Todos', count: allItems.length },
    { value: 'live' as FavFilter, label: 'En vivo', count: liveCount },
    { value: 'offline' as FavFilter, label: 'Sin emisión', count: offlineCount },
  ]);

  let filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return allItems.filter((item) => {
      if (filter === 'live' && !item.isLive) return false;
      if (filter === 'offline' && item.isLive) return false;
      if (
        q &&
        !item.login.includes(q) &&
        !item.display.toLowerCase().includes(q) &&
        !(item.info?.game || '').toLowerCase().includes(q)
      ) {
        return false;
      }
      return true;
    });
  });

  function openChat(login: string) {
    if (!appStore.chatPanelOpen) appStore.toggleChatPanel();
    void chatStore.joinChannel(login);
  }

  function initialLetter(name: string): string {
    return (name.trim()[0] || '?').toUpperCase();
  }
</script>

<div class="fav-view">
  <header class="view-header">
    <div class="title-block">
      <h1>Favoritos</h1>
      <span class="summary mono">{allItems.length} canales · {liveCount} en vivo</span>
    </div>

    <div class="header-controls">
      <SegmentedControl
        options={filterOptions}
        value={filter}
        onchange={(v) => (filter = v)}
        size="sm"
        ariaLabel="Filtrar favoritos"
      />
      <div class="search-box">
        <Icon name="Search" size={13} strokeWidth={1.75} />
        <input
          type="search"
          class="sh-input search-input"
          placeholder="Buscar favorito..."
          bind:value={query}
          aria-label="Buscar en favoritos"
        />
      </div>
    </div>
  </header>

  {#if allItems.length === 0}
    <div class="empty-box">
      <p>No tienes canales favoritos todavía. Marca la estrella en cualquier canal para verlo aquí.</p>
    </div>
  {:else if filtered.length === 0}
    <div class="empty-box">
      <p>Ningún favorito coincide con el filtro actual.</p>
    </div>
  {:else}
    <div class="cards-grid">
      {#each filtered as item (item.login)}
        <article class="channel-card">
          <button
            type="button"
            class="card-thumb"
            onclick={() => appStore.playEmbedded(item.login)}
            aria-label="Reproducir {item.display}"
          >
            {#if item.isLive && item.info?.thumbnail_url}
              <img
                src={resolveThumb(item.info.thumbnail_url, 440, 248)}
                alt={item.display}
                loading="lazy"
              />
            {:else if item.avatar}
              <img src={item.avatar} alt={item.display} class="is-avatar" loading="lazy" />
            {:else}
              <span class="fallback">{initialLetter(item.display)}</span>
            {/if}
            <div class="badges-top">
              {#if item.isLive}
                <Badge variant="live" compact>En vivo</Badge>
              {:else}
                <Badge variant="neutral" compact>Offline</Badge>
              {/if}
            </div>
            {#if item.isLive && item.info}
              <span class="viewer-pill mono">{formatViewers(item.info.viewers)}</span>
            {/if}
          </button>

          <div class="card-body">
            <strong class="truncate">{item.display}</strong>
            <span class="sub truncate">
              {item.isLive ? item.info?.game || 'En directo' : 'Sin emisión'}
            </span>
          </div>

          <div class="card-actions">
            <IconButton
              size={28}
              title="Reproducir integrado"
              onclick={() => appStore.playEmbedded(item.login)}
            >
              <Icon name="Play" size={13} strokeWidth={1.75} />
            </IconButton>
            <IconButton
              size={28}
              title="Abrir en reproductor externo"
              onclick={() => appStore.playExternal(item.login)}
            >
              <Icon name="ExternalLink" size={13} strokeWidth={1.75} />
            </IconButton>
            {#if item.inQueue}
              <IconButton
                size={28}
                title="Quitar de la cola"
                onclick={() => appStore.removeChannel(item.login)}
              >
                <Icon name="Minus" size={13} strokeWidth={1.75} />
              </IconButton>
            {:else}
              <IconButton
                size={28}
                title="Añadir a la cola"
                onclick={() => appStore.addChannel(item.login, item.display)}
              >
                <Icon name="Plus" size={13} strokeWidth={1.75} />
              </IconButton>
            {/if}
            <IconButton size={28} title="Chat" onclick={() => openChat(item.login)}>
              <Icon name="MessageSquare" size={13} strokeWidth={1.75} />
            </IconButton>
            <IconButton
              size={28}
              title="Perfil del canal"
              onclick={() => appStore.openChannel(item.login)}
            >
              <Icon name="User" size={13} strokeWidth={1.75} />
            </IconButton>
            <IconButton
              size={28}
              active
              danger
              title="Quitar de favoritos"
              onclick={() => appStore.toggleFavorite(item.login)}
            >
              <Icon name="Star" size={13} strokeWidth={1.75} fill="currentColor" />
            </IconButton>
          </div>
        </article>
      {/each}
    </div>
  {/if}
</div>

<style>
  .fav-view {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .view-header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding-bottom: 10px;
    border-bottom: 1px solid var(--border);
  }

  .title-block {
    display: flex;
    align-items: baseline;
    gap: 10px;
  }

  .title-block h1 {
    font-size: 18px;
    font-weight: 700;
  }

  .summary {
    font-size: 12px;
    color: var(--muted);
  }

  .header-controls {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }

  .search-box {
    position: relative;
    display: flex;
    align-items: center;
    color: var(--dim);
  }

  .search-box :global(svg) {
    position: absolute;
    left: 9px;
    pointer-events: none;
  }

  .search-input {
    width: 190px;
    height: 28px;
    padding: 0 10px 0 28px;
  }

  .empty-box {
    padding: 36px 20px;
    text-align: center;
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
    background-color: var(--surface);
    color: var(--muted);
  }

  .cards-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(248px, 1fr));
    gap: 12px;
  }

  .channel-card {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
    background-color: var(--surface);
    overflow: hidden;
    transition: border-color var(--dur-hover) var(--ease-ui);
  }

  .channel-card:hover {
    border-color: var(--border-2);
  }

  .card-thumb {
    position: relative;
    aspect-ratio: 16 / 9;
    width: 100%;
    background-color: var(--bg);
    display: flex;
    align-items: center;
    justify-content: center;
    overflow: hidden;
  }

  .card-thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .card-thumb img.is-avatar {
    object-fit: contain;
    padding: 16px;
    opacity: 0.72;
  }

  .fallback {
    font-size: 26px;
    font-weight: 700;
    color: var(--dim);
  }

  .badges-top {
    position: absolute;
    top: 7px;
    left: 7px;
    display: flex;
    gap: 4px;
  }

  .viewer-pill {
    position: absolute;
    bottom: 7px;
    left: 7px;
    padding: 2px 6px;
    border-radius: 4px;
    background-color: rgba(12, 16, 24, 0.86);
    color: #f1f5f9;
    font-size: 11px;
    font-weight: 600;
  }

  .card-body {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 9px 10px 6px;
    font-size: 13px;
  }

  .sub {
    font-size: 11.5px;
    color: var(--muted);
  }

  .card-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px;
    padding: 6px 8px 8px;
    border-top: 1px solid var(--border);
  }
</style>
