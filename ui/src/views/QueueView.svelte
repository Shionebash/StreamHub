<script lang="ts">
  import { Icon } from '../components/icons';
  import { appStore } from '../lib/store.svelte';
  import { chatStore } from '../lib/chatStore.svelte';
  import { ipc } from '../lib/ipc';
  import { formatViewers, resolveThumb } from '../lib/format';
  import type { ViewMode } from '../lib/types';
  import Button from '../components/ui/Button.svelte';
  import IconButton from '../components/ui/IconButton.svelte';
  import SegmentedControl from '../components/ui/SegmentedControl.svelte';
  import Badge from '../components/ui/Badge.svelte';

  let newChannel = $state('');
  let adding = $state(false);
  let miningBusy = $state(false);

  const viewOptions: { value: ViewMode; label: string }[] = [
    { value: 'list', label: 'Lista' },
    { value: 'grid', label: 'Cuadrícula' },
  ];

  let queueRows = $derived.by(() => {
    const activeLogin = appStore.player.active && !appStore.player.isVod
      ? appStore.player.channel.toLowerCase()
      : '';
    const rows = appStore.queue.map((ch) => {
      const login = ch.name.toLowerCase();
      const info = appStore.live[login] ?? null;
      return {
        ch,
        login,
        info,
        isLive: Boolean(info?.live),
        isPlaying: activeLogin === login,
        isExternal: appStore.externalSet.has(login),
        isFav: appStore.favoriteSet.has(login),
        avatar: appStore.avatars[login] ?? null,
      };
    });
    rows.sort((a, b) => {
      if (a.isPlaying !== b.isPlaying) return a.isPlaying ? -1 : 1;
      if (a.isLive !== b.isLive) return a.isLive ? -1 : 1;
      return (b.info?.viewers ?? 0) - (a.info?.viewers ?? 0);
    });
    return rows;
  });

  let liveInQueue = $derived(queueRows.filter((r) => r.isLive).length);
  let totalWatchTicks = $derived(
    Object.values(appStore.mining.watchTicks).reduce((acc, n) => acc + n, 0)
  );

  async function handleAddChannel(e: Event) {
    e.preventDefault();
    const raw = newChannel.trim();
    if (!raw || adding) return;
    adding = true;
    const ok = await appStore.addChannel(raw);
    adding = false;
    if (ok) newChannel = '';
  }

  async function handlePlayAll() {
    try {
      await ipc.playQueueAll();
      appStore.showToast('Iniciando reproducción de la cola', 'info');
    } catch (err) {
      appStore.showToast(
        `No se pudo reproducir la cola: ${err instanceof Error ? err.message : String(err)}`,
        'error'
      );
    }
  }

  async function handlePlayGrid() {
    try {
      await ipc.playQueueGrid();
      appStore.showToast('Abriendo cuadrícula', 'info');
    } catch (err) {
      appStore.showToast(
        `No se pudo abrir la cuadrícula: ${err instanceof Error ? err.message : String(err)}`,
        'error'
      );
    }
  }

  async function handleToggleMining() {
    if (miningBusy) return;
    miningBusy = true;
    try {
      if (appStore.mining.running) {
        await ipc.miningStop();
      } else {
        await ipc.miningStart();
      }
    } catch (err) {
      appStore.showToast(
        `Error en minería: ${err instanceof Error ? err.message : String(err)}`,
        'error'
      );
    } finally {
      miningBusy = false;
    }
  }

  function openChat(login: string) {
    if (!appStore.chatPanelOpen) appStore.toggleChatPanel();
    void chatStore.joinChannel(login);
  }

  function initialLetter(name: string): string {
    return (name.trim()[0] || '?').toUpperCase();
  }
</script>

<div class="queue-view">
  <header class="view-header">
    <div class="title-block">
      <h1>Cola</h1>
      <span class="summary mono">
        {appStore.queue.length} canales · {liveInQueue} en vivo
      </span>
    </div>

    <div class="header-actions">
      <Button
        variant="primary"
        size="sm"
        disabled={appStore.queue.length === 0}
        onclick={handlePlayAll}
      >
        {#snippet icon()}<Icon name="Play" size={13} strokeWidth={1.75} />{/snippet}
        Reproducir cola
      </Button>
      <Button
        variant="secondary"
        size="sm"
        disabled={appStore.queue.length === 0}
        onclick={handlePlayGrid}
      >
        {#snippet icon()}<Icon name="LayoutGrid" size={13} strokeWidth={1.75} />{/snippet}
        Cuadrícula
      </Button>
      <Button
        variant="secondary"
        size="sm"
        disabled={appStore.refreshingLive}
        onclick={() => appStore.refreshLive()}
      >
        {#snippet icon()}<Icon name="RefreshCw" size={13} strokeWidth={1.75} />{/snippet}
        Refrescar
      </Button>
      {#if appStore.activeExternalCount > 0}
        <Button variant="danger" size="sm" onclick={() => appStore.stopAllExternal()}>
          {#snippet icon()}<Icon name="Square" size={12} strokeWidth={1.75} />{/snippet}
          Detener todo
        </Button>
      {/if}
      <SegmentedControl
        options={viewOptions}
        value={appStore.config.view}
        onchange={(v) => appStore.updateConfig({ view: v })}
        size="sm"
        ariaLabel="Modo de vista de la cola"
      />
    </div>
  </header>

  <div class="toolbar-row">
    <form class="add-form" onsubmit={handleAddChannel}>
      <input
        type="text"
        class="sh-input add-input"
        placeholder="Añadir canal (nombre o URL de Twitch)"
        bind:value={newChannel}
        aria-label="Añadir canal a la cola"
      />
      <Button type="submit" variant="primary" size="sm" disabled={adding || !newChannel.trim()}>
        {#snippet icon()}<Icon name="Plus" size={13} strokeWidth={1.75} />{/snippet}
        Añadir
      </Button>
    </form>

    <div class="mining-strip">
      <div class="mining-info">
        <Icon name="Pickaxe" size={14} strokeWidth={1.75} />
        <span class="mining-label">Minería</span>
        {#if appStore.mining.running && appStore.mining.connected}
          <Badge variant="mint" compact>Conectada</Badge>
        {:else if appStore.mining.running}
          <Badge variant="amber" compact>Activa</Badge>
        {:else}
          <Badge variant="neutral" compact>Detenida</Badge>
        {/if}
        <span class="mining-stat mono" title="Ticks de visualización acumulados">
          {totalWatchTicks} ticks
        </span>
        {#if appStore.totalChests > 0}
          <Badge variant="amber" compact>
            <Icon name="Gift" size={11} strokeWidth={1.75} />
            {appStore.totalChests} cofres
          </Badge>
        {/if}
      </div>
      <Button
        variant={appStore.mining.running ? 'danger' : 'secondary'}
        size="sm"
        disabled={miningBusy}
        onclick={handleToggleMining}
      >
        {appStore.mining.running ? 'Detener' : 'Iniciar'}
      </Button>
    </div>
  </div>

  {#if queueRows.length === 0}
    <div class="empty-box">
      <p>Tu cola está vacía. Añade un canal arriba o usa el buscador rápido (<span class="mono">Ctrl+K</span>).</p>
    </div>
  {:else if appStore.config.view === 'list'}
    <div class="list-container">
      {#each queueRows as row (row.login)}
        <article class="list-row {row.isPlaying ? 'is-playing' : ''}">
          <button
            type="button"
            class="row-thumb"
            onclick={() => appStore.playEmbedded(row.login, row.ch.audio_only)}
            aria-label="Reproducir {row.ch.display}"
          >
            {#if row.isLive && row.info?.thumbnail_url}
              <img
                src={resolveThumb(row.info.thumbnail_url, 224, 126)}
                alt={row.ch.display}
                loading="lazy"
              />
            {:else if row.avatar}
              <img src={row.avatar} alt={row.ch.display} class="is-avatar" loading="lazy" />
            {:else}
              <span class="thumb-initial">{initialLetter(row.ch.display)}</span>
            {/if}
          </button>

          <div class="row-info">
            <div class="row-title-line">
              <strong class="truncate">{row.ch.display}</strong>
              {#if row.isLive}
                <Badge variant="live" compact>En vivo</Badge>
              {/if}
              {#if row.isPlaying || row.isExternal}
                <Badge variant="mint" compact>En reproducción</Badge>
              {/if}
              {#if row.ch.audio_only}
                <Badge variant="audio" compact>Solo audio</Badge>
              {/if}
            </div>
            <div class="row-sub truncate">
              {#if row.isLive && row.info}
                <span class="mono viewers">{formatViewers(row.info.viewers)}</span>
                <span class="sep">·</span>
                <span>{row.info.game || 'En directo'}</span>
                {#if row.info.title}
                  <span class="sep">·</span>
                  <span class="title-dim">{row.info.title}</span>
                {/if}
              {:else}
                <span class="title-dim">Sin emisión</span>
              {/if}
            </div>
          </div>

          <div class="row-actions">
            <IconButton
              size={28}
              title="Reproducir integrado"
              onclick={() => appStore.playEmbedded(row.login, row.ch.audio_only)}
            >
              <Icon name="Play" size={13} strokeWidth={1.75} />
            </IconButton>
            <IconButton
              size={28}
              title="Abrir en reproductor externo"
              onclick={() => appStore.playExternal(row.login, row.ch.audio_only)}
            >
              <Icon name="ExternalLink" size={13} strokeWidth={1.75} />
            </IconButton>
            {#if row.isPlaying || row.isExternal}
              <IconButton
                size={28}
                danger
                title="Detener"
                onclick={() => {
                  if (row.isPlaying) void appStore.stopEmbedded();
                  if (row.isExternal) void appStore.stopExternal(row.login);
                }}
              >
                <Icon name="Square" size={12} strokeWidth={1.75} />
              </IconButton>
            {/if}
            <IconButton
              size={28}
              active={row.ch.audio_only}
              title={row.ch.audio_only ? 'Desactivar solo audio' : 'Activar solo audio'}
              onclick={() => appStore.toggleAudio(row.login)}
            >
              <Icon name="Headphones" size={13} strokeWidth={1.75} />
            </IconButton>
            <IconButton
              size={28}
              active={row.isFav}
              title={row.isFav ? 'Quitar de favoritos' : 'Añadir a favoritos'}
              onclick={() => appStore.toggleFavorite(row.login)}
            >
              <Icon name="Star" size={13} strokeWidth={1.75} fill={row.isFav ? 'currentColor' : 'none'} />
            </IconButton>
            <IconButton size={28} title="Abrir chat" onclick={() => openChat(row.login)}>
              <Icon name="MessageSquare" size={13} strokeWidth={1.75} />
            </IconButton>
            <IconButton
              size={28}
              title="Perfil del canal"
              onclick={() => appStore.openChannel(row.login)}
            >
              <Icon name="User" size={13} strokeWidth={1.75} />
            </IconButton>
            {#if row.isExternal}
              <IconButton
                size={28}
                title="Ver registros"
                onclick={() => appStore.openLogs(row.login)}
              >
                <Icon name="FileText" size={13} strokeWidth={1.75} />
              </IconButton>
            {/if}
            <IconButton
              size={28}
              danger
              title="Quitar de la cola"
              onclick={() => appStore.removeChannel(row.login)}
            >
              <Icon name="Trash2" size={13} strokeWidth={1.75} />
            </IconButton>
          </div>
        </article>
      {/each}
    </div>
  {:else}
    <div class="grid-container">
      {#each queueRows as row (row.login)}
        <article class="grid-card {row.isPlaying ? 'is-playing' : ''}">
          <button
            type="button"
            class="card-thumb"
            onclick={() => appStore.playEmbedded(row.login, row.ch.audio_only)}
            aria-label="Reproducir {row.ch.display}"
          >
            {#if row.isLive && row.info?.thumbnail_url}
              <img
                src={resolveThumb(row.info.thumbnail_url, 440, 248)}
                alt={row.ch.display}
                loading="lazy"
              />
            {:else if row.avatar}
              <img src={row.avatar} alt={row.ch.display} class="is-avatar" loading="lazy" />
            {:else}
              <span class="thumb-initial lg">{initialLetter(row.ch.display)}</span>
            {/if}
            <div class="thumb-badges">
              {#if row.isLive}
                <Badge variant="live" compact>En vivo</Badge>
              {/if}
              {#if row.isPlaying || row.isExternal}
                <Badge variant="mint" compact>En reproducción</Badge>
              {/if}
              {#if row.ch.audio_only}
                <Badge variant="audio" compact>Solo audio</Badge>
              {/if}
            </div>
            {#if row.isLive && row.info}
              <span class="viewer-pill mono">{formatViewers(row.info.viewers)}</span>
            {/if}
          </button>

          <div class="card-body">
            <strong class="card-name truncate">{row.ch.display}</strong>
            <span class="card-sub truncate">
              {row.isLive ? row.info?.title || row.info?.game || 'En directo' : 'Sin emisión'}
            </span>
          </div>

          <div class="card-actions">
            <IconButton
              size={28}
              title="Reproducir integrado"
              onclick={() => appStore.playEmbedded(row.login, row.ch.audio_only)}
            >
              <Icon name="Play" size={13} strokeWidth={1.75} />
            </IconButton>
            <IconButton
              size={28}
              title="Abrir externo"
              onclick={() => appStore.playExternal(row.login, row.ch.audio_only)}
            >
              <Icon name="ExternalLink" size={13} strokeWidth={1.75} />
            </IconButton>
            {#if row.isPlaying || row.isExternal}
              <IconButton
                size={28}
                danger
                title="Detener"
                onclick={() => {
                  if (row.isPlaying) void appStore.stopEmbedded();
                  if (row.isExternal) void appStore.stopExternal(row.login);
                }}
              >
                <Icon name="Square" size={12} strokeWidth={1.75} />
              </IconButton>
            {/if}
            <IconButton
              size={28}
              active={row.ch.audio_only}
              title={row.ch.audio_only ? 'Desactivar solo audio' : 'Solo audio'}
              onclick={() => appStore.toggleAudio(row.login)}
            >
              <Icon name="Headphones" size={13} strokeWidth={1.75} />
            </IconButton>
            <IconButton
              size={28}
              active={row.isFav}
              title={row.isFav ? 'Quitar favorito' : 'Favorito'}
              onclick={() => appStore.toggleFavorite(row.login)}
            >
              <Icon name="Star" size={13} strokeWidth={1.75} fill={row.isFav ? 'currentColor' : 'none'} />
            </IconButton>
            <IconButton size={28} title="Chat" onclick={() => openChat(row.login)}>
              <Icon name="MessageSquare" size={13} strokeWidth={1.75} />
            </IconButton>
            <IconButton
              size={28}
              title="Perfil"
              onclick={() => appStore.openChannel(row.login)}
            >
              <Icon name="User" size={13} strokeWidth={1.75} />
            </IconButton>
            {#if row.isExternal}
              <IconButton size={28} title="Logs" onclick={() => appStore.openLogs(row.login)}>
                <Icon name="FileText" size={13} strokeWidth={1.75} />
              </IconButton>
            {/if}
            <IconButton
              size={28}
              danger
              title="Quitar"
              onclick={() => appStore.removeChannel(row.login)}
            >
              <Icon name="Trash2" size={13} strokeWidth={1.75} />
            </IconButton>
          </div>
        </article>
      {/each}
    </div>
  {/if}
</div>

<style>
  .queue-view {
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

  .header-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }

  .toolbar-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }

  .add-form {
    display: flex;
    align-items: center;
    gap: 6px;
    flex: 1 1 260px;
    max-width: 420px;
  }

  .add-input {
    flex: 1;
    min-width: 140px;
    height: 30px;
    padding: 0 10px;
  }

  .mining-strip {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 6px 10px;
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
    background-color: var(--surface);
  }

  .mining-info {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    color: var(--muted);
  }

  .mining-label {
    font-weight: 600;
    color: var(--text);
  }

  .mining-stat {
    font-size: 11.5px;
    color: var(--dim);
  }

  .empty-box {
    padding: 36px 20px;
    text-align: center;
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
    background-color: var(--surface);
    color: var(--muted);
  }

  /* List view */
  .list-container {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
    background-color: var(--surface);
    overflow: hidden;
  }

  .list-row {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 10px;
    border-bottom: 1px solid var(--border);
    transition: background-color var(--dur-hover) var(--ease-ui);
  }

  .list-row:last-child {
    border-bottom: none;
  }

  .list-row:hover {
    background-color: var(--surface-2);
  }

  .list-row.is-playing {
    background-color: var(--accent-weak);
  }

  .row-thumb {
    width: 96px;
    height: 54px;
    flex-shrink: 0;
    border-radius: var(--radius-chip);
    overflow: hidden;
    background-color: var(--bg);
    border: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .row-thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .row-thumb img.is-avatar {
    object-fit: contain;
    padding: 4px;
    opacity: 0.7;
  }

  .thumb-initial {
    font-size: 18px;
    font-weight: 700;
    color: var(--dim);
  }

  .thumb-initial.lg {
    font-size: 26px;
  }

  .row-info {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
    gap: 3px;
  }

  .row-title-line {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
    font-size: 13px;
    color: var(--text);
  }

  .row-sub {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    color: var(--muted);
  }

  .viewers {
    color: var(--red);
    font-weight: 600;
  }

  .sep {
    color: var(--dim);
  }

  .title-dim {
    color: var(--dim);
  }

  .row-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px;
    flex-shrink: 0;
  }

  /* Grid view */
  .grid-container {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
    gap: 12px;
  }

  .grid-card {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
    background-color: var(--surface);
    overflow: hidden;
    transition: border-color var(--dur-hover) var(--ease-ui);
  }

  .grid-card:hover {
    border-color: var(--border-2);
  }

  .grid-card.is-playing {
    border-color: var(--accent);
  }

  .card-thumb {
    position: relative;
    aspect-ratio: 16 / 9;
    width: 100%;
    background-color: var(--bg);
    overflow: hidden;
    display: flex;
    align-items: center;
    justify-content: center;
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

  .thumb-badges {
    position: absolute;
    top: 7px;
    left: 7px;
    display: flex;
    flex-wrap: wrap;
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
  }

  .card-name {
    font-size: 13px;
    font-weight: 700;
    color: var(--text);
  }

  .card-sub {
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
