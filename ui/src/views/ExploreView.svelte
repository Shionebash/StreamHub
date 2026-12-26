<script lang="ts">
  import { onMount } from 'svelte';
  import { Icon } from '../components/icons';
  import { appStore } from '../lib/store.svelte';
  import { ipc } from '../lib/ipc';
  import { formatViewers, resolveThumb } from '../lib/format';
  import type { Game, SearchData, StreamInfo } from '../lib/types';
  import Button from '../components/ui/Button.svelte';
  import IconButton from '../components/ui/IconButton.svelte';
  import Badge from '../components/ui/Badge.svelte';
  import Spinner from '../components/ui/Spinner.svelte';

  let searchInput = $state('');
  let searching = $state(false);
  let loadingMoreCats = $state(false);
  let searchResult = $state<SearchData | null>(null);
  let searchError = $state<string | null>(null);

  // Top categories
  let games = $state<Game[]>([]);
  let gamesLoading = $state(false);
  let gamesError = $state<string | null>(null);
  let gamesCursor = $state<string | null>(null);

  // Category streams with Helix cursor stack pagination
  let activeGame = $state<{ id: string; name: string } | null>(null);
  let streams = $state<StreamInfo[]>([]);
  let streamsLoading = $state(false);
  let streamsError = $state<string | null>(null);
  let pageIndex = $state(0);
  // cursorStack[i] is the cursor passed to fetch page i (cursorStack[0] = null)
  let cursorStack = $state<(string | null)[]>([null]);
  let nextStreamCursor = $state<string | null>(null);

  let queueSet = $derived(new Set(appStore.queue.map((c) => c.name.toLowerCase())));

  async function loadGames(cursor: string | null = null, append = false) {
    if (!appStore.hasCreds || gamesLoading) return;
    gamesLoading = true;
    gamesError = null;
    try {
      const page = await ipc.fetchGames(cursor);
      games = append ? [...games, ...page.items] : page.items;
      gamesCursor = page.cursor;
    } catch (err) {
      gamesError = err instanceof Error ? err.message : String(err);
    } finally {
      gamesLoading = false;
    }
  }

  async function loadStreamsPage(gameId: string, cursor: string | null, index: number) {
    if (!appStore.hasCreds) return;
    streamsLoading = true;
    streamsError = null;
    try {
      const page = await ipc.fetchExploreStreams(gameId, cursor);
      streams = page.items;
      nextStreamCursor = page.cursor;
      pageIndex = index;
    } catch (err) {
      streamsError = err instanceof Error ? err.message : String(err);
    } finally {
      streamsLoading = false;
    }
  }

  function openGame(id: string, name: string) {
    activeGame = { id, name };
    cursorStack = [null];
    nextStreamCursor = null;
    pageIndex = 0;
    appStore.exploreGameFilter = { id, name };
    void loadStreamsPage(id, null, 0);
  }

  function closeGame() {
    activeGame = null;
    streams = [];
    cursorStack = [null];
    nextStreamCursor = null;
    pageIndex = 0;
    appStore.clearExploreGame();
  }

  function goPrevPage() {
    if (!activeGame || pageIndex <= 0 || streamsLoading) return;
    const target = pageIndex - 1;
    const cursor = cursorStack[target] ?? null;
    void loadStreamsPage(activeGame.id, cursor, target);
  }

  function goNextPage() {
    if (!activeGame || !nextStreamCursor || streamsLoading) return;
    const target = pageIndex + 1;
    const updatedStack = cursorStack.slice(0, target);
    updatedStack.push(nextStreamCursor);
    cursorStack = updatedStack;
    void loadStreamsPage(activeGame.id, nextStreamCursor, target);
  }

  async function handleSearch(e: Event) {
    e.preventDefault();
    const q = searchInput.trim();
    if (!q || !appStore.hasCreds || searching) return;
    searching = true;
    searchError = null;
    try {
      searchResult = await ipc.searchTwitch(q);
    } catch (err) {
      searchError = err instanceof Error ? err.message : String(err);
    } finally {
      searching = false;
    }
  }

  function clearSearch() {
    searchInput = '';
    searchResult = null;
    searchError = null;
  }

  async function handleMoreCategories() {
    if (!searchResult || !searchResult.categoriesCursor || loadingMoreCats) return;
    loadingMoreCats = true;
    try {
      const page = await ipc.searchMoreCategories(
        searchResult.query,
        searchResult.categoriesCursor
      );
      searchResult = {
        ...searchResult,
        categories: [...searchResult.categories, ...page.items],
        categoriesCursor: page.cursor,
      };
    } catch (err) {
      appStore.showToast(
        `Error al cargar más categorías: ${err instanceof Error ? err.message : String(err)}`,
        'error'
      );
    } finally {
      loadingMoreCats = false;
    }
  }

  // Sync external game filter triggered from elsewhere (e.g., TopBar or ChannelView)
  $effect(() => {
    const ext = appStore.exploreGameFilter;
    if (ext && (!activeGame || activeGame.id !== ext.id)) {
      activeGame = ext;
      cursorStack = [null];
      nextStreamCursor = null;
      pageIndex = 0;
      if (appStore.hasCreds) {
        void loadStreamsPage(ext.id, null, 0);
      }
    }
  });

  onMount(() => {
    if (appStore.hasCreds) {
      if (appStore.exploreGameFilter) {
        activeGame = appStore.exploreGameFilter;
        void loadStreamsPage(activeGame.id, null, 0);
      }
      void loadGames();
    }
  });
</script>

<div class="explore-view">
  <header class="view-header">
    <div class="title-block">
      {#if activeGame}
        <IconButton size={28} title="Volver a categorías" onclick={closeGame}>
          <Icon name="ArrowLeft" size={14} strokeWidth={1.75} />
        </IconButton>
        <h1>{activeGame.name}</h1>
      {:else}
        <h1>Explorar</h1>
      {/if}
    </div>

    {#if appStore.hasCreds}
      <form class="search-form" onsubmit={handleSearch}>
        <div class="search-wrap">
          <Icon name="Search" size={13} strokeWidth={1.75} />
          <input
            type="text"
            class="sh-input search-input"
            placeholder="Buscar canales o categorías..."
            bind:value={searchInput}
            aria-label="Buscar en Twitch"
          />
          {#if searchInput}
            <button
              type="button"
              class="clear-btn"
              onclick={clearSearch}
              aria-label="Limpiar búsqueda"
            >
              <Icon name="X" size={13} strokeWidth={1.75} />
            </button>
          {/if}
        </div>
        <Button type="submit" variant="primary" size="sm" disabled={searching || !searchInput.trim()}>
          {searching ? 'Buscando...' : 'Buscar'}
        </Button>
      </form>
    {/if}
  </header>

  {#if !appStore.hasCreds}
    <div class="empty-box">
      <h2>Conecta tu cuenta de Twitch</h2>
      <p>Explorar categorías y buscar directos requiere Client ID y OAuth Token.</p>
      <Button variant="primary" size="sm" onclick={() => appStore.setTab('settings')}>
        {#snippet icon()}<Icon name="Settings" size={13} strokeWidth={1.75} />{/snippet}
        Ir a Ajustes
      </Button>
    </div>
  {:else if searchResult}
    <section class="section">
      <div class="section-head">
        <h2>Resultados para "{searchResult.query}"</h2>
        <Button variant="ghost" size="sm" onclick={clearSearch}>Cerrar búsqueda</Button>
      </div>

      {#if searchError}
        <div class="error-strip">{searchError}</div>
      {/if}

      <div class="subsection">
        <h3>Canales <span class="count mono">{searchResult.channels.length}</span></h3>
        {#if searchResult.channels.length === 0}
          <p class="muted-note">No se encontraron canales.</p>
        {:else}
          <div class="streams-grid">
            {#each searchResult.channels as ch (ch.id)}
              <article class="stream-card">
                <button
                  type="button"
                  class="stream-thumb"
                  onclick={() => appStore.playEmbedded(ch.broadcaster_login)}
                  aria-label="Reproducir {ch.display_name}"
                >
                  {#if ch.thumbnail_url}
                    <img
                      src={resolveThumb(ch.thumbnail_url, 440, 248)}
                      alt={ch.display_name}
                      loading="lazy"
                    />
                  {/if}
                  <div class="thumb-badges">
                    {#if ch.is_live}
                      <Badge variant="live" compact>En vivo</Badge>
                    {/if}
                  </div>
                  {#if ch.is_live}
                    <span class="viewer-pill mono">{formatViewers(ch.viewer_count)}</span>
                  {/if}
                </button>
                <div class="stream-body">
                  <strong class="truncate">{ch.display_name}</strong>
                  <span class="sub truncate">{ch.game_name || ch.title || 'Twitch'}</span>
                </div>
                <div class="stream-actions">
                  <IconButton
                    size={28}
                    title="Reproducir integrado"
                    onclick={() => appStore.playEmbedded(ch.broadcaster_login)}
                  >
                    <Icon name="Play" size={13} strokeWidth={1.75} />
                  </IconButton>
                  <IconButton
                    size={28}
                    active={queueSet.has(ch.broadcaster_login.toLowerCase())}
                    title="Añadir a la cola"
                    onclick={() => appStore.addChannel(ch.broadcaster_login, ch.display_name)}
                  >
                    <Icon name="Plus" size={13} strokeWidth={1.75} />
                  </IconButton>
                  <IconButton
                    size={28}
                    title="Perfil del canal"
                    onclick={() => appStore.openChannel(ch.broadcaster_login)}
                  >
                    <Icon name="User" size={13} strokeWidth={1.75} />
                  </IconButton>
                </div>
              </article>
            {/each}
          </div>
        {/if}
      </div>

      <div class="subsection">
        <h3>Categorías <span class="count mono">{searchResult.categories.length}</span></h3>
        {#if searchResult.categories.length === 0}
          <p class="muted-note">No se encontraron categorías.</p>
        {:else}
          <div class="games-grid">
            {#each searchResult.categories as game (game.id)}
              <button
                type="button"
                class="game-card"
                onclick={() => {
                  clearSearch();
                  openGame(game.id, game.name);
                }}
              >
                <div class="game-art">
                  <img
                    src={resolveThumb(game.box_art_url, 285, 380)}
                    alt={game.name}
                    loading="lazy"
                  />
                </div>
                <span class="game-name truncate">{game.name}</span>
              </button>
            {/each}
          </div>
          {#if searchResult.categoriesCursor}
            <div class="more-row">
              <Button
                variant="secondary"
                size="sm"
                disabled={loadingMoreCats}
                onclick={handleMoreCategories}
              >
                {loadingMoreCats ? 'Cargando...' : 'Cargar más categorías'}
              </Button>
            </div>
          {/if}
        {/if}
      </div>
    </section>
  {:else if activeGame}
    <section class="section">
      <div class="section-head">
        <h2>Directos en {activeGame.name}</h2>
        <div class="pager">
          <Button
            variant="secondary"
            size="sm"
            disabled={pageIndex === 0 || streamsLoading}
            onclick={goPrevPage}
          >
            {#snippet icon()}<Icon name="ChevronLeft" size={13} strokeWidth={1.75} />{/snippet}
            Anterior
          </Button>
          <span class="page-num mono">Página {pageIndex + 1}</span>
          <Button
            variant="secondary"
            size="sm"
            disabled={!nextStreamCursor || streamsLoading}
            onclick={goNextPage}
          >
            Siguiente
            {#snippet icon()}<Icon name="ChevronRight" size={13} strokeWidth={1.75} />{/snippet}
          </Button>
        </div>
      </div>

      {#if streamsError}
        <div class="error-strip">{streamsError}</div>
      {:else if streamsLoading}
        <div class="loading-box">
          <Spinner size={20} color="var(--accent)" label="Cargando directos" />
          <span>Cargando directos...</span>
        </div>
      {:else if streams.length === 0}
        <div class="empty-box">
          <p>No hay directos activos en esta categoría.</p>
        </div>
      {:else}
        <div class="streams-grid">
          {#each streams as s (s.user_id + '-' + s.user_login)}
            <article class="stream-card">
              <button
                type="button"
                class="stream-thumb"
                onclick={() => appStore.playEmbedded(s.user_login)}
                aria-label="Reproducir {s.user_name}"
              >
                <img
                  src={resolveThumb(s.thumbnail_url, 440, 248)}
                  alt={s.user_name}
                  loading="lazy"
                />
                <div class="thumb-badges">
                  <Badge variant="live" compact>En vivo</Badge>
                </div>
                <span class="viewer-pill mono">{formatViewers(s.viewer_count)}</span>
              </button>
              <div class="stream-body">
                <strong class="truncate">{s.user_name}</strong>
                <span class="sub truncate" title={s.title}>{s.title || s.game_name}</span>
              </div>
              <div class="stream-actions">
                <IconButton
                  size={28}
                  title="Reproducir integrado"
                  onclick={() => appStore.playEmbedded(s.user_login)}
                >
                  <Icon name="Play" size={13} strokeWidth={1.75} />
                </IconButton>
                <IconButton
                  size={28}
                  active={queueSet.has(s.user_login.toLowerCase())}
                  title="Añadir a la cola"
                  onclick={() => appStore.addChannel(s.user_login, s.user_name)}
                >
                  <Icon name="Plus" size={13} strokeWidth={1.75} />
                </IconButton>
                <IconButton
                  size={28}
                  title="Perfil del canal"
                  onclick={() => appStore.openChannel(s.user_login)}
                >
                  <Icon name="User" size={13} strokeWidth={1.75} />
                </IconButton>
              </div>
            </article>
          {/each}
        </div>
      {/if}
    </section>
  {:else}
    <section class="section">
      <div class="section-head">
        <h2>Categorías principales</h2>
      </div>

      {#if gamesError}
        <div class="error-strip">{gamesError}</div>
      {:else if gamesLoading && games.length === 0}
        <div class="loading-box">
          <Spinner size={20} color="var(--accent)" label="Cargando categorías" />
          <span>Cargando categorías...</span>
        </div>
      {:else}
        <div class="games-grid">
          {#each games as game (game.id)}
            <button
              type="button"
              class="game-card"
              onclick={() => openGame(game.id, game.name)}
            >
              <div class="game-art">
                <img
                  src={resolveThumb(game.box_art_url, 285, 380)}
                  alt={game.name}
                  loading="lazy"
                />
              </div>
              <span class="game-name truncate">{game.name}</span>
            </button>
          {/each}
        </div>
        {#if gamesCursor}
          <div class="more-row">
            <Button
              variant="secondary"
              size="sm"
              disabled={gamesLoading}
              onclick={() => loadGames(gamesCursor, true)}
            >
              {gamesLoading ? 'Cargando...' : 'Cargar más categorías'}
            </Button>
          </div>
        {/if}
      {/if}
    </section>
  {/if}
</div>

<style>
  .explore-view {
    display: flex;
    flex-direction: column;
    gap: 14px;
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
    align-items: center;
    gap: 8px;
  }

  .title-block h1 {
    font-size: 18px;
    font-weight: 700;
  }

  .search-form {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .search-wrap {
    position: relative;
    display: flex;
    align-items: center;
    color: var(--dim);
  }

  .search-wrap :global(svg) {
    position: absolute;
    left: 9px;
    pointer-events: none;
  }

  .search-input {
    width: 240px;
    height: 28px;
    padding: 0 28px 0 28px;
  }

  .clear-btn {
    position: absolute;
    right: 6px;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--dim);
    padding: 2px;
  }

  .clear-btn:hover {
    color: var(--text);
  }

  .section {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .subsection {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .subsection h3 {
    font-size: 13px;
    font-weight: 700;
    color: var(--text);
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .count {
    font-size: 11px;
    color: var(--dim);
    font-weight: 500;
  }

  .section-head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .section-head h2 {
    font-size: 14px;
    font-weight: 700;
    color: var(--text);
  }

  .pager {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .page-num {
    font-size: 11.5px;
    color: var(--muted);
    padding: 0 4px;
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

  .error-strip {
    padding: 10px 12px;
    border: 1px solid rgba(232, 69, 44, 0.35);
    border-radius: var(--radius-control);
    background-color: var(--red-weak);
    color: var(--red);
    font-size: 12px;
  }

  .muted-note {
    font-size: 12px;
    color: var(--dim);
  }

  .games-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(140px, 1fr));
    gap: 10px;
  }

  .game-card {
    display: flex;
    flex-direction: column;
    text-align: left;
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
    background-color: var(--surface);
    overflow: hidden;
    transition: border-color var(--dur-hover) var(--ease-ui);
  }

  .game-card:hover {
    border-color: var(--accent);
  }

  .game-art {
    aspect-ratio: 3 / 4;
    width: 100%;
    background-color: var(--surface-2);
    overflow: hidden;
  }

  .game-art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .game-name {
    padding: 7px 8px;
    font-size: 12px;
    font-weight: 600;
    color: var(--text);
  }

  .streams-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(248px, 1fr));
    gap: 12px;
  }

  .stream-card {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
    background-color: var(--surface);
    overflow: hidden;
    transition: border-color var(--dur-hover) var(--ease-ui);
  }

  .stream-card:hover {
    border-color: var(--border-2);
  }

  .stream-thumb {
    position: relative;
    aspect-ratio: 16 / 9;
    width: 100%;
    background-color: var(--bg);
    overflow: hidden;
  }

  .stream-thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .thumb-badges {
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

  .stream-body {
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

  .stream-actions {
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
