<script lang="ts">
  import { Icon } from '../icons';
  import { appStore } from '../../lib/store.svelte';
  import { chatStore } from '../../lib/chatStore.svelte';
  import { ipc } from '../../lib/ipc';
  import { formatViewers } from '../../lib/format';
  import Badge from '../ui/Badge.svelte';
  import IconButton from '../ui/IconButton.svelte';

  const VIEW_TITLES: Record<string, { title: string; summary: () => string }> = {
    player: {
      title: 'Reproductor',
      summary: () =>
        appStore.liveCount > 0
          ? `${appStore.liveCount} en antena`
          : 'Listo para reproducir',
    },
    queue: {
      title: 'Cola de reproducción',
      summary: () => `${appStore.queue.length} canales · ${appStore.liveCount} en antena`,
    },
    favorites: {
      title: 'Favoritos',
      summary: () => `${appStore.config.favorites.length} canales guardados`,
    },
    followed: {
      title: 'Seguidos',
      summary: () => (appStore.myLogin ? `Cuenta: ${appStore.myLogin}` : 'Canales que sigues'),
    },
    explore: {
      title: 'Explorar',
      summary: () =>
        appStore.exploreGameFilter
          ? appStore.exploreGameFilter.name
          : 'Categorías y directos en vivo',
    },
    channel: {
      title: 'Canal',
      summary: () => appStore.selectedChannel || 'Perfil, VODs y clips',
    },
    settings: {
      title: 'Ajustes',
      summary: () => `StreamHub v${appStore.version}`,
    },
  };

  let activeLiveInfo = $derived.by(() => {
    if (!appStore.player.active || appStore.player.isVod) return null;
    return appStore.live[appStore.player.channel.toLowerCase()] ?? null;
  });

  let viewMeta = $derived(VIEW_TITLES[appStore.activeTab] ?? VIEW_TITLES.player);

  let updateLabel = $derived.by(() => {
    const u = appStore.updater;
    if (u.state === 'available') return `Actualizar ${u.release.versionLabel}`;
    if (u.state === 'downloading') return u.label;
    if (u.state === 'ready') return `Reiniciar (${u.versionLabel})`;
    return null;
  });

  async function handleUpdateClick() {
    const u = appStore.updater;
    if (u.state === 'available') {
      try {
        await ipc.updaterDownload();
      } catch {
        appStore.setTab('settings');
      }
    } else if (u.state === 'ready') {
      try {
        await ipc.updaterApplyRestart();
      } catch {
        appStore.setTab('settings');
      }
    }
  }
</script>

<header class="topbar">
  <div class="topbar-left">
    {#if appStore.player.active && appStore.activeTab === 'player'}
      <Badge variant={appStore.player.isVod ? 'vod' : 'live'}>
        {appStore.player.isVod ? 'VOD' : 'LIVE'}
      </Badge>
      <button
        type="button"
        class="active-channel-btn truncate"
        title="Abrir perfil de {appStore.player.channel}"
        onclick={() => appStore.openChannel(appStore.player.channel)}
      >
        {appStore.player.channel}
      </button>
      {#if activeLiveInfo?.game}
        <span class="sep" aria-hidden="true">·</span>
        <span class="topbar-meta truncate">{activeLiveInfo.game}</span>
      {:else if appStore.player.title}
        <span class="sep" aria-hidden="true">·</span>
        <span class="topbar-meta truncate">{appStore.player.title}</span>
      {/if}
      {#if activeLiveInfo?.live}
        <span class="viewer-pill mono">{formatViewers(activeLiveInfo.viewers)}</span>
      {/if}
    {:else}
      <h1 class="view-title truncate">{viewMeta.title}</h1>
      <span class="sep" aria-hidden="true">·</span>
      <span class="topbar-meta truncate">{viewMeta.summary()}</span>
    {/if}
  </div>

  <div class="topbar-right">
    {#if updateLabel}
      <button
        type="button"
        class="update-pill"
        disabled={appStore.updater.state === 'downloading'}
        onclick={handleUpdateClick}
      >
        <Icon name="ArrowUpCircle" size={13} strokeWidth={2} />
        <span>{updateLabel}</span>
      </button>
    {/if}

    <button
      type="button"
      class="search-trigger"
      title="Búsqueda rápida (Ctrl+K)"
      onclick={() => appStore.openQuickSearch()}
    >
      <Icon name="Search" size={13} strokeWidth={1.85} />
      <span class="search-placeholder">Buscar canal...</span>
      <kbd class="search-kbd mono">Ctrl+K</kbd>
    </button>

    <IconButton
      title="Registros"
      onclick={() => appStore.openLogs(appStore.player.active ? appStore.player.channel : null)}
    >
      <Icon name="FileText" size={14} strokeWidth={1.75} />
    </IconButton>

    <IconButton
      title={appStore.isDark ? 'Cambiar a Broadcast Light' : 'Cambiar a Broadcast Dark'}
      onclick={() => appStore.toggleDarkLight()}
    >
      {#if appStore.isDark}
        <Icon name="Sun" size={14} strokeWidth={1.75} />
      {:else}
        <Icon name="Moon" size={14} strokeWidth={1.75} />
      {/if}
    </IconButton>

    <div class="chat-btn-wrap">
      <IconButton
        title={appStore.chatPanelOpen ? 'Ocultar chat' : 'Mostrar chat'}
        active={appStore.chatPanelOpen}
        onclick={() => appStore.toggleChatPanel()}
      >
        <Icon name="MessageSquare" size={14} strokeWidth={1.75} />
      </IconButton>
      {#if !appStore.chatPanelOpen && chatStore.totalUnread > 0}
        <span class="unread-badge mono">{Math.min(chatStore.totalUnread, 99)}</span>
      {/if}
    </div>
  </div>
</header>

<style>
  .topbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    height: var(--topbar-height);
    padding: 0 14px 0 16px;
    background-color: var(--surface);
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
    z-index: var(--z-chrome);
  }

  .topbar-left {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    flex: 1;
  }

  .view-title {
    font-size: 14px;
    font-weight: 700;
    line-height: 1.2;
    letter-spacing: -0.01em;
    color: var(--text);
    flex-shrink: 0;
  }

  .active-channel-btn {
    font-size: 13.5px;
    font-weight: 700;
    color: var(--text);
    transition: color var(--dur-fast) var(--ease-ui);
    flex-shrink: 0;
  }

  .active-channel-btn:hover {
    color: var(--accent);
  }

  .sep {
    color: var(--dim);
    flex-shrink: 0;
  }

  .topbar-meta {
    font-size: 12px;
    color: var(--muted);
    min-width: 0;
  }

  .viewer-pill {
    font-size: 11px;
    color: var(--muted);
    padding: 2px 6px;
    border-radius: var(--radius-tag);
    background-color: var(--surface-2);
    border: 1px solid var(--border);
    flex-shrink: 0;
  }

  .topbar-right {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
  }

  .search-trigger {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    height: 28px;
    min-width: 196px;
    padding: 0 7px 0 9px;
    border-radius: var(--radius-control);
    border: 1px solid var(--border);
    background-color: var(--surface-2);
    color: var(--muted);
    font-size: 12px;
    transition:
      background-color var(--dur-fast) var(--ease-ui),
      border-color var(--dur-fast) var(--ease-ui),
      color var(--dur-fast) var(--ease-ui);
  }

  .search-trigger:hover {
    background-color: var(--surface-3);
    border-color: var(--border-2);
    color: var(--text);
  }

  .search-placeholder {
    flex: 1;
    text-align: left;
  }

  .search-kbd {
    font-size: 10px;
    padding: 1px 5px;
    border-radius: 4px;
    background-color: var(--surface);
    border: 1px solid var(--border);
    color: var(--dim);
  }

  .update-pill {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 28px;
    padding: 0 10px;
    border-radius: var(--radius-control);
    border: 1px solid var(--accent-mid);
    background-color: var(--accent-weak);
    color: var(--blue);
    font-size: 11.5px;
    font-weight: 600;
    white-space: nowrap;
    transition: background-color var(--dur-fast) var(--ease-ui);
  }

  .update-pill:hover:not(:disabled) {
    background-color: var(--accent-mid);
  }

  .update-pill:disabled {
    opacity: 0.7;
  }

  .chat-btn-wrap {
    position: relative;
    display: inline-flex;
  }

  .unread-badge {
    position: absolute;
    top: -4px;
    right: -4px;
    min-width: 15px;
    height: 15px;
    padding: 0 3px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: 999px;
    background-color: var(--red);
    color: #ffffff;
    font-size: 9px;
    font-weight: 700;
    pointer-events: none;
  }

  @media (max-width: 780px) {
    .search-trigger {
      min-width: auto;
      padding: 0 8px;
    }
    .search-placeholder,
    .search-kbd {
      display: none;
    }
  }
</style>
