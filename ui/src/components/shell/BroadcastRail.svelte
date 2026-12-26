<script lang="ts">
  import { Icon, type IconName } from '../icons';
  import { appStore } from '../../lib/store.svelte';
  import { formatViewers } from '../../lib/format';
  import type { TabId } from '../../lib/types';

  interface NavItem {
    id: TabId;
    label: string;
    icon: IconName;
    count?: number | null;
    liveDot?: boolean;
  }

  let collapsed = $derived(appStore.config.sidebar_collapsed);

  let navItems = $derived<NavItem[]>([
    {
      id: 'player',
      label: 'Reproductor',
      icon: 'Tv',
      liveDot: appStore.player.active && !appStore.player.isVod,
    },
    {
      id: 'queue',
      label: 'Cola',
      icon: 'List',
      count: appStore.queue.length || null,
    },
    {
      id: 'favorites',
      label: 'Favoritos',
      icon: 'Heart',
      count: appStore.config.favorites.length || null,
    },
    {
      id: 'followed',
      label: 'Seguidos',
      icon: 'Users',
    },
    {
      id: 'explore',
      label: 'Explorar',
      icon: 'Compass',
    },
    {
      id: 'channel',
      label: 'Canal',
      icon: 'User',
    },
    {
      id: 'settings',
      label: 'Ajustes',
      icon: 'Settings',
      count: appStore.activeDownloadsCount > 0 ? appStore.activeDownloadsCount : null,
    },
  ]);

  let dragging = $state(false);

  function startResize(e: PointerEvent) {
    if (collapsed) return;
    e.preventDefault();
    dragging = true;
    const startX = e.clientX;
    const startW = appStore.config.sidebar_width || 218;
    const target = e.currentTarget as HTMLElement;
    target.setPointerCapture(e.pointerId);

    const onMove = (ev: PointerEvent) => {
      appStore.setSidebarWidth(startW + (ev.clientX - startX), false);
    };
    const onUp = (ev: PointerEvent) => {
      dragging = false;
      target.releasePointerCapture(ev.pointerId);
      target.removeEventListener('pointermove', onMove);
      target.removeEventListener('pointerup', onUp);
      appStore.setSidebarWidth(startW + (ev.clientX - startX), true);
    };

    target.addEventListener('pointermove', onMove);
    target.addEventListener('pointerup', onUp);
  }

  function initialsFor(name: string): string {
    const clean = name.trim();
    if (!clean) return '?';
    return clean.slice(0, 2).toUpperCase();
  }

  function barWidthPct(viewers: number): number {
    const max = appStore.maxViewers;
    if (max <= 0) return 0;
    return Math.max(8, Math.min(100, Math.round((viewers / max) * 100)));
  }

  let miningActive = $derived(appStore.mining.running);
  let miningConnected = $derived(appStore.mining.connected);
  let chestCount = $derived(appStore.totalChests);
  let trackedPointsChannels = $derived(Object.keys(appStore.mining.points).length);
</script>

<aside
  class="rail {collapsed ? 'is-collapsed' : ''}"
  aria-label="Navegación principal"
>
  <!-- Brand Header -->
  <div class="rail-brand">
    {#if !collapsed}
      <button
        type="button"
        class="brand-btn"
        title="StreamHub"
        onclick={() => appStore.setTab('player')}
      >
        <span class="brand-mark" aria-hidden="true">
          <Icon name="StreamHub" size={15} strokeWidth={2} />
        </span>
        <span class="brand-wordmark">StreamHub</span>
      </button>
    {/if}
    <button
      type="button"
      class="rail-collapse-btn"
      title={collapsed ? 'Expandir barra lateral' : 'Colapsar barra lateral'}
      aria-label={collapsed ? 'Expandir barra lateral' : 'Colapsar barra lateral'}
      onclick={() => appStore.toggleSidebarCollapsed()}
    >
      {#if collapsed}
        <Icon name="PanelLeftOpen" size={15} strokeWidth={1.75} />
      {:else}
        <Icon name="PanelLeftClose" size={15} strokeWidth={1.75} />
      {/if}
    </button>
  </div>

  <!-- Primary Navigation -->
  <nav class="rail-nav" aria-label="Vistas">
    {#each navItems as item (item.id)}
      <button
        type="button"
        class="nav-item {appStore.activeTab === item.id ? 'is-active' : ''}"
        title={collapsed ? item.label : undefined}
        aria-current={appStore.activeTab === item.id ? 'page' : undefined}
        onclick={() => appStore.setTab(item.id)}
      >
        <span class="nav-icon-wrap">
          <Icon name={item.icon} size={15} strokeWidth={appStore.activeTab === item.id ? 2 : 1.75} />
          {#if item.liveDot}
            <span class="nav-live-dot" aria-hidden="true"></span>
          {/if}
        </span>
        {#if !collapsed}
          <span class="nav-label truncate">{item.label}</span>
          {#if item.count !== undefined && item.count !== null}
            <span class="nav-count mono">{item.count}</span>
          {/if}
        {/if}
      </button>
    {/each}
  </nav>

  <div class="rail-divider"></div>

  <!-- En Antena Live Tally -->
  <div class="tally-section">
    {#if !collapsed}
      <div class="tally-header">
        <span class="tally-title">
          <span class="tally-dot" aria-hidden="true"></span>
          <span>En antena</span>
        </span>
        <span class="tally-count mono">{appStore.liveCount}</span>
      </div>
    {:else}
      <div class="tally-header-collapsed" title="En antena: {appStore.liveCount}">
        <span class="tally-dot" aria-hidden="true"></span>
      </div>
    {/if}

    <div class="tally-list rail-scroll">
      {#if appStore.liveChannels.length === 0}
        {#if !collapsed}
          <div class="tally-empty">
            Sin directos activos
          </div>
        {/if}
      {:else}
        {#each appStore.liveChannels as item (item.login)}
          {#if collapsed}
            <button
              type="button"
              class="live-avatar-btn {item.isPlaying ? 'is-playing' : ''}"
              title="{item.display} · {formatViewers(item.info.viewers)}{item.info.game ? ` · ${item.info.game}` : ''}"
              onclick={() => appStore.playEmbedded(item.login, item.audioOnly)}
            >
              {#if item.avatar}
                <img src={item.avatar} alt={item.display} class="live-avatar" loading="lazy" />
              {:else}
                <span class="live-avatar-fallback mono">{initialsFor(item.display)}</span>
              {/if}
            </button>
          {:else}
            <button
              type="button"
              class="tally-row {item.isPlaying ? 'is-playing' : ''}"
              title="{item.display} — {item.info.title || item.info.game || 'En directo'}"
              onclick={() => appStore.playEmbedded(item.login, item.audioOnly)}
            >
              <div class="tally-avatar-wrap {item.isPlaying ? 'is-playing' : ''}">
                {#if item.avatar}
                  <img src={item.avatar} alt="" class="tally-avatar" loading="lazy" />
                {:else}
                  <span class="tally-avatar-fallback mono">{initialsFor(item.display)}</span>
                {/if}
              </div>

              <div class="tally-meta">
                <div class="tally-row-top">
                  <span class="tally-name truncate">{item.display}</span>
                  <span class="tally-viewers mono">{formatViewers(item.info.viewers)}</span>
                </div>
                <div class="tally-game truncate">{item.info.game || 'Directo'}</div>
                <div class="tally-bar-track" aria-hidden="true">
                  <div
                    class="tally-bar-fill {item.isPlaying ? 'is-live' : ''}"
                    style:width="{barWidthPct(item.info.viewers)}%"
                  ></div>
                </div>
              </div>
            </button>
          {/if}
        {/each}
      {/if}
    </div>
  </div>

  <!-- Bottom Mining Status Tally -->
  <div class="rail-footer">
    <button
      type="button"
      class="mining-tally {miningActive ? 'is-on' : ''}"
      title={miningActive
        ? `Minería activa${miningConnected ? ' · Conectado' : ''}${chestCount > 0 ? ` · ${chestCount} cofre(s)` : ''}`
        : 'Minería de puntos inactiva'}
      onclick={() => appStore.setTab('settings')}
    >
      <span class="mining-indicator {miningActive ? (miningConnected ? 'is-green' : 'is-amber') : ''}">
        {#if chestCount > 0}
          <Icon name="Gift" size={13} strokeWidth={2} />
        {:else}
          <Icon name="Zap" size={13} strokeWidth={2} />
        {/if}
      </span>
      {#if !collapsed}
        <div class="mining-text">
          <span class="mining-label truncate">
            {#if chestCount > 0}
              {chestCount} cofre{chestCount === 1 ? '' : 's'}
            {:else if miningActive}
              {miningConnected ? 'Minería activa' : 'Conectando...'}
            {:else}
              Puntos en pausa
            {/if}
          </span>
          {#if trackedPointsChannels > 0}
            <span class="mining-sub mono">{trackedPointsChannels} ch</span>
          {/if}
        </div>
      {/if}
    </button>
  </div>
</aside>

{#if !collapsed}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div
    class="resize-handle-x rail-resizer {dragging ? 'dragging' : ''}"
    role="separator"
    aria-orientation="vertical"
    aria-label="Redimensionar barra lateral"
    onpointerdown={startResize}
  ></div>
{/if}

<style>
  .rail {
    position: relative;
    display: flex;
    flex-direction: column;
    width: var(--rail-width);
    min-width: 192px;
    max-width: 280px;
    height: 100%;
    flex-shrink: 0;
    background-color: var(--rail-bg);
    color: var(--rail-text);
    border-right: 1px solid var(--rail-border);
    transition: width var(--dur-panel) var(--ease-ui);
    overflow: hidden;
    z-index: var(--z-chrome);
    --icon-fill: var(--rail-icon-fill);
    --icon-fill-muted: var(--rail-icon-fill-muted);
    --icon-fill-accent: var(--rail-icon-fill-accent);
    --icon-fill-live: var(--rail-icon-fill-live);
    --icon-fill-gold: var(--rail-icon-fill-gold);
    --icon-fill-mint: var(--rail-icon-fill-mint);
  }

  .rail.is-collapsed {
    width: var(--rail-collapsed-width);
    min-width: var(--rail-collapsed-width);
    max-width: var(--rail-collapsed-width);
  }

  .rail-brand {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    height: var(--topbar-height);
    padding: 0 10px 0 12px;
    border-bottom: 1px solid var(--rail-border);
    flex-shrink: 0;
  }

  .rail.is-collapsed .rail-brand {
    justify-content: center;
    padding: 0;
  }

  .brand-btn {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    color: var(--rail-text);
  }

  .brand-mark {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    border-radius: 6px;
    background-color: var(--red);
    color: #ffffff;
    flex-shrink: 0;
    --icon-fill: rgba(255, 255, 255, 0.24);
    --icon-fill-accent: rgba(255, 255, 255, 0.24);
    --icon-fill-live: rgba(255, 255, 255, 0.24);
  }

  .brand-wordmark {
    font-size: 14px;
    font-weight: 700;
    letter-spacing: -0.015em;
    color: var(--rail-text);
  }

  .rail-collapse-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    border-radius: var(--radius-control);
    color: var(--rail-muted);
    transition: background-color var(--dur-fast) var(--ease-ui), color var(--dur-fast) var(--ease-ui);
    flex-shrink: 0;
  }

  .rail-collapse-btn:hover {
    background-color: var(--rail-surface);
    color: var(--rail-text);
  }

  .rail-nav {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 8px;
    flex-shrink: 0;
  }

  .nav-item {
    display: flex;
    align-items: center;
    gap: 9px;
    height: 30px;
    padding: 0 9px;
    border-radius: var(--radius-control);
    border: 1px solid transparent;
    color: var(--rail-muted);
    font-size: 12.5px;
    font-weight: 500;
    text-align: left;
    transition:
      background-color var(--dur-fast) var(--ease-ui),
      border-color var(--dur-fast) var(--ease-ui),
      color var(--dur-fast) var(--ease-ui);
  }

  .rail.is-collapsed .nav-item {
    justify-content: center;
    padding: 0;
  }

  .nav-item:hover {
    background-color: rgba(255, 255, 255, 0.05);
    color: var(--rail-text);
  }

  .nav-item.is-active {
    background-color: var(--rail-surface);
    border-color: var(--accent);
    color: var(--rail-text);
    font-weight: 600;
  }

  .nav-icon-wrap {
    position: relative;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .nav-live-dot {
    position: absolute;
    top: -2px;
    right: -3px;
    width: 6px;
    height: 6px;
    border-radius: 999px;
    background-color: var(--red);
  }

  .nav-label {
    flex: 1;
    min-width: 0;
  }

  .nav-count {
    font-size: 10.5px;
    color: var(--rail-dim);
    flex-shrink: 0;
  }

  .nav-item.is-active .nav-count {
    color: var(--rail-muted);
  }

  .rail-divider {
    height: 1px;
    background-color: var(--rail-border);
    margin: 2px 10px 6px;
    flex-shrink: 0;
  }

  .tally-section {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
    overflow: hidden;
  }

  .tally-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 4px 12px 6px;
    flex-shrink: 0;
  }

  .tally-header-collapsed {
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 4px 0 6px;
    flex-shrink: 0;
  }

  .tally-title {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.03em;
    color: var(--rail-muted);
  }

  .tally-dot {
    width: 6px;
    height: 6px;
    border-radius: 999px;
    background-color: var(--red);
    flex-shrink: 0;
  }

  .tally-count {
    font-size: 10.5px;
    color: var(--rail-dim);
  }

  .tally-list {
    display: flex;
    flex-direction: column;
    gap: 2px;
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 0 8px 8px;
  }

  .rail.is-collapsed .tally-list {
    align-items: center;
    gap: 6px;
    padding: 2px 0 8px;
  }

  .tally-empty {
    padding: 10px 6px;
    font-size: 11.5px;
    color: var(--rail-dim);
    text-align: center;
  }

  .tally-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px;
    border-radius: var(--radius-control);
    border: 1px solid transparent;
    text-align: left;
    transition:
      background-color var(--dur-fast) var(--ease-ui),
      border-color var(--dur-fast) var(--ease-ui);
  }

  .tally-row:hover {
    background-color: rgba(255, 255, 255, 0.05);
  }

  .tally-row.is-playing {
    background-color: var(--rail-surface);
    border-color: var(--red);
  }

  .tally-avatar-wrap {
    width: 26px;
    height: 26px;
    border-radius: 999px;
    padding: 1px;
    border: 1.5px solid rgba(232, 69, 44, 0.45);
    flex-shrink: 0;
    overflow: hidden;
  }

  .tally-avatar-wrap.is-playing {
    border-color: var(--red);
  }

  .tally-avatar,
  .tally-avatar-fallback {
    width: 100%;
    height: 100%;
    border-radius: 999px;
    object-fit: cover;
  }

  .tally-avatar-fallback {
    display: flex;
    align-items: center;
    justify-content: center;
    background-color: var(--rail-surface);
    color: var(--rail-muted);
    font-size: 9.5px;
    font-weight: 700;
  }

  .tally-meta {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .tally-row-top {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 6px;
  }

  .tally-name {
    font-size: 12px;
    font-weight: 600;
    color: var(--rail-text);
  }

  .tally-viewers {
    font-size: 10.5px;
    color: var(--rail-muted);
    flex-shrink: 0;
  }

  .tally-game {
    font-size: 10.5px;
    color: var(--rail-dim);
  }

  .tally-bar-track {
    margin-top: 3px;
    height: 3px;
    width: 100%;
    border-radius: 999px;
    background-color: rgba(255, 255, 255, 0.08);
    overflow: hidden;
  }

  .tally-bar-fill {
    height: 100%;
    border-radius: 999px;
    background-color: var(--accent);
    transition: width 220ms var(--ease-ui);
  }

  .tally-bar-fill.is-live {
    background-color: var(--red);
  }

  /* Collapsed live avatars */
  .live-avatar-btn {
    width: 34px;
    height: 34px;
    padding: 2px;
    border-radius: 999px;
    border: 1.5px solid rgba(232, 69, 44, 0.55);
    overflow: hidden;
    flex-shrink: 0;
    transition: border-color var(--dur-fast) var(--ease-ui), transform var(--dur-fast) var(--ease-ui);
  }

  .live-avatar-btn:hover {
    border-color: var(--red);
    transform: scale(1.04);
  }

  .live-avatar-btn.is-playing {
    border-width: 2px;
    border-color: var(--red);
    background-color: var(--rail-surface);
  }

  .live-avatar,
  .live-avatar-fallback {
    width: 100%;
    height: 100%;
    border-radius: 999px;
    object-fit: cover;
  }

  .live-avatar-fallback {
    display: flex;
    align-items: center;
    justify-content: center;
    background-color: var(--rail-surface);
    color: var(--rail-text);
    font-size: 10px;
    font-weight: 700;
  }

  .rail-footer {
    padding: 8px;
    border-top: 1px solid var(--rail-border);
    flex-shrink: 0;
  }

  .mining-tally {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    height: 32px;
    padding: 0 9px;
    border-radius: var(--radius-control);
    border: 1px solid transparent;
    color: var(--rail-muted);
    transition:
      background-color var(--dur-fast) var(--ease-ui),
      border-color var(--dur-fast) var(--ease-ui),
      color var(--dur-fast) var(--ease-ui);
  }

  .rail.is-collapsed .mining-tally {
    justify-content: center;
    padding: 0;
  }

  .mining-tally:hover {
    background-color: var(--rail-surface);
    border-color: var(--rail-border);
    color: var(--rail-text);
  }

  .mining-indicator {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--rail-dim);
    flex-shrink: 0;
  }

  .mining-indicator.is-green {
    color: #34d399;
  }

  .mining-indicator.is-amber {
    color: #fbbf24;
  }

  .mining-text {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
  }

  .mining-label {
    font-size: 11.5px;
    font-weight: 500;
  }

  .mining-sub {
    font-size: 10px;
    color: var(--rail-dim);
    flex-shrink: 0;
  }
</style>
