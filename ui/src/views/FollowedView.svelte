<script lang="ts">
  import { onMount } from 'svelte';
  import { Icon } from '../components/icons';
  import { appStore } from '../lib/store.svelte';
  import { chatStore } from '../lib/chatStore.svelte';
  import { ipc } from '../lib/ipc';
  import { formatViewers, resolveThumb } from '../lib/format';
  import type { FollowedChannel } from '../lib/types';
  import Button from '../components/ui/Button.svelte';
  import IconButton from '../components/ui/IconButton.svelte';
  import SegmentedControl from '../components/ui/SegmentedControl.svelte';
  import Badge from '../components/ui/Badge.svelte';
  import Spinner from '../components/ui/Spinner.svelte';

  type FollowFilter = 'all' | 'live' | 'favorites' | 'offline';
  let filter = $state<FollowFilter>('all');
  let query = $state('');
  let channels = $state<FollowedChannel[]>([]);
  let loading = $state(false);
  let nextCursor = $state<string | null>(null);
  let error = $state<string | null>(null);

  let queueSet = $derived(new Set(appStore.queue.map((c) => c.name.toLowerCase())));

  let enriched = $derived.by(() => {
    const list = channels.map((fc) => {
      const login = fc.broadcaster_login.toLowerCase();
      const info = appStore.live[login] ?? null;
      return {
        fc,
        login,
        display: fc.broadcaster_name || fc.broadcaster_login,
        info,
        isLive: Boolean(info?.live),
        isFav: appStore.favoriteSet.has(login),
        inQueue: queueSet.has(login),
        avatar: appStore.avatars[login] ?? null,
      };
    });
    list.sort((a, b) => {
      if (a.isLive !== b.isLive) return a.isLive ? -1 : 1;
      if (a.isLive && b.isLive) return (b.info?.viewers ?? 0) - (a.info?.viewers ?? 0);
      return a.display.localeCompare(b.display);
    });
    return list;
  });

  let liveCount = $derived(enriched.filter((i) => i.isLive).length);
  let favCount = $derived(enriched.filter((i) => i.isFav).length);
  let offlineCount = $derived(enriched.length - liveCount);

  let filterOptions = $derived([
    { value: 'all' as FollowFilter, label: 'Todos', count: enriched.length },
    { value: 'live' as FollowFilter, label: 'En vivo', count: liveCount },
    { value: 'favorites' as FollowFilter, label: 'Favoritos', count: favCount },
    { value: 'offline' as FollowFilter, label: 'Sin emisión', count: offlineCount },
  ]);

  let filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return enriched.filter((item) => {
      if (filter === 'live' && !item.isLive) return false;
      if (filter === 'favorites' && !item.isFav) return false;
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

  async function loadFollowed(cursor: string | null = null, append = false) {
    if (!appStore.hasCreds || loading) return;
    loading = true;
    error = null;
    try {
      const page = await ipc.fetchFollowed(cursor);
      const merged = append ? [...channels, ...page.items] : page.items;
      const seen = new Set<string>();
      channels = merged.filter((item) => {
        const key = item.broadcaster_login.toLowerCase();
        if (seen.has(key)) return false;
        seen.add(key);
        return true;
      });
      nextCursor = page.cursor;
      void appStore.ensureAvatars(page.items.map((i) => i.broadcaster_login));
    } catch (err) {
      error = err instanceof Error ? err.message : String(err);
    } finally {
      loading = false;
    }
  }

  function openChat(login: string) {
    if (!appStore.chatPanelOpen) appStore.toggleChatPanel();
    void chatStore.joinChannel(login);
  }

  function initialLetter(name: string): string {
    return (name.trim()[0] || '?').toUpperCase();
  }

  onMount(() => {
    if (appStore.hasCreds) {
      void loadFollowed();
    }
  });
</script>

<div class="followed-view">
  <header class="view-header">
    <div class="title-block">
      <h1>Seguidos</h1>
      {#if appStore.hasCreds}
        <span class="summary mono">{enriched.length} canales · {liveCount} en vivo</span>
      {/if}
    </div>

    {#if appStore.hasCreds}
      <div class="header-controls">
        <SegmentedControl
          options={filterOptions}
          value={filter}
          onchange={(v) => (filter = v)}
          size="sm"
          ariaLabel="Filtrar canales seguidos"
        />
        <div class="search-box">
          <Icon name="Search" size={13} strokeWidth={1.75} />
          <input
            type="search"
            class="sh-input search-input"
            placeholder="Filtrar seguidos..."
            bind:value={query}
            aria-label="Filtrar canales seguidos"
          />
        </div>
        <Button
          variant="secondary"
          size="sm"
          disabled={loading}
          onclick={() => {
            void appStore.refreshLive();
            void loadFollowed();
          }}
        >
          {#snippet icon()}<Icon name="RefreshCw" size={13} strokeWidth={1.75} />{/snippet}
          Refrescar
        </Button>
      </div>
    {/if}
  </header>

  {#if !appStore.hasCreds}
    <div class="empty-box">
      <h2>Conecta tu cuenta de Twitch</h2>
      <p>Para ver los canales que sigues, configura tu Client ID y OAuth Token en Ajustes.</p>
      <Button variant="primary" size="sm" onclick={() => appStore.setTab('settings')}>
        {#snippet icon()}<Icon name="Settings" size={13} strokeWidth={1.75} />{/snippet}
        Ir a Ajustes
      </Button>
    </div>
  {:else if error}
    <div class="empty-box is-error">
      <p>{error}</p>
      <Button variant="secondary" size="sm" onclick={() => loadFollowed()}>Reintentar</Button>
    </div>
  {:else if loading && channels.length === 0}
    <div class="loading-box">
      <Spinner size={20} color="var(--accent)" label="Cargando canales seguidos" />
      <span>Cargando canales seguidos...</span>
    </div>
  {:else if filtered.length === 0}
    <div class="empty-box">
      <p>No hay canales para mostrar con el filtro actual.</p>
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

            <div class="hover-play" aria-hidden="true">
              <Icon name="Play" size={18} strokeWidth={1.75} fill="currentColor" />
            </div>

            <div class="badges-top">
              {#if item.isLive}
                <Badge variant="live" compact>En vivo</Badge>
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
              active={item.inQueue}
              title={item.inQueue ? 'En la cola' : 'Añadir a la cola'}
              onclick={() => appStore.addChannel(item.login, item.display)}
            >
              <Icon name="Plus" size={13} strokeWidth={1.75} />
            </IconButton>
            <IconButton
              size={28}
              active={item.isFav}
              title={item.isFav ? 'Quitar de favoritos' : 'Añadir a favoritos'}
              onclick={() => appStore.toggleFavorite(item.login)}
            >
              <Icon name="Star" size={13} strokeWidth={1.75} fill={item.isFav ? 'currentColor' : 'none'} />
            </IconButton>
            <IconButton
              size={28}
              title="Perfil del canal"
              onclick={() => appStore.openChannel(item.login)}
            >
              <Icon name="User" size={13} strokeWidth={1.75} />
            </IconButton>
            <IconButton size={28} title="Chat" onclick={() => openChat(item.login)}>
              <Icon name="MessageSquare" size={13} strokeWidth={1.75} />
            </IconButton>
          </div>
        </article>
      {/each}
    </div>

    {#if nextCursor}
      <div class="more-row">
        <Button
          variant="secondary"
          size="sm"
          disabled={loading}
          onclick={() => loadFollowed(nextCursor, true)}
        >
          {loading ? 'Cargando...' : 'Cargar más canales'}
        </Button>
      </div>
    {/if}
  {/if}
</div>

<style>
  .followed-view {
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
    width: 180px;
    height: 28px;
    padding: 0 10px 0 28px;
  }

  .empty-box,
  .loading-box {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    padding: 40px 20px;
    text-align: center;
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
    background-color: var(--surface);
    color: var(--muted);
  }

  .empty-box h2 {
    font-size: 15px;
    color: var(--text);
  }

  .empty-box.is-error {
    color: var(--red);
    border-color: rgba(232, 69, 44, 0.35);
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

  .hover-play {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background-color: rgba(12, 16, 24, 0.45);
    color: #fff;
    opacity: 0;
    transition: opacity var(--dur-hover) var(--ease-ui);
  }

  .card-thumb:hover .hover-play {
    opacity: 1;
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
    align-items: center;
    gap: 4px;
    padding: 6px 8px 8px;
    border-top: 1px solid var(--border);
  }

  .more-row {
    display: flex;
    justify-content: center;
    padding-top: 4px;
  }
</style>
