<script lang="ts">
  import { Icon } from '../components/icons';
  import { appStore } from '../lib/store.svelte';
  import { chatStore } from '../lib/chatStore.svelte';
  import { ipc } from '../lib/ipc';
  import {
    formatBytes,
    formatDuration,
    formatRelativeDate,
    formatViewers,
    normalizeLogin,
    resolveThumb,
  } from '../lib/format';
  import type { ChannelProfileData, ClipInfo, VideoInfo } from '../lib/types';
  import Button from '../components/ui/Button.svelte';
  import IconButton from '../components/ui/IconButton.svelte';
  import SegmentedControl from '../components/ui/SegmentedControl.svelte';
  import Badge from '../components/ui/Badge.svelte';
  import Spinner from '../components/ui/Spinner.svelte';

  type SubTab = 'vods' | 'clips' | 'downloads';
  type VodFilter = 'all' | 'archive' | 'highlight' | 'upload';

  let pickerInput = $state('');
  let subTab = $state<SubTab>('vods');
  let vodFilter = $state<VodFilter>('all');

  let profile = $state<ChannelProfileData | null>(null);
  let profileLoading = $state(false);
  let profileError = $state<string | null>(null);

  let videos = $state<VideoInfo[]>([]);
  let videosCursor = $state<string | null>(null);
  let videosLoading = $state(false);

  let clips = $state<ClipInfo[]>([]);
  let clipsCursor = $state<string | null>(null);
  let clipsLoading = $state(false);
  let loadedForLogin = '';

  let subTabOptions = $derived([
    { value: 'vods' as SubTab, label: 'VODs', count: videos.length || null },
    { value: 'clips' as SubTab, label: 'Clips', count: clips.length || null },
    {
      value: 'downloads' as SubTab,
      label: 'Descargas',
      count: appStore.downloads.length || null,
    },
  ]);

  const vodFilterOptions: { value: VodFilter; label: string }[] = [
    { value: 'all', label: 'Todos' },
    { value: 'archive', label: 'Archivo' },
    { value: 'highlight', label: 'Destacados' },
    { value: 'upload', label: 'Subidas' },
  ];

  let filteredVideos = $derived(
    vodFilter === 'all' ? videos : videos.filter((v) => v.type === vodFilter)
  );

  let currentLogin = $derived(appStore.selectedChannel?.toLowerCase() ?? '');
  let isFav = $derived(currentLogin ? appStore.favoriteSet.has(currentLogin) : false);
  let inQueue = $derived(
    currentLogin
      ? appStore.queue.some((c) => c.name.toLowerCase() === currentLogin)
      : false
  );

  async function loadChannelData(login: string) {
    if (!login || !appStore.hasCreds) return;
    profileLoading = true;
    profileError = null;
    profile = null;
    videos = [];
    videosCursor = null;
    clips = [];
    clipsCursor = null;
    loadedForLogin = login;

    try {
      const data = await ipc.fetchChannelProfile(login);
      if (loadedForLogin !== login) return;
      profile = data;
      const userId = data.user.id;
      void loadVideos(userId, null, false);
      void loadClips(userId, null, false);
    } catch (err) {
      if (loadedForLogin !== login) return;
      profileError = err instanceof Error ? err.message : String(err);
    } finally {
      if (loadedForLogin === login) profileLoading = false;
    }
  }

  async function loadVideos(userId: string, cursor: string | null, append: boolean) {
    videosLoading = true;
    try {
      const page = await ipc.fetchChannelVideos(userId, 'time', cursor);
      if (profile?.user.id !== userId) return;
      videos = append ? [...videos, ...page.items] : page.items;
      videosCursor = page.cursor;
    } catch {
      // Soft fail
    } finally {
      videosLoading = false;
    }
  }

  async function loadClips(userId: string, cursor: string | null, append: boolean) {
    clipsLoading = true;
    try {
      const page = await ipc.fetchChannelClips(userId, 'month', cursor);
      if (profile?.user.id !== userId) return;
      clips = append ? [...clips, ...page.items] : page.items;
      clipsCursor = page.cursor;
    } catch {
      // Soft fail
    } finally {
      clipsLoading = false;
    }
  }

  function handlePickerSubmit(e: Event) {
    e.preventDefault();
    const login = normalizeLogin(pickerInput);
    if (!login) return;
    appStore.openChannel(login);
    pickerInput = '';
  }

  async function startDownload(
    channel: string,
    title: string,
    url: string,
    kind: 'vod' | 'clip'
  ) {
    try {
      await ipc.downloadStart(
        channel,
        title,
        url,
        kind,
        appStore.config.quality || 'best',
        appStore.defaultDownloadDir || null
      );
      appStore.showToast(`Descarga iniciada: ${title}`, 'success');
      subTab = 'downloads';
    } catch (err) {
      appStore.showToast(
        `No se pudo iniciar descarga: ${err instanceof Error ? err.message : String(err)}`,
        'error'
      );
    }
  }

  function openChat(login: string) {
    if (!appStore.chatPanelOpen) appStore.toggleChatPanel();
    void chatStore.joinChannel(login);
  }

  function formatDownloadStatus(status: import('../lib/types').DownloadStatusDto): string {
    switch (status.type) {
      case 'starting':
        return 'Iniciando';
      case 'downloading':
        return `Descargando ${formatBytes(status.bytes)}`;
      case 'remuxing':
        return 'Remuxando MP4';
      case 'done':
        return `Completado · ${formatBytes(status.bytes)}`;
      case 'failed':
        return `Error: ${status.error}`;
      case 'cancelled':
        return 'Cancelado';
    }
  }

  function downloadVariant(
    status: import('../lib/types').DownloadStatusDto
  ): 'mint' | 'amber' | 'live' | 'neutral' {
    switch (status.type) {
      case 'done':
        return 'mint';
      case 'starting':
      case 'downloading':
      case 'remuxing':
        return 'amber';
      case 'failed':
        return 'live';
      default:
        return 'neutral';
    }
  }

  $effect(() => {
    const login = appStore.selectedChannel?.toLowerCase() ?? '';
    if (login && login !== loadedForLogin && appStore.hasCreds) {
      void loadChannelData(login);
    }
  });
</script>

<div class="channel-view">
  {#if !appStore.selectedChannel}
    <div class="picker-panel">
      <h1>Perfil de canal</h1>
      <p class="picker-sub">Introduce un canal para ver su perfil, VODs, clips y descargas.</p>

      <form class="picker-form" onsubmit={handlePickerSubmit}>
        <div class="picker-input-wrap">
          <Icon name="Search" size={14} strokeWidth={1.75} />
          <input
            type="text"
            class="sh-input picker-input"
            placeholder="Nombre o URL de canal de Twitch"
            bind:value={pickerInput}
            aria-label="Seleccionar canal"
          />
        </div>
        <Button type="submit" variant="primary" size="md" disabled={!pickerInput.trim()}>
          Abrir canal
        </Button>
      </form>

      {#if appStore.liveChannels.length > 0 || appStore.queue.length > 0}
        <div class="quick-links">
          <h3>Accesos rápidos</h3>
          <div class="chip-row">
            {#each appStore.liveChannels.slice(0, 6) as item (item.login)}
              <Button variant="secondary" size="sm" onclick={() => appStore.openChannel(item.login)}>
                <span class="live-dot" aria-hidden="true"></span>
                {item.display}
              </Button>
            {/each}
            {#each appStore.queue.slice(0, 6) as ch (ch.name)}
              {#if !appStore.live[ch.name.toLowerCase()]?.live}
                <Button
                  variant="ghost"
                  size="sm"
                  onclick={() => appStore.openChannel(ch.name)}
                >
                  {ch.display}
                </Button>
              {/if}
            {/each}
          </div>
        </div>
      {/if}
    </div>
  {:else}
    {#if profileLoading}
      <div class="loading-box">
        <Spinner size={20} color="var(--accent)" label="Cargando perfil" />
        <span>Cargando perfil de {appStore.selectedChannel}...</span>
      </div>
    {:else if profileError}
      <div class="empty-box is-error">
        <p>{profileError}</p>
        <Button variant="secondary" size="sm" onclick={() => loadChannelData(currentLogin)}>
          Reintentar
        </Button>
      </div>
    {:else if !appStore.hasCreds}
      <div class="empty-box">
        <p>Configura tus credenciales de Twitch en Ajustes para consultar perfiles, VODs y clips.</p>
        <Button variant="primary" size="sm" onclick={() => appStore.setTab('settings')}>
          Ir a Ajustes
        </Button>
      </div>
    {:else if profile}
      <header class="profile-header">
        <div class="profile-left">
          <div class="avatar {profile.stream ? 'is-live' : ''}">
            <img src={profile.user.profile_image_url} alt={profile.user.display_name} />
          </div>
          <div class="profile-meta">
            <div class="name-row">
              <h1>{profile.user.display_name}</h1>
              {#if profile.user.broadcaster_type === 'partner'}
                <Badge variant="vod" compact>Partner</Badge>
              {:else if profile.user.broadcaster_type === 'affiliate'}
                <Badge variant="neutral" compact>Afiliado</Badge>
              {/if}
              {#if profile.stream}
                <Badge variant="live" compact>En vivo</Badge>
                <span class="mono live-viewers">
                  {formatViewers(profile.stream.viewer_count)} espectadores
                </span>
              {/if}
            </div>
            {#if profile.stream}
              <div class="stream-line truncate">
                <strong>{profile.stream.game_name}</strong>
                {#if profile.stream.title}
                  <span class="sep">·</span>
                  <span>{profile.stream.title}</span>
                {/if}
              </div>
            {/if}
            {#if profile.user.description}
              <p class="bio">{profile.user.description}</p>
            {/if}
          </div>
        </div>

        <div class="profile-actions">
          {#if profile.stream}
            <Button
              variant="primary"
              size="sm"
              onclick={() => appStore.playEmbedded(profile!.user.login)}
            >
              {#snippet icon()}<Icon name="Play" size={13} strokeWidth={1.75} />{/snippet}
              Ver en directo
            </Button>
          {/if}
          <Button
            variant="secondary"
            size="sm"
            active={inQueue}
            onclick={() => appStore.addChannel(profile!.user.login, profile!.user.display_name)}
          >
            {#snippet icon()}<Icon name="Plus" size={13} strokeWidth={1.75} />{/snippet}
            {inQueue ? 'En cola' : 'Añadir a cola'}
          </Button>
          <IconButton
            size={28}
            active={isFav}
            title={isFav ? 'Quitar de favoritos' : 'Añadir a favoritos'}
            onclick={() => appStore.toggleFavorite(profile!.user.login)}
          >
            <Icon name="Star" size={14} strokeWidth={1.75} fill={isFav ? 'currentColor' : 'none'} />
          </IconButton>
          <IconButton
            size={28}
            title="Abrir chat"
            onclick={() => openChat(profile!.user.login)}
          >
            <Icon name="MessageSquare" size={14} strokeWidth={1.75} />
          </IconButton>
          <IconButton
            size={28}
            title="Abrir en Twitch web"
            onclick={() =>
              void ipc
                .openExternal(`https://www.twitch.tv/${profile!.user.login}`)
                .catch(() => {})}
          >
            <Icon name="Globe" size={14} strokeWidth={1.75} />
          </IconButton>
        </div>
      </header>
    {/if}

    <div class="subtab-bar">
      <SegmentedControl
        options={subTabOptions}
        value={subTab}
        onchange={(v) => (subTab = v)}
        size="sm"
        ariaLabel="Secciones del canal"
      />

      {#if subTab === 'vods'}
        <SegmentedControl
          options={vodFilterOptions}
          value={vodFilter}
          onchange={(v) => (vodFilter = v)}
          size="sm"
          ariaLabel="Filtrar VODs"
        />
      {/if}
    </div>

    {#if subTab === 'vods'}
      {#if videosLoading && videos.length === 0}
        <div class="loading-box">
          <Spinner size={18} color="var(--accent)" label="Cargando VODs" />
          <span>Cargando VODs...</span>
        </div>
      {:else if filteredVideos.length === 0}
        <div class="empty-box">
          <p>No hay VODs disponibles para este filtro.</p>
        </div>
      {:else}
        <div class="media-grid">
          {#each filteredVideos as v (v.id)}
            <article class="media-card">
              <button
                type="button"
                class="media-thumb"
                onclick={() => appStore.playMediaEmbedded(v.url, v.title, true)}
                aria-label="Reproducir {v.title}"
              >
                <img
                  src={resolveThumb(v.thumbnail_url, 440, 248)}
                  alt={v.title}
                  loading="lazy"
                />
                <span class="pill-bl mono">{formatViewers(v.view_count)} vistas</span>
                <span class="pill-br mono">{v.duration}</span>
              </button>
              <div class="media-body">
                <strong class="media-title truncate" title={v.title}>{v.title}</strong>
                <span class="media-sub mono">{formatRelativeDate(v.published_at || v.created_at)}</span>
              </div>
              <div class="media-actions">
                <IconButton
                  size={28}
                  title="Reproducir integrado"
                  onclick={() => appStore.playMediaEmbedded(v.url, v.title, true)}
                >
                  <Icon name="Play" size={13} strokeWidth={1.75} />
                </IconButton>
                <IconButton
                  size={28}
                  title="Abrir en reproductor externo"
                  onclick={() => void ipc.playMediaExternal(v.url, v.title).catch(() => {})}
                >
                  <Icon name="ExternalLink" size={13} strokeWidth={1.75} />
                </IconButton>
                <IconButton
                  size={28}
                  title="Descargar VOD"
                  onclick={() => startDownload(v.user_login || currentLogin, v.title, v.url, 'vod')}
                >
                  <Icon name="Download" size={13} strokeWidth={1.75} />
                </IconButton>
              </div>
            </article>
          {/each}
        </div>
        {#if videosCursor && profile}
          <div class="more-row">
            <Button
              variant="secondary"
              size="sm"
              disabled={videosLoading}
              onclick={() => loadVideos(profile!.user.id, videosCursor, true)}
            >
              {videosLoading ? 'Cargando...' : 'Cargar más VODs'}
            </Button>
          </div>
        {/if}
      {/if}
    {:else if subTab === 'clips'}
      {#if clipsLoading && clips.length === 0}
        <div class="loading-box">
          <Spinner size={18} color="var(--accent)" label="Cargando clips" />
          <span>Cargando clips...</span>
        </div>
      {:else if clips.length === 0}
        <div class="empty-box">
          <p>No hay clips recientes para este canal.</p>
        </div>
      {:else}
        <div class="media-grid">
          {#each clips as c (c.id)}
            <article class="media-card">
              <button
                type="button"
                class="media-thumb"
                onclick={() => appStore.playMediaEmbedded(c.url, c.title, true)}
                aria-label="Reproducir clip {c.title}"
              >
                <img src={c.thumbnail_url} alt={c.title} loading="lazy" />
                <span class="pill-bl mono">{formatViewers(c.view_count)} vistas</span>
                <span class="pill-br mono">{formatDuration(c.duration)}</span>
              </button>
              <div class="media-body">
                <strong class="media-title truncate" title={c.title}>{c.title}</strong>
                <span class="media-sub truncate">
                  por {c.creator_name} · {formatRelativeDate(c.created_at)}
                </span>
              </div>
              <div class="media-actions">
                <IconButton
                  size={28}
                  title="Reproducir integrado"
                  onclick={() => appStore.playMediaEmbedded(c.url, c.title, true)}
                >
                  <Icon name="Play" size={13} strokeWidth={1.75} />
                </IconButton>
                <IconButton
                  size={28}
                  title="Abrir en reproductor externo"
                  onclick={() => void ipc.playMediaExternal(c.url, c.title).catch(() => {})}
                >
                  <Icon name="ExternalLink" size={13} strokeWidth={1.75} />
                </IconButton>
                <IconButton
                  size={28}
                  title="Descargar clip"
                  onclick={() => startDownload(currentLogin, c.title, c.url, 'clip')}
                >
                  <Icon name="Download" size={13} strokeWidth={1.75} />
                </IconButton>
              </div>
            </article>
          {/each}
        </div>
        {#if clipsCursor && profile}
          <div class="more-row">
            <Button
              variant="secondary"
              size="sm"
              disabled={clipsLoading}
              onclick={() => loadClips(profile!.user.id, clipsCursor, true)}
            >
              {clipsLoading ? 'Cargando...' : 'Cargar más clips'}
            </Button>
          </div>
        {/if}
      {/if}
    {:else}
      {#if appStore.downloads.length === 0}
        <div class="empty-box">
          <p>No hay descargas registradas todavía.</p>
        </div>
      {:else}
        <div class="downloads-list">
          {#each appStore.downloads as job (job.id)}
            <div class="dl-row">
              <div class="dl-main">
                <div class="dl-title-line">
                  <Badge variant={job.kind === 'vod' ? 'vod' : 'neutral'} compact>
                    {job.kind.toUpperCase()}
                  </Badge>
                  <strong class="truncate">{job.title}</strong>
                </div>
                <div class="dl-sub">
                  <span>{job.channel}</span>
                  <span class="sep">·</span>
                  <span class="mono">{job.quality}</span>
                  <span class="sep">·</span>
                  <Badge variant={downloadVariant(job.status)} compact>
                    {formatDownloadStatus(job.status)}
                  </Badge>
                </div>
              </div>

              <div class="dl-actions">
                {#if job.status.type === 'starting' || job.status.type === 'downloading' || job.status.type === 'remuxing'}
                  <Button
                    variant="danger"
                    size="sm"
                    onclick={() => void ipc.downloadCancel(job.id).catch(() => {})}
                  >
                    {#snippet icon()}<Icon name="X" size={13} strokeWidth={1.75} />{/snippet}
                    Cancelar
                  </Button>
                {:else if job.status.type === 'done'}
                  <Button
                    variant="secondary"
                    size="sm"
                    onclick={() => {
                      if (job.status.type === 'done') {
                        void ipc.revealPath(job.status.path).catch(() => {});
                      }
                    }}
                  >
                    {#snippet icon()}<Icon name="FolderOpen" size={13} strokeWidth={1.75} />{/snippet}
                    Mostrar en carpeta
                  </Button>
                {/if}
              </div>
            </div>
          {/each}
        </div>
      {/if}
    {/if}
  {/if}
</div>

<style>
  .channel-view {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  /* Picker when no channel selected */
  .picker-panel {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 24px;
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
    background-color: var(--surface);
  }

  .picker-panel h1 {
    font-size: 18px;
    font-weight: 700;
  }

  .picker-sub {
    font-size: 12.5px;
    color: var(--muted);
  }

  .picker-form {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    max-width: 480px;
  }

  .picker-input-wrap {
    position: relative;
    flex: 1;
    min-width: 220px;
    display: flex;
    align-items: center;
    color: var(--dim);
  }

  .picker-input-wrap :global(svg) {
    position: absolute;
    left: 10px;
    pointer-events: none;
  }

  .picker-input {
    width: 100%;
    height: 30px;
    padding: 0 10px 0 32px;
  }

  .quick-links {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding-top: 12px;
    border-top: 1px solid var(--border);
  }

  .quick-links h3 {
    font-size: 12.5px;
    font-weight: 700;
    color: var(--muted);
  }

  .chip-row {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .live-dot {
    display: inline-block;
    width: 6px;
    height: 6px;
    border-radius: 999px;
    background-color: var(--red);
  }

  /* Profile Header */
  .profile-header {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    justify-content: space-between;
    gap: 14px;
    padding: 14px;
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
    background-color: var(--surface);
  }

  .profile-left {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    flex: 1;
    min-width: 260px;
  }

  .avatar {
    width: 60px;
    height: 60px;
    border-radius: 999px;
    overflow: hidden;
    flex-shrink: 0;
    border: 2px solid var(--border);
    background-color: var(--surface-2);
  }

  .avatar.is-live {
    border-color: var(--red);
  }

  .avatar img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .profile-meta {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }

  .name-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }

  .name-row h1 {
    font-size: 18px;
    font-weight: 700;
  }

  .live-viewers {
    font-size: 12px;
    color: var(--red);
    font-weight: 600;
  }

  .stream-line {
    font-size: 12.5px;
    color: var(--text);
  }

  .sep {
    color: var(--dim);
    margin: 0 4px;
  }

  .bio {
    font-size: 12px;
    color: var(--muted);
    max-width: 68ch;
  }

  .profile-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }

  .subtab-bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding-bottom: 8px;
    border-bottom: 1px solid var(--border);
  }

  .empty-box,
  .loading-box {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    padding: 36px 20px;
    text-align: center;
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
    background-color: var(--surface);
    color: var(--muted);
  }

  .empty-box.is-error {
    color: var(--red);
    border-color: rgba(232, 69, 44, 0.35);
  }

  /* Media grid (VODs & Clips) */
  .media-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(248px, 1fr));
    gap: 12px;
  }

  .media-card {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
    background-color: var(--surface);
    overflow: hidden;
    transition: border-color var(--dur-hover) var(--ease-ui);
  }

  .media-card:hover {
    border-color: var(--border-2);
  }

  .media-thumb {
    position: relative;
    aspect-ratio: 16 / 9;
    width: 100%;
    background-color: var(--bg);
    overflow: hidden;
  }

  .media-thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .pill-bl,
  .pill-br {
    position: absolute;
    bottom: 6px;
    padding: 1px 5px;
    border-radius: 4px;
    background-color: rgba(12, 16, 24, 0.86);
    color: #f1f5f9;
    font-size: 10.5px;
    font-weight: 600;
  }

  .pill-bl {
    left: 6px;
  }

  .pill-br {
    right: 6px;
  }

  .media-body {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 8px 10px 6px;
  }

  .media-title {
    font-size: 12.5px;
    font-weight: 600;
    color: var(--text);
  }

  .media-sub {
    font-size: 11px;
    color: var(--dim);
  }

  .media-actions {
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

  /* Downloads list */
  .downloads-list {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
    background-color: var(--surface);
    overflow: hidden;
  }

  .dl-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 10px 12px;
    border-bottom: 1px solid var(--border);
  }

  .dl-row:last-child {
    border-bottom: none;
  }

  .dl-main {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
    flex: 1;
  }

  .dl-title-line {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
  }

  .dl-sub {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    font-size: 11.5px;
    color: var(--muted);
  }

  .dl-actions {
    display: flex;
    align-items: center;
    gap: 6px;
  }
</style>
