<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { Icon } from '../components/icons';
  import { appStore } from '../lib/store.svelte';
  import { chatStore } from '../lib/chatStore.svelte';
  import { ipc } from '../lib/ipc';
  import {
    formatDuration,
    formatUptime,
    formatViewers,
    resolveThumb,
  } from '../lib/format';
  import Button from '../components/ui/Button.svelte';
  import IconButton from '../components/ui/IconButton.svelte';
  import Badge from '../components/ui/Badge.svelte';

  const QUALITIES = ['best', '1080p60', '720p60', '720p', '480p', '360p', 'worst'];

  let slotEl = $state<HTMLDivElement | null>(null);
  let lastBoundsKey = '';
  let rafId = 0;

  // Live uptime tick (1s)
  let nowMs = $state(Date.now());

  // Fullscreen transport auto-hide
  let controlsVisible = $state(true);
  let hideTimer: ReturnType<typeof setTimeout> | null = null;

  // VOD seek drag state
  let isSeeking = $state(false);
  let seekDraft = $state(0);

  // Derived player metadata
  let activeLogin = $derived(appStore.player.channel.toLowerCase());
  let activeLive = $derived(activeLogin ? appStore.live[activeLogin] ?? null : null);
  let activeQueueEntry = $derived(
    activeLogin
      ? appStore.queue.find((c) => c.name.toLowerCase() === activeLogin) ?? null
      : null
  );
  let activeDisplay = $derived(
    appStore.player.isVod
      ? appStore.player.title || appStore.player.channel || 'VOD'
      : activeQueueEntry?.display || appStore.player.channel
  );
  let activeAvatar = $derived(activeLogin ? appStore.avatars[activeLogin] ?? null : null);
  let isFavorite = $derived(activeLogin ? appStore.favoriteSet.has(activeLogin) : false);
  let isLiveNow = $derived(!appStore.player.isVod && Boolean(activeLive?.live));
  let phaseVariant = $derived.by<'live' | 'vod' | 'amber' | 'neutral'>(() => {
    if (appStore.player.phase === 'error') return 'live';
    if (appStore.player.phase === 'playing') return appStore.player.isVod ? 'vod' : 'live';
    if (
      appStore.player.phase === 'buffering' ||
      appStore.player.phase === 'loading' ||
      appStore.player.phase === 'resolving'
    ) {
      return 'amber';
    }
    return 'neutral';
  });
  let phaseText = $derived.by(() => {
    if (appStore.player.error) return appStore.player.error;
    if (appStore.player.phaseLabel) return appStore.player.phaseLabel;
    switch (appStore.player.phase) {
      case 'resolving':
        return 'Resolviendo...';
      case 'loading':
        return 'Cargando...';
      case 'buffering':
        return 'Buffering...';
      case 'playing':
        return appStore.player.isVod ? 'Reproduciendo' : 'En directo';
      case 'paused':
        return 'Pausado';
      case 'ended':
        return 'Finalizado';
      case 'error':
        return 'Error';
      default:
        return 'Inactivo';
    }
  });
  let uptimeText = $derived(
    appStore.player.active && !appStore.player.isVod && appStore.player.startedAtMs
      ? formatUptime(appStore.player.startedAtMs, nowMs)
      : ''
  );

  // Horizontal quick queue sorted live-first
  let quickQueue = $derived.by(() => {
    const items = appStore.queue.map((ch) => {
      const login = ch.name.toLowerCase();
      const info = appStore.live[login] ?? null;
      return {
        ch,
        login,
        info,
        isLive: Boolean(info?.live),
        isPlaying: appStore.player.active && !appStore.player.isVod && activeLogin === login,
        avatar: appStore.avatars[login] ?? null,
      };
    });
    items.sort((a, b) => {
      if (a.isPlaying !== b.isPlaying) return a.isPlaying ? -1 : 1;
      if (a.isLive !== b.isLive) return a.isLive ? -1 : 1;
      return (b.info?.viewers ?? 0) - (a.info?.viewers ?? 0);
    });
    return items;
  });

  function scheduleBoundsSync() {
    if (rafId) cancelAnimationFrame(rafId);
    rafId = requestAnimationFrame(() => {
      rafId = 0;
      pushBounds();
    });
  }

  function pushBounds() {
    const el = slotEl;
    const dpr = window.devicePixelRatio || 1;
    let x = 0;
    let y = 0;
    let w = 0;
    let h = 0;

    if (el) {
      const rect = el.getBoundingClientRect();
      const stageRect = el.closest('.central-stage')?.getBoundingClientRect() ?? rect;
      const left = Math.max(rect.left, stageRect.left);
      const top = Math.max(rect.top, stageRect.top);
      const right = Math.min(rect.right, stageRect.right);
      const bottom = Math.min(rect.bottom, stageRect.bottom);
      x = Math.round(left * dpr);
      y = Math.round(top * dpr);
      w = Math.max(0, Math.round(right * dpr) - x);
      h = Math.max(0, Math.round(bottom * dpr) - y);
    }

    const visible =
      appStore.activeTab === 'player' &&
      !appStore.anyModalOpen &&
      appStore.player.active &&
      !appStore.player.audioOnly &&
      appStore.player.phase !== 'error' &&
      appStore.player.phase !== 'ended' &&
      w > 1 &&
      h > 1;

    const key = visible
      ? `${appStore.player.channel}|${appStore.player.isVod ? 1 : 0}|${x},${y},${w},${h},1`
      : '0,0,0,0,0';
    if (key === lastBoundsKey) return;
    lastBoundsKey = key;

    if (visible) {
      void ipc.embeddedSetBounds(x, y, w, h, true).catch(() => {});
    } else {
      void ipc.embeddedSetBounds(0, 0, 0, 0, false).catch(() => {});
    }
  }

  function resetFullscreenHideTimer() {
    controlsVisible = true;
    if (hideTimer) clearTimeout(hideTimer);
    if (!appStore.isFullscreen) return;
    hideTimer = setTimeout(() => {
      if (appStore.isFullscreen) {
        controlsVisible = false;
        scheduleBoundsSync();
      }
    }, 2500);
  }

  function handlePointerActivity() {
    if (!appStore.isFullscreen) return;
    const wasHidden = !controlsVisible;
    resetFullscreenHideTimer();
    if (wasHidden) scheduleBoundsSync();
  }

  function handleTogglePause() {
    if (!appStore.player.active) return;
    void ipc.embeddedTogglePause().catch(() => {});
  }

  function handleToggleMute() {
    if (!appStore.player.active) return;
    void ipc.embeddedToggleMute().catch(() => {});
  }

  function handleVolumeInput(e: Event) {
    const val = Number((e.currentTarget as HTMLInputElement).value);
    appStore.updateConfig({ embedded_volume: val, embedded_muted: val === 0 });
    void ipc.embeddedSetVolume(val).catch(() => {});
  }

  function handleQualityChange(e: Event) {
    const q = (e.currentTarget as HTMLSelectElement).value;
    appStore.updateConfig({ quality: q });
    if (appStore.player.active) {
      void ipc.embeddedSetQuality(q).catch(() => {});
    }
  }

  function handleToggleAudioOnly() {
    if (!appStore.player.active) return;
    const next = !appStore.player.audioOnly;
    void ipc.embeddedSetAudioOnly(next).catch(() => {});
  }

  function handleOpenExternal() {
    if (!appStore.player.active) return;
    void ipc.embeddedOpenExternal().catch(() => {});
  }

  function handleSeekInput(e: Event) {
    isSeeking = true;
    seekDraft = Number((e.currentTarget as HTMLInputElement).value);
  }

  function handleSeekCommit(e: Event) {
    const val = Number((e.currentTarget as HTMLInputElement).value);
    isSeeking = false;
    void ipc.embeddedSeek(val, false).catch(() => {});
  }

  function openActiveChat() {
    if (!activeLogin || appStore.player.isVod) return;
    if (!appStore.chatPanelOpen) appStore.toggleChatPanel();
    void chatStore.joinChannel(activeLogin);
  }

  function initialLetter(name: string): string {
    return (name.trim()[0] || '?').toUpperCase();
  }

  // React to every layout/visibility input that can move or hide the native HWND slot
  $effect(() => {
    void appStore.activeTab;
    void appStore.anyModalOpen;
    void appStore.player.active;
    void appStore.player.channel;
    void appStore.player.isVod;
    void appStore.player.title;
    void appStore.player.audioOnly;
    void appStore.player.phase;
    void appStore.isFullscreen;
    void appStore.chatPanelOpen;
    void appStore.config.sidebar_collapsed;
    void appStore.config.sidebar_width;
    void appStore.config.chat_width;
    void appStore.player.duration;
    void controlsVisible;
    scheduleBoundsSync();
  });

  // Manage fullscreen auto-hide lifecycle
  $effect(() => {
    if (appStore.isFullscreen) {
      resetFullscreenHideTimer();
    } else {
      controlsVisible = true;
      if (hideTimer) {
        clearTimeout(hideTimer);
        hideTimer = null;
      }
    }
  });

  // ResizeObserver on slotEl
  $effect(() => {
    const el = slotEl;
    if (!el) return;
    const ro = new ResizeObserver(() => scheduleBoundsSync());
    ro.observe(el);
    scheduleBoundsSync();
    return () => ro.disconnect();
  });

  onMount(() => {
    const onResize = () => scheduleBoundsSync();
    const onScroll = () => scheduleBoundsSync();
    window.addEventListener('resize', onResize);
    window.addEventListener('scroll', onScroll, { passive: true, capture: true });

    let dprMql: MediaQueryList | null = null;
    const watchDpr = () => {
      if (dprMql) dprMql.removeEventListener('change', onDprChange);
      dprMql = window.matchMedia(`(resolution: ${window.devicePixelRatio || 1}dppx)`);
      dprMql.addEventListener('change', onDprChange);
    };
    const onDprChange = () => {
      watchDpr();
      scheduleBoundsSync();
    };
    watchDpr();

    const tick = setInterval(() => {
      if (appStore.player.active && !appStore.player.isVod) {
        nowMs = Date.now();
      }
    }, 1000);

    scheduleBoundsSync();

    return () => {
      window.removeEventListener('resize', onResize);
      window.removeEventListener('scroll', onScroll, { capture: true });
      if (dprMql) dprMql.removeEventListener('change', onDprChange);
      clearInterval(tick);
    };
  });

  onDestroy(() => {
    if (rafId) cancelAnimationFrame(rafId);
    if (hideTimer) clearTimeout(hideTimer);
    lastBoundsKey = '0,0,0,0,0';
    void ipc.embeddedSetBounds(0, 0, 0, 0, false).catch(() => {});
  });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="player-view {appStore.isFullscreen ? 'is-fullscreen' : ''}"
  onmousemove={handlePointerActivity}
>
  <!-- Stage hosting the 16:9 native libmpv Win32 HWND slot -->
  <div class="stage-box">
    <div class="video-slot" bind:this={slotEl}>
      {#if !appStore.player.active}
        <div class="empty-stage">
          <div class="empty-head">
            <div class="empty-icon">
              <Icon name="Radio" size={20} strokeWidth={1.75} />
            </div>
            <div>
              <h2>Sin emisión activa</h2>
              <p>Selecciona un directo o abre el buscador rápido para comenzar a reproducir.</p>
            </div>
          </div>

          <div class="empty-actions">
            <Button variant="primary" onclick={() => appStore.openQuickSearch()}>
              {#snippet icon()}<Icon name="Search" size={14} strokeWidth={1.75} />{/snippet}
              Buscar canal (Ctrl+K)
            </Button>
            <Button variant="secondary" onclick={() => appStore.setTab('queue')}>
              Ir a la cola
            </Button>
          </div>

          {#if appStore.liveChannels.length > 0}
            <div class="quick-picks">
              <div class="quick-picks-title">En vivo ahora</div>
              <div class="quick-picks-grid">
                {#each appStore.liveChannels.slice(0, 6) as item (item.login)}
                  <button
                    type="button"
                    class="pick-card"
                    onclick={() => appStore.playEmbedded(item.login, item.audioOnly)}
                  >
                    <div class="pick-thumb">
                      {#if item.info.thumbnail_url}
                        <img
                          src={resolveThumb(item.info.thumbnail_url, 320, 180)}
                          alt={item.display}
                          loading="lazy"
                        />
                      {:else}
                        <div class="pick-fallback">{initialLetter(item.display)}</div>
                      {/if}
                      <span class="pick-live mono">{formatViewers(item.info.viewers)}</span>
                    </div>
                    <div class="pick-meta">
                      <span class="pick-name truncate">{item.display}</span>
                      <span class="pick-game truncate">{item.info.game || 'En directo'}</span>
                    </div>
                  </button>
                {/each}
              </div>
            </div>
          {/if}
        </div>
      {:else if appStore.player.phase === 'error'}
        <div class="state-stage">
          <div class="state-icon is-error">
            <Icon name="CircleAlert" size={22} strokeWidth={1.75} />
          </div>
          <div class="state-copy">
            <h2>Error al reproducir</h2>
            <p class="state-detail">{appStore.player.error || 'No se pudo iniciar la reproducción.'}</p>
          </div>
          <div class="state-actions">
            <Button
              variant="primary"
              size="sm"
              onclick={() => {
                if (!appStore.player.isVod && activeLogin) {
                  void appStore.playEmbedded(activeLogin, appStore.player.audioOnly);
                } else {
                  void appStore.stopEmbedded();
                }
              }}
            >
              {#snippet icon()}<Icon name="RefreshCw" size={13} strokeWidth={1.75} />{/snippet}
              {!appStore.player.isVod && activeLogin ? 'Reintentar' : 'Cerrar'}
            </Button>
            <Button variant="secondary" size="sm" onclick={() => appStore.setTab('settings')}>
              {#snippet icon()}<Icon name="Settings" size={13} strokeWidth={1.75} />{/snippet}
              Abrir Ajustes
            </Button>
          </div>
        </div>
      {:else if appStore.player.phase === 'ended'}
        <div class="state-stage">
          <div class="state-icon">
            <Icon name="Radio" size={22} strokeWidth={1.75} />
          </div>
          <div class="state-copy">
            <h2>{appStore.player.isVod ? 'Reproducción finalizada' : 'El canal está sin emisión'}</h2>
            <p class="state-detail">
              {appStore.player.isVod
                ? 'El video ha terminado.'
                : `${activeDisplay} no está transmitiendo en este momento.`}
            </p>
          </div>
          <div class="state-actions">
            <Button
              variant="primary"
              size="sm"
              onclick={() => {
                if (!appStore.player.isVod && activeLogin) {
                  void appStore.playEmbedded(activeLogin, appStore.player.audioOnly);
                } else {
                  void appStore.stopEmbedded();
                }
              }}
            >
              {#snippet icon()}<Icon name="RefreshCw" size={13} strokeWidth={1.75} />{/snippet}
              {!appStore.player.isVod && activeLogin ? 'Reintentar' : 'Volver'}
            </Button>
            <Button variant="secondary" size="sm" onclick={() => appStore.setTab('settings')}>
              {#snippet icon()}<Icon name="Settings" size={13} strokeWidth={1.75} />{/snippet}
              Abrir Ajustes
            </Button>
          </div>
        </div>
      {:else if appStore.player.audioOnly}
        <div class="audio-stage">
          <div class="audio-avatar {isLiveNow ? 'is-live' : ''}">
            {#if activeAvatar}
              <img src={activeAvatar} alt={activeDisplay} />
            {:else}
              <span>{initialLetter(activeDisplay)}</span>
            {/if}
          </div>

          <div class="waveform {appStore.player.paused ? 'is-paused' : ''}" aria-hidden="true">
            <span></span><span></span><span></span><span></span><span></span>
            <span></span><span></span><span></span><span></span>
          </div>

          <div class="audio-copy">
            <strong>{activeDisplay}</strong>
            <span class="audio-sub">Solo audio activo</span>
          </div>

          <Button
            variant="secondary"
            size="sm"
            onclick={() => void ipc.embeddedSetAudioOnly(false).catch(() => {})}
          >
            {#snippet icon()}<Icon name="Video" size={14} strokeWidth={1.75} />{/snippet}
            Activar video
          </Button>
        </div>
      {/if}
    </div>
  </div>

  <!-- In fullscreen, keep a subtle 8px wake edge so hovering bottom restores controls even over HWND -->
  {#if appStore.isFullscreen && !controlsVisible}
    <div
      class="fullscreen-wake-edge"
      onpointerenter={handlePointerActivity}
      aria-hidden="true"
    ></div>
  {/if}

  <!-- Docked studio transport bar immediately BELOW video-slot (never floats over HWND) -->
  {#if !appStore.isFullscreen || controlsVisible}
    <div class="transport-dock {appStore.isFullscreen ? 'is-fullscreen' : ''}">
      {#if appStore.player.isVod && appStore.player.duration > 0.5}
        <div class="seek-row">
          <span class="seek-time mono">
            {formatDuration(isSeeking ? seekDraft : appStore.player.timePos)}
          </span>
          <input
            type="range"
            class="sh-slider seek-slider"
            min="0"
            max={appStore.player.duration}
            step="1"
            value={isSeeking ? seekDraft : Math.min(appStore.player.timePos, appStore.player.duration)}
            oninput={handleSeekInput}
            onchange={handleSeekCommit}
            aria-label="Posición de reproducción"
          />
          <span class="seek-time mono">{formatDuration(appStore.player.duration)}</span>
        </div>
      {/if}

      <div class="transport-row">
        <div class="transport-group">
          <IconButton
            size={28}
            title={appStore.player.paused ? 'Reanudar (Espacio)' : 'Pausar (Espacio)'}
            disabled={!appStore.player.active}
            onclick={handleTogglePause}
          >
            {#if appStore.player.paused}
              <Icon name="Play" size={14} strokeWidth={1.75} />
            {:else}
              <Icon name="Pause" size={14} strokeWidth={1.75} />
            {/if}
          </IconButton>

          <IconButton
            size={28}
            title={appStore.player.muted ? 'Activar sonido (M)' : 'Silenciar (M)'}
            active={appStore.player.muted}
            disabled={!appStore.player.active}
            onclick={handleToggleMute}
          >
            {#if appStore.player.muted || appStore.player.volume === 0}
              <Icon name="VolumeX" size={14} strokeWidth={1.75} />
            {:else}
              <Icon name="Volume2" size={14} strokeWidth={1.75} />
            {/if}
          </IconButton>

          <div class="volume-wrap">
            <input
              type="range"
              class="sh-slider volume-slider"
              min="0"
              max="100"
              step="1"
              value={appStore.player.muted ? 0 : appStore.player.volume}
              oninput={handleVolumeInput}
              aria-label="Volumen"
            />
            <span class="vol-pct mono">{appStore.player.muted ? 0 : Math.round(appStore.player.volume)}%</span>
          </div>

          <Badge variant={phaseVariant} class="phase-badge">
            <span class="truncate phase-label">{phaseText}</span>
          </Badge>
        </div>

        <div class="transport-group">
          <select
            class="sh-select quality-select mono"
            value={appStore.player.active ? appStore.player.quality : appStore.config.quality}
            onchange={handleQualityChange}
            aria-label="Calidad de video"
          >
            {#each QUALITIES as q (q)}
              <option value={q}>{q}</option>
            {/each}
          </select>

          <IconButton
            size={28}
            title={appStore.player.audioOnly ? 'Cambiar a video' : 'Cambiar a solo audio'}
            active={appStore.player.audioOnly}
            disabled={!appStore.player.active}
            onclick={handleToggleAudioOnly}
          >
            {#if appStore.player.audioOnly}
              <Icon name="Video" size={14} strokeWidth={1.75} />
            {:else}
              <Icon name="Headphones" size={14} strokeWidth={1.75} />
            {/if}
          </IconButton>

          <IconButton
            size={28}
            title="Abrir en reproductor externo"
            disabled={!appStore.player.active}
            onclick={handleOpenExternal}
          >
            <Icon name="ExternalLink" size={14} strokeWidth={1.75} />
          </IconButton>

          <IconButton
            size={28}
            danger
            title="Detener reproducción"
            disabled={!appStore.player.active}
            onclick={() => appStore.stopEmbedded()}
          >
            <Icon name="Square" size={13} strokeWidth={1.75} />
          </IconButton>

          <IconButton
            size={28}
            title={appStore.isFullscreen ? 'Salir de pantalla completa (F)' : 'Pantalla completa (F)'}
            active={appStore.isFullscreen}
            onclick={() => appStore.toggleFullscreen()}
          >
            {#if appStore.isFullscreen}
              <Icon name="Minimize2" size={14} strokeWidth={1.75} />
            {:else}
              <Icon name="Maximize2" size={14} strokeWidth={1.75} />
            {/if}
          </IconButton>
        </div>
      </div>
    </div>
  {/if}

  <!-- Metadata strip & horizontal quick queue (hidden in fullscreen) -->
  {#if !appStore.isFullscreen}
    {#if appStore.player.active}
      <section class="meta-strip">
        <div class="meta-main">
          <div class="meta-avatar {isLiveNow ? 'is-live' : ''}">
            {#if activeAvatar}
              <img src={activeAvatar} alt={activeDisplay} />
            {:else}
              <span>{initialLetter(activeDisplay)}</span>
            {/if}
          </div>
          <div class="meta-text">
            <h2 class="meta-title truncate">
              {appStore.player.isVod
                ? appStore.player.title || activeDisplay
                : activeLive?.title || `${activeDisplay} — en reproducción`}
            </h2>
            <div class="meta-sub">
              <strong class="meta-channel">{activeDisplay}</strong>
              {#if !appStore.player.isVod && activeLive?.game}
                <span class="sep">·</span>
                <span class="truncate">{activeLive.game}</span>
              {/if}
              {#if isLiveNow && activeLive}
                <span class="sep">·</span>
                <span class="mono metric-live">{formatViewers(activeLive.viewers)} espectadores</span>
              {/if}
              {#if uptimeText}
                <span class="sep">·</span>
                <span class="mono metric-dim">{uptimeText}</span>
              {/if}
            </div>
          </div>
        </div>

        {#if !appStore.player.isVod && activeLogin}
          <div class="meta-actions">
            <IconButton
              size={28}
              active={isFavorite}
              title={isFavorite ? 'Quitar de favoritos' : 'Añadir a favoritos'}
              onclick={() => appStore.toggleFavorite(activeLogin)}
            >
              <Icon name="Star" size={14} strokeWidth={1.75} fill={isFavorite ? 'currentColor' : 'none'} />
            </IconButton>
            <Button
              variant="secondary"
              size="sm"
              onclick={() => appStore.openChannel(activeLogin)}
            >
              {#snippet icon()}<Icon name="User" size={13} strokeWidth={1.75} />{/snippet}
              Canal
            </Button>
            <Button variant="secondary" size="sm" onclick={openActiveChat}>
              {#snippet icon()}<Icon name="MessageSquare" size={13} strokeWidth={1.75} />{/snippet}
              Chat
            </Button>
          </div>
        {/if}
      </section>
    {/if}

    {#if quickQueue.length > 0}
      <section class="quick-queue" aria-label="Cola rápida">
        <div class="quick-queue-head">
          <h3>Cola rápida</h3>
          <span class="mono queue-count">{quickQueue.length}</span>
        </div>
        <div class="quick-queue-strip">
          {#each quickQueue as item (item.login)}
            <button
              type="button"
              class="qq-card {item.isPlaying ? 'is-active' : ''}"
              onclick={() => appStore.playEmbedded(item.login, item.ch.audio_only)}
            >
              <div class="qq-thumb">
                {#if item.isLive && item.info?.thumbnail_url}
                  <img
                    src={resolveThumb(item.info.thumbnail_url, 256, 144)}
                    alt={item.ch.display}
                    loading="lazy"
                  />
                {:else if item.avatar}
                  <img src={item.avatar} alt={item.ch.display} class="is-avatar" loading="lazy" />
                {:else}
                  <div class="qq-fallback">{initialLetter(item.ch.display)}</div>
                {/if}
                {#if item.isLive && item.info}
                  <span class="qq-badge is-live mono">{formatViewers(item.info.viewers)}</span>
                {:else}
                  <span class="qq-badge mono">OFF</span>
                {/if}
              </div>
              <div class="qq-meta">
                <span class="qq-name truncate">{item.ch.display}</span>
                <span class="qq-sub truncate">
                  {item.isLive ? item.info?.game || 'En directo' : 'Sin emisión'}
                </span>
              </div>
            </button>
          {/each}
        </div>
      </section>
    {/if}
  {/if}
</div>

<style>
  .player-view {
    display: flex;
    flex-direction: column;
    width: 100%;
    height: 100%;
    min-height: 0;
    gap: 8px;
  }

  .player-view.is-fullscreen {
    gap: 0;
    width: 100%;
    height: 100%;
    background-color: #000;
  }

  .stage-box {
    display: flex;
    align-items: center;
    justify-content: center;
    flex: 1 1 0;
    min-height: 220px;
    width: 100%;
    background-color: #000;
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
    overflow: hidden;
  }

  .player-view.is-fullscreen .stage-box {
    border: none;
    border-radius: 0;
    min-height: 0;
  }

  .video-slot {
    position: relative;
    width: 100%;
    height: 100%;
    max-width: 100%;
    max-height: 100%;
    aspect-ratio: 16 / 9;
    background-color: #000;
    overflow: hidden;
  }

  .player-view.is-fullscreen .video-slot {
    aspect-ratio: auto;
    width: 100%;
    height: 100%;
  }

  /* Empty state */
  .empty-stage {
    display: flex;
    flex-direction: column;
    justify-content: flex-start;
    gap: 12px;
    width: 100%;
    height: 100%;
    padding: 16px 18px;
    background-color: var(--surface);
    overflow-y: auto;
  }

  .empty-head {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .empty-icon {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 40px;
    height: 40px;
    border-radius: var(--radius-control);
    background-color: var(--accent-weak);
    border: 1px solid var(--accent-mid);
    color: var(--accent);
    flex-shrink: 0;
  }

  .empty-head h2 {
    font-size: 16px;
    font-weight: 700;
    color: var(--text);
  }

  .empty-head p {
    font-size: 12.5px;
    color: var(--muted);
    margin-top: 2px;
  }

  .empty-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }

  .quick-picks {
    display: flex;
    flex-direction: column;
    gap: 8px;
    border-top: 1px solid var(--border);
    padding-top: 14px;
  }

  .quick-picks-title {
    font-size: 12.5px;
    font-weight: 600;
    color: var(--muted);
  }

  .quick-picks-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(132px, 1fr));
    gap: 8px;
  }

  .pick-card {
    display: flex;
    flex-direction: column;
    text-align: left;
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
    background-color: var(--surface-2);
    overflow: hidden;
    transition: border-color var(--dur-hover) var(--ease-ui);
  }

  .pick-card:hover {
    border-color: var(--accent);
  }

  .pick-thumb {
    position: relative;
    aspect-ratio: 16 / 9;
    background-color: var(--bg);
    overflow: hidden;
  }

  .pick-thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .pick-fallback {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 100%;
    height: 100%;
    font-size: 18px;
    font-weight: 700;
    color: var(--muted);
    background-color: var(--surface-3);
  }

  .pick-live {
    position: absolute;
    left: 6px;
    bottom: 6px;
    padding: 1px 5px;
    border-radius: 4px;
    background-color: var(--red);
    color: #fff;
    font-size: 10px;
    font-weight: 700;
  }

  .pick-meta {
    display: flex;
    flex-direction: column;
    padding: 6px 8px;
    gap: 1px;
  }

  .pick-name {
    font-size: 12px;
    font-weight: 600;
    color: var(--text);
  }

  .pick-game {
    font-size: 11px;
    color: var(--dim);
  }

  /* Error & Ended overlay states */
  .state-stage {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 12px;
    width: 100%;
    height: 100%;
    padding: 24px;
    text-align: center;
    background-color: var(--surface);
  }

  .state-icon {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 44px;
    height: 44px;
    border-radius: var(--radius-control);
    background-color: var(--surface-2);
    border: 1px solid var(--border-2);
    color: var(--muted);
  }

  .state-icon.is-error {
    background-color: var(--red-weak);
    border-color: rgba(232, 69, 44, 0.4);
    color: var(--red);
  }

  .state-copy {
    display: flex;
    flex-direction: column;
    gap: 4px;
    max-width: 480px;
  }

  .state-copy h2 {
    font-size: 16px;
    font-weight: 700;
    color: var(--text);
  }

  .state-detail {
    font-size: 12.5px;
    color: var(--muted);
    overflow-wrap: anywhere;
  }

  .state-actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 8px;
  }

  /* Audio-only studio canvas */
  .audio-stage {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 14px;
    width: 100%;
    height: 100%;
    padding: 20px;
    background-color: var(--surface);
  }

  .audio-avatar {
    width: 72px;
    height: 72px;
    border-radius: 999px;
    overflow: hidden;
    display: flex;
    align-items: center;
    justify-content: center;
    background-color: var(--surface-3);
    border: 2px solid var(--border-2);
    font-size: 24px;
    font-weight: 700;
    color: var(--text);
  }

  .audio-avatar.is-live {
    border-color: var(--red);
  }

  .audio-avatar img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .waveform {
    display: flex;
    align-items: center;
    gap: 4px;
    height: 28px;
  }

  .waveform span {
    display: block;
    width: 3px;
    height: 22px;
    border-radius: 2px;
    background-color: var(--accent);
    transform-origin: center;
    animation: eq-bar 1.1s ease-in-out infinite;
  }

  .waveform.is-paused span {
    animation: none;
    transform: scaleY(0.25);
    opacity: 0.45;
  }

  .waveform span:nth-child(2n) {
    animation-delay: 0.18s;
  }
  .waveform span:nth-child(3n) {
    animation-delay: 0.34s;
  }
  .waveform span:nth-child(5n) {
    animation-delay: 0.52s;
  }

  @keyframes eq-bar {
    0%, 100% {
      transform: scaleY(0.28);
    }
    50% {
      transform: scaleY(1);
    }
  }

  .audio-copy {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    text-align: center;
  }

  .audio-copy strong {
    font-size: 14px;
    color: var(--text);
  }

  .audio-sub {
    font-size: 12px;
    color: var(--muted);
  }

  .fullscreen-wake-edge {
    height: 8px;
    width: 100%;
    flex-shrink: 0;
    background-color: #000;
  }

  /* Docked transport bar immediately below video-slot */
  .transport-dock {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
    background-color: var(--surface);
    flex-shrink: 0;
    overflow: hidden;
  }

  .transport-dock.is-fullscreen {
    border-radius: 0;
    border-left: none;
    border-right: none;
    border-bottom: none;
  }

  .seek-row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 12px 0;
  }

  .seek-time {
    font-size: 11px;
    color: var(--muted);
    min-width: 48px;
  }

  .seek-time:last-child {
    text-align: right;
  }

  .transport-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    row-gap: 6px;
    column-gap: 8px;
    min-height: 40px;
    padding: 6px 8px;
  }

  .transport-group {
    display: flex;
    align-items: center;
    flex-wrap: nowrap;
    max-width: 100%;
    gap: 4px;
    min-width: 0;
  }

  .volume-wrap {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .sh-slider {
    accent-color: var(--accent);
    cursor: pointer;
    height: 4px;
  }

  .seek-slider {
    flex: 1;
    min-width: 80px;
  }

  .volume-slider {
    width: 58px;
  }

  .vol-pct {
    font-size: 11px;
    color: var(--muted);
    width: 30px;
    text-align: right;
  }

  :global(.phase-badge) {
    max-width: 124px;
  }

  .phase-label {
    max-width: 112px;
  }

  .quality-select {
    height: 28px;
    padding: 0 8px;
    font-size: 11.5px;
    min-width: 68px;
  }

  /* Stream metadata strip */
  .meta-strip {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 10px 12px;
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
    background-color: var(--surface);
    flex-shrink: 0;
  }

  .meta-main {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }

  .meta-avatar {
    width: 40px;
    height: 40px;
    border-radius: 999px;
    overflow: hidden;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background-color: var(--surface-3);
    border: 2px solid var(--border);
    font-size: 15px;
    font-weight: 700;
    color: var(--text);
  }

  .meta-avatar.is-live {
    border-color: var(--red);
  }

  .meta-avatar img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .meta-text {
    display: flex;
    flex-direction: column;
    min-width: 0;
    gap: 2px;
  }

  .meta-title {
    font-size: 13.5px;
    font-weight: 700;
    color: var(--text);
  }

  .meta-sub {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    color: var(--muted);
    min-width: 0;
  }

  .meta-channel {
    color: var(--text);
    font-weight: 600;
  }

  .sep {
    color: var(--dim);
  }

  .metric-live {
    color: var(--red);
    font-weight: 600;
    white-space: nowrap;
  }

  .metric-dim {
    color: var(--dim);
    white-space: nowrap;
  }

  .meta-actions {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
  }

  /* Horizontal quick queue strip */
  .quick-queue {
    display: flex;
    flex-direction: column;
    gap: 8px;
    flex-shrink: 0;
  }

  .quick-queue-head {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .quick-queue-head h3 {
    font-size: 12.5px;
    font-weight: 700;
    color: var(--text);
  }

  .queue-count {
    font-size: 11px;
    color: var(--dim);
  }

  .quick-queue-strip {
    display: flex;
    gap: 8px;
    overflow-x: auto;
    padding-bottom: 4px;
  }

  .qq-card {
    display: flex;
    flex-direction: column;
    width: 136px;
    flex-shrink: 0;
    text-align: left;
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
    background-color: var(--surface);
    overflow: hidden;
    transition: border-color var(--dur-hover) var(--ease-ui);
  }

  .qq-card:hover {
    border-color: var(--border-2);
  }

  .qq-card.is-active {
    border-color: var(--accent);
    background-color: var(--accent-weak);
  }

  .qq-thumb {
    position: relative;
    aspect-ratio: 16 / 9;
    background-color: var(--surface-2);
    overflow: hidden;
  }

  .qq-thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .qq-thumb img.is-avatar {
    object-fit: contain;
    padding: 6px;
    opacity: 0.65;
  }

  .qq-fallback {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 100%;
    height: 100%;
    font-size: 16px;
    font-weight: 700;
    color: var(--dim);
  }

  .qq-badge {
    position: absolute;
    left: 5px;
    bottom: 5px;
    padding: 1px 4px;
    border-radius: 4px;
    background-color: var(--surface);
    border: 1px solid var(--border);
    color: var(--dim);
    font-size: 9.5px;
    font-weight: 700;
  }

  .qq-badge.is-live {
    background-color: var(--red);
    border-color: var(--red);
    color: #fff;
  }

  .qq-meta {
    display: flex;
    flex-direction: column;
    padding: 5px 7px;
    gap: 1px;
  }

  .qq-name {
    font-size: 11.5px;
    font-weight: 600;
    color: var(--text);
  }

  .qq-sub {
    font-size: 10.5px;
    color: var(--dim);
  }
</style>
