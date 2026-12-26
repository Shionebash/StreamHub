<script lang="ts">
  import { onDestroy } from 'svelte';
  import { Icon } from '../icons';
  import { appStore } from '../../lib/store.svelte';
  import { chatStore, type ChatPaneTab } from '../../lib/chatStore.svelte';
  import { formatClock, formatPoints, formatNumber, normalizeLogin } from '../../lib/format';
  import { ipc } from '../../lib/ipc';
  import SegmentedControl, { type SegmentOption } from '../ui/SegmentedControl.svelte';
  import Button from '../ui/Button.svelte';
  import Badge from '../ui/Badge.svelte';
  import ChatMessages from './ChatMessages.svelte';
  import ChatInput from './ChatInput.svelte';
  import PointsRewardsPopup from './PointsRewardsPopup.svelte';
  import type { ChatEventDto } from '../../lib/types';

  let showJoinPop = $state(false);
  let joinDraft = $state('');
  let joinInputEl = $state<HTMLInputElement | null>(null);
  let emptyJoinDraft = $state('');

  let showSearch = $state(false);
  let searchInputEl = $state<HTMLInputElement | null>(null);
  let claimingChest = $state(false);

  let channels = $derived(chatStore.channels);
  let activeChannel = $derived(chatStore.activeChannel);
  let activeTab = $derived(chatStore.activeTab);
  let activeEvents = $derived(chatStore.activeEvents);
  let activeStats = $derived(chatStore.activeStats);
  let pointsOpen = $derived(appStore.pointsPopupOpen);
  let hasChatterino = $derived(Boolean(appStore.config.chatterino?.trim()));

  const TAB_OPTIONS: SegmentOption<ChatPaneTab>[] = [
    { value: 'chat', label: 'Chat' },
    { value: 'events', label: 'Eventos' },
    { value: 'stats', label: 'Stats' },
  ];

  // Channel points balance & claimable chest for footer pill
  let activeCtx = $derived(activeChannel ? appStore.mining.contexts[activeChannel] ?? null : null);
  let activeBalance = $derived(
    activeChannel
      ? activeCtx?.balance ?? appStore.mining.points[activeChannel] ?? null
      : null
  );
  let claimableChest = $derived.by(() => {
    if (!activeChannel) return null;
    const queued = appStore.mining.chests.find((c) => c.channel.toLowerCase() === activeChannel);
    if (queued) return queued;
    if (activeCtx?.available_claim_id) {
      return {
        channel: activeChannel,
        channel_id: activeCtx.channel_id,
        claim_id: activeCtx.available_claim_id,
        points: 50,
      };
    }
    return null;
  });

  // Classify events cleanly for the Eventos tab & Stats counters
  function classifyEvent(ev: ChatEventDto): 'bits' | 'gift' | 'sub' | 'raid' | 'system' {
    if (ev.bits > 0) return 'bits';
    const t = ev.text.toLowerCase();
    if (t.includes('regal') || t.includes('gift')) return 'gift';
    if (t.includes('raid') || t.includes('incursi')) return 'raid';
    if (t.includes('suscri') || t.includes('subscri') || t.includes('resub')) return 'sub';
    return 'system';
  }

  let eventBreakdown = $derived.by(() => {
    let subs = 0;
    let gifts = 0;
    let raids = 0;
    for (const ev of activeEvents) {
      const cat = classifyEvent(ev);
      if (cat === 'sub') subs++;
      else if (cat === 'gift') gifts++;
      else if (cat === 'raid') raids++;
    }
    return { subs, gifts, raids };
  });

  let topChatters = $derived.by(() => {
    if (!activeStats) return [];
    return Object.entries(activeStats.uniqueUsers)
      .sort((a, b) => b[1] - a[1])
      .slice(0, 6);
  });

  let uniqueUserCount = $derived(
    activeStats ? Object.keys(activeStats.uniqueUsers).length : 0
  );

  onDestroy(() => {
    if (appStore.pointsPopupOpen) {
      appStore.pointsPopupOpen = false;
    }
  });

  function toggleJoinPop() {
    showJoinPop = !showJoinPop;
    if (showJoinPop) {
      requestAnimationFrame(() => joinInputEl?.focus());
    }
  }

  async function submitJoin(raw: string) {
    const login = normalizeLogin(raw);
    if (!login) return;
    await chatStore.joinChannel(login);
    joinDraft = '';
    emptyJoinDraft = '';
    showJoinPop = false;
  }

  function toggleSearch() {
    showSearch = !showSearch;
    if (showSearch) {
      if (activeTab !== 'chat') chatStore.setActiveTab('chat');
      requestAnimationFrame(() => searchInputEl?.focus());
    } else {
      chatStore.setFilterQuery('');
    }
  }

  function openChatterinoPopout() {
    if (!activeChannel) return;
    const url = `https://www.twitch.tv/popout/${encodeURIComponent(activeChannel)}/chat`;
    void ipc.openExternal(url).catch(() => {
      appStore.showToast('No se pudo abrir el chat emergente', 'error');
    });
  }

  function togglePointsPopup() {
    appStore.pointsPopupOpen = !appStore.pointsPopupOpen;
  }

  async function quickClaimChest() {
    if (!claimableChest || claimingChest) return;
    claimingChest = true;
    try {
      await ipc.miningClaimChest(
        claimableChest.channel,
        claimableChest.channel_id,
        claimableChest.claim_id
      );
      appStore.showToast(`Reclamando cofre (+${claimableChest.points})`, 'success');
    } catch (err) {
      appStore.showToast(
        err instanceof Error ? err.message : 'Error al reclamar cofre',
        'error'
      );
    } finally {
      claimingChest = false;
    }
  }

  let tabItems = $derived.by(() =>
    channels.map((ch) => ({
      ch,
      isActive: ch === activeChannel,
      isLive: Boolean(appStore.live[ch]?.live),
      unread: chatStore.unreadByChannel[ch] ?? 0,
    }))
  );

  let eventItems = $derived.by(() =>
    [...activeEvents].reverse().map((ev, idx) => {
      const cat = classifyEvent(ev);
      return {
        ev,
        key: `${ev.id}-${ev.atMs}-${idx}`,
        cat,
        label: eventLabel(cat),
        variant: (cat === 'bits'
          ? 'amber'
          : cat === 'raid'
            ? 'live'
            : cat === 'sub' || cat === 'gift'
              ? 'mint'
              : 'neutral') as 'amber' | 'live' | 'mint' | 'neutral',
      };
    })
  );

  function eventLabel(cat: ReturnType<typeof classifyEvent>): string {
    switch (cat) {
      case 'bits':
        return 'BITS';
      case 'gift':
        return 'REGALO';
      case 'sub':
        return 'SUB';
      case 'raid':
        return 'RAID';
      default:
        return 'SISTEMA';
    }
  }
</script>

<aside class="chat-pane" aria-label="Panel de chat">
  <!-- Channel Tab Bar -->
  <div class="tab-bar">
    <div class="tab-scroll" role="tablist" aria-label="Canales de chat">
      {#each tabItems as item (item.ch)}
        <div
          class="ch-tab {item.isActive ? 'is-active' : ''}"
          role="presentation"
        >
          <button
            type="button"
            role="tab"
            aria-selected={item.isActive}
            class="ch-tab-main"
            onclick={() => chatStore.setActiveChannel(item.ch)}
          >
            {#if item.isLive}
              <span class="live-dot" title="En directo" aria-hidden="true"></span>
            {/if}
            <span class="ch-tab-name truncate">#{item.ch}</span>
            {#if !item.isActive && item.unread > 0}
              <span class="unread-badge mono">{item.unread > 99 ? '99+' : item.unread}</span>
            {/if}
          </button>
          <button
            type="button"
            class="ch-tab-close"
            title="Cerrar #{item.ch}"
            aria-label="Cerrar #{item.ch}"
            onclick={() => chatStore.partChannel(item.ch)}
          >
            <Icon name="X" size={11} strokeWidth={1.9} />
          </button>
        </div>
      {/each}
      {#if tabItems.length === 0}
        <span class="tab-empty-label">Canales de chat</span>
      {/if}
    </div>

    <div class="join-wrap">
      <button
        type="button"
        class="tab-add-btn {showJoinPop ? 'is-active' : ''}"
        title="Unirse a un canal"
        aria-label="Unirse a un canal"
        onclick={toggleJoinPop}
      >
        <Icon name="Plus" size={14} strokeWidth={1.9} />
      </button>

      {#if showJoinPop}
        <form
          class="join-popover anim-modal-in"
          onsubmit={(e) => {
            e.preventDefault();
            void submitJoin(joinDraft);
          }}
        >
          <input
            bind:this={joinInputEl}
            bind:value={joinDraft}
            type="text"
            class="sh-input join-input"
            placeholder="Canal (ej. ibai)"
            aria-label="Nombre del canal"
            onkeydown={(e) => {
              if (e.key === 'Escape') showJoinPop = false;
            }}
          />
          <Button variant="primary" size="sm" type="submit" disabled={!normalizeLogin(joinDraft)}>
            Unir
          </Button>
        </form>
      {/if}
    </div>
  </div>

  <!-- Header Toolbar -->
  <div class="header-bar">
    <SegmentedControl
      options={TAB_OPTIONS}
      value={activeTab}
      onchange={(v) => chatStore.setActiveTab(v)}
      size="sm"
      ariaLabel="Sección del panel de chat"
    />

    <div class="header-actions">
      <button
        type="button"
        class="hdr-btn {showSearch || chatStore.filterQuery ? 'is-active' : ''}"
        title="Buscar en el chat"
        aria-label="Buscar en el chat"
        onclick={toggleSearch}
      >
        <Icon name="Search" size={14} strokeWidth={1.75} />
      </button>

      {#if hasChatterino}
        <button
          type="button"
          class="hdr-btn"
          title="Abrir chat emergente (Chatterino)"
          aria-label="Abrir chat emergente"
          disabled={!activeChannel}
          onclick={openChatterinoPopout}
        >
          <Icon name="ExternalLink" size={14} strokeWidth={1.75} />
        </button>
      {/if}

      <button
        type="button"
        class="hdr-btn"
        title="Ocultar panel de chat"
        aria-label="Ocultar panel de chat"
        onclick={() => appStore.toggleChatPanel()}
      >
        <Icon name="PanelRightClose" size={14} strokeWidth={1.75} />
      </button>
    </div>
  </div>

  {#if showSearch}
    <div class="search-strip">
      <Icon name="Search" size={12} strokeWidth={1.75} class="search-strip-icon" />
      <input
        bind:this={searchInputEl}
        value={chatStore.filterQuery}
        oninput={(e) => chatStore.setFilterQuery((e.currentTarget as HTMLInputElement).value)}
        type="text"
        class="sh-input search-strip-input"
        placeholder="Filtrar mensajes o usuarios..."
        aria-label="Filtrar mensajes"
        onkeydown={(e) => {
          if (e.key === 'Escape') toggleSearch();
        }}
      />
      {#if chatStore.filterQuery}
        <button
          type="button"
          class="search-clear"
          aria-label="Limpiar filtro"
          onclick={() => chatStore.setFilterQuery('')}
        >
          <Icon name="X" size={12} strokeWidth={1.75} />
        </button>
      {/if}
    </div>
  {/if}

  <!-- Body -->
  {#if channels.length === 0 || !activeChannel}
    <div class="empty-state">
      <div class="empty-icon-wrap">
        <Icon name="MessageSquare" size={22} strokeWidth={1.6} />
      </div>
      <h3 class="empty-heading">Sin canales abiertos</h3>
      <p class="empty-copy">
        Abre un canal para seguir mensajes, eventos y recompensas en tiempo real.
      </p>

      {#if appStore.player.active && appStore.player.channel && !appStore.player.isVod}
        <Button
          variant="primary"
          size="md"
          onclick={() => submitJoin(appStore.player.channel)}
        >
          {#snippet icon()}<Icon name="Hash" size={13} strokeWidth={1.9} />{/snippet}
          Unirse a #{appStore.player.channel}
        </Button>
      {/if}

      <form
        class="empty-join-form"
        onsubmit={(e) => {
          e.preventDefault();
          void submitJoin(emptyJoinDraft);
        }}
      >
        <input
          bind:value={emptyJoinDraft}
          type="text"
          class="sh-input empty-join-input"
          placeholder="Escribe un canal..."
          aria-label="Unirse a canal"
        />
        <Button variant="secondary" size="md" type="submit" disabled={!normalizeLogin(emptyJoinDraft)}>
          Entrar
        </Button>
      </form>
    </div>
  {:else if activeTab === 'chat'}
    <ChatMessages />
    <ChatInput onOpenChatterino={hasChatterino ? openChatterinoPopout : undefined} />
  {:else if activeTab === 'events'}
    <div class="events-scroll">
      {#if activeEvents.length === 0}
        <div class="sub-empty">
          <Icon name="Sparkles" size={20} strokeWidth={1.6} />
          <p class="sub-empty-title">Sin eventos aún</p>
          <p class="sub-empty-copy">Subs, regalos, raids, bits y avisos de #{activeChannel} aparecerán aquí.</p>
        </div>
      {:else}
        {#each eventItems as item (item.key)}
          <div class="event-row cat-{item.cat}">
            <div class="event-top">
              <Badge variant={item.variant} compact>
                {item.label}
              </Badge>
              {#if item.ev.bits > 0}
                <span class="event-bits mono">
                  <Icon name="Sparkles" size={10} strokeWidth={2} />
                  {item.ev.bits}
                </span>
              {/if}
              <span class="event-time mono">{formatClock(item.ev.atMs)}</span>
            </div>
            {#if item.ev.display || item.ev.login}
              <span class="event-author">{item.ev.display || item.ev.login}</span>
            {/if}
            <p class="event-text selectable">{item.ev.text}</p>
          </div>
        {/each}
      {/if}
    </div>
  {:else if activeTab === 'stats'}
    <div class="stats-scroll">
      <div class="stats-grid">
        <div class="stat-card">
          <span class="stat-label"><Icon name="MessageSquare" size={12} strokeWidth={1.75} /> Mensajes</span>
          <span class="stat-value mono">{formatNumber(activeStats?.totalMessages ?? 0)}</span>
        </div>
        <div class="stat-card">
          <span class="stat-label"><Icon name="Users" size={12} strokeWidth={1.75} /> Usuarios</span>
          <span class="stat-value mono">{formatNumber(uniqueUserCount)}</span>
        </div>
        <div class="stat-card">
          <span class="stat-label"><Icon name="Zap" size={12} strokeWidth={1.75} /> Subs</span>
          <span class="stat-value mono">{formatNumber(eventBreakdown.subs)}</span>
        </div>
        <div class="stat-card">
          <span class="stat-label"><Icon name="Gift" size={12} strokeWidth={1.75} /> Regalos</span>
          <span class="stat-value mono">{formatNumber(eventBreakdown.gifts)}</span>
        </div>
        <div class="stat-card">
          <span class="stat-label"><Icon name="Radio" size={12} strokeWidth={1.75} /> Raids</span>
          <span class="stat-value mono">{formatNumber(eventBreakdown.raids)}</span>
        </div>
        <div class="stat-card is-gold">
          <span class="stat-label"><Icon name="Sparkles" size={12} strokeWidth={1.75} /> Bits</span>
          <span class="stat-value mono">{formatNumber(activeStats?.totalBits ?? 0)}</span>
        </div>
      </div>

      {#if topChatters.length > 0}
        <div class="top-chatters">
          <span class="section-label">Más activos</span>
          <div class="chatter-list">
            {#each topChatters as [login, count], rank (login)}
              <div class="chatter-row">
                <span class="chatter-rank mono">{rank + 1}</span>
                <span class="chatter-name truncate">{login}</span>
                <span class="chatter-count mono">{formatNumber(count)}</span>
              </div>
            {/each}
          </div>
        </div>
      {/if}
    </div>
  {/if}

  <!-- Footer Points Pill + Claimable Chest -->
  <div class="chat-footer">
    {#if pointsOpen && activeChannel}
      <PointsRewardsPopup
        channel={activeChannel}
        onClose={() => (appStore.pointsPopupOpen = false)}
      />
    {/if}

    <button
      type="button"
      class="points-pill {pointsOpen ? 'is-active' : ''}"
      disabled={!activeChannel}
      onclick={togglePointsPopup}
      title="Ver puntos y recompensas del canal"
    >
      <Icon name="Gem" size={13} strokeWidth={1.85} class="pill-gem" />
      <span class="pill-val mono">
        {activeBalance !== null ? formatPoints(activeBalance) : '—'}
      </span>
      <span class="pill-label">Puntos</span>
      {#if appStore.mining.running}
        <span class="mining-dot" title="Minería activa" aria-hidden="true"></span>
      {/if}
    </button>

    {#if claimableChest}
      <button
        type="button"
        class="chest-pill"
        disabled={claimingChest}
        onclick={quickClaimChest}
        title="Reclamar cofre de bonificación (+{claimableChest.points})"
      >
        <Icon name="Gift" size={13} strokeWidth={1.9} />
        <span class="mono">+{claimableChest.points}</span>
      </button>
    {/if}

    <span
      class="conn-indicator {chatStore.connected ? 'is-ok' : ''}"
      title={chatStore.connected ? 'Chat conectado' : 'Desconectado'}
    >
      {chatStore.connected ? 'IRC' : 'OFF'}
    </span>
  </div>
</aside>

<style>
  .chat-pane {
    position: relative;
    display: flex;
    flex-direction: column;
    width: 100%;
    height: 100%;
    min-width: 0;
    min-height: 0;
    background-color: var(--surface);
    color: var(--text);
    overflow: hidden;
  }

  /* Channel Tab Bar */
  .tab-bar {
    display: flex;
    align-items: center;
    height: 34px;
    padding: 0 6px;
    gap: 4px;
    background-color: var(--surface-2);
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
  }

  .tab-scroll {
    display: flex;
    align-items: center;
    gap: 3px;
    flex: 1;
    min-width: 0;
    overflow-x: auto;
    overflow-y: hidden;
    scrollbar-width: none;
  }

  .tab-scroll::-webkit-scrollbar {
    display: none;
  }

  .ch-tab {
    display: inline-flex;
    align-items: center;
    height: 24px;
    max-width: 140px;
    border-radius: var(--radius-chip);
    border: 1px solid transparent;
    background-color: transparent;
    color: var(--muted);
    flex-shrink: 0;
    transition: background-color var(--dur-fast) var(--ease-ui), color var(--dur-fast) var(--ease-ui), border-color var(--dur-fast) var(--ease-ui);
  }

  .ch-tab:hover {
    background-color: var(--surface-3);
    color: var(--text);
  }

  .ch-tab.is-active {
    background-color: var(--surface);
    border-color: var(--border-2);
    color: var(--text);
  }

  .ch-tab-main {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 100%;
    padding: 0 4px 0 8px;
    min-width: 0;
    font-size: 11.5px;
    font-weight: 600;
  }

  .live-dot {
    width: 6px;
    height: 6px;
    border-radius: 999px;
    background-color: var(--red);
    flex-shrink: 0;
  }

  .ch-tab-name {
    min-width: 0;
  }

  .tab-empty-label {
    align-self: center;
    padding: 0 6px;
    font-size: 11.5px;
    color: var(--dim);
  }

  .unread-badge {
    padding: 0 4px;
    border-radius: 999px;
    background-color: var(--accent);
    color: var(--on-accent);
    font-size: 9px;
    font-weight: 700;
    line-height: 14px;
  }

  .ch-tab-close {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 18px;
    height: 18px;
    margin-right: 3px;
    border-radius: 4px;
    color: var(--dim);
    flex-shrink: 0;
  }

  .ch-tab-close:hover {
    background-color: var(--surface-3);
    color: var(--text);
  }

  .join-wrap {
    position: relative;
    flex-shrink: 0;
  }

  .tab-add-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    border-radius: var(--radius-chip);
    border: 1px solid var(--border);
    background-color: var(--surface);
    color: var(--muted);
  }

  .tab-add-btn:hover,
  .tab-add-btn.is-active {
    color: var(--text);
    border-color: var(--accent);
  }

  .join-popover {
    position: absolute;
    top: calc(100% + 6px);
    right: 0;
    z-index: var(--z-popover);
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 7px;
    border-radius: var(--radius-control);
    background-color: var(--surface);
    border: 1px solid var(--border-2);
    box-shadow: 0 10px 24px rgba(0, 0, 0, 0.42);
  }

  .join-input {
    width: 148px;
    height: 26px;
    font-size: 12px;
  }

  /* Header Toolbar */
  .header-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    padding: 6px 8px;
    border-bottom: 1px solid var(--border);
    background-color: var(--surface);
    flex-shrink: 0;
  }

  .header-actions {
    display: flex;
    align-items: center;
    gap: 2px;
    flex-shrink: 0;
  }

  .hdr-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 26px;
    height: 26px;
    border-radius: var(--radius-chip);
    color: var(--muted);
    transition: background-color var(--dur-fast) var(--ease-ui), color var(--dur-fast) var(--ease-ui);
  }

  .hdr-btn:hover:not(:disabled) {
    background-color: var(--surface-2);
    color: var(--text);
  }

  .hdr-btn.is-active {
    background-color: var(--accent-weak);
    color: var(--accent);
  }

  .hdr-btn:disabled {
    opacity: 0.4;
  }

  /* Search strip */
  .search-strip {
    position: relative;
    display: flex;
    align-items: center;
    padding: 6px 8px;
    border-bottom: 1px solid var(--border);
    background-color: var(--surface-2);
    flex-shrink: 0;
  }

  .search-strip :global(.search-strip-icon) {
    position: absolute;
    left: 16px;
    color: var(--dim);
    pointer-events: none;
  }

  .search-strip-input {
    width: 100%;
    height: 26px;
    padding: 0 26px 0 26px;
    font-size: 11.5px;
    background-color: var(--surface);
  }

  .search-clear {
    position: absolute;
    right: 14px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 18px;
    height: 18px;
    border-radius: 4px;
    color: var(--dim);
  }

  .search-clear:hover {
    color: var(--text);
  }

  /* Empty State */
  .empty-state {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    padding: 24px 20px;
    text-align: center;
  }

  .empty-icon-wrap {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 44px;
    height: 44px;
    border-radius: var(--radius-card);
    background-color: var(--surface-2);
    border: 1px solid var(--border);
    color: var(--dim);
  }

  .empty-heading {
    font-size: 14px;
    font-weight: 700;
    color: var(--text);
  }

  .empty-copy {
    font-size: 12px;
    color: var(--muted);
    max-width: 240px;
    line-height: 1.45;
  }

  .empty-join-form {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    max-width: 250px;
    margin-top: 4px;
  }

  .empty-join-input {
    flex: 1;
    min-width: 0;
    height: 30px;
  }

  /* Events Tab */
  .events-scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 8px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .sub-empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    height: 100%;
    min-height: 180px;
    padding: 20px;
    text-align: center;
    color: var(--dim);
  }

  .sub-empty-title {
    font-size: 12.5px;
    font-weight: 600;
    color: var(--muted);
  }

  .sub-empty-copy {
    font-size: 11.5px;
    color: var(--dim);
    max-width: 230px;
  }

  .event-row {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 8px 9px;
    border-radius: var(--radius-control);
    background-color: var(--surface-2);
    border: 1px solid var(--border);
    border-left-width: 2px;
  }

  .event-row.cat-bits {
    border-left-color: var(--gold);
  }

  .event-row.cat-sub,
  .event-row.cat-gift {
    border-left-color: var(--green);
  }

  .event-row.cat-raid {
    border-left-color: var(--red);
  }

  .event-top {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .event-bits {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    font-size: 10.5px;
    font-weight: 700;
    color: var(--gold);
  }

  .event-time {
    margin-left: auto;
    font-size: 10px;
    color: var(--dim);
  }

  .event-author {
    font-size: 12px;
    font-weight: 700;
    color: var(--text);
  }

  .event-text {
    font-size: 12px;
    color: var(--muted);
    overflow-wrap: anywhere;
  }

  /* Stats Tab */
  .stats-scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 10px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .stats-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }

  .stat-card {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 10px;
    border-radius: var(--radius-control);
    background-color: var(--surface-2);
    border: 1px solid var(--border);
  }

  .stat-card.is-gold .stat-value {
    color: var(--gold);
  }

  .stat-label {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: 11px;
    color: var(--muted);
    font-weight: 500;
  }

  .stat-value {
    font-size: 20px;
    font-weight: 700;
    color: var(--text);
    line-height: 1.1;
  }

  .top-chatters {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .section-label {
    font-size: 10.5px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--dim);
  }

  .chatter-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .chatter-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px;
    border-radius: var(--radius-chip);
    background-color: var(--surface-2);
    border: 1px solid var(--border);
    font-size: 12px;
  }

  .chatter-rank {
    width: 14px;
    font-size: 10.5px;
    color: var(--dim);
    text-align: center;
  }

  .chatter-name {
    flex: 1;
    min-width: 0;
    font-weight: 600;
    color: var(--text);
  }

  .chatter-count {
    font-size: 11px;
    color: var(--accent);
    font-weight: 700;
  }

  /* Footer Points Bar */
  .chat-footer {
    position: relative;
    display: flex;
    align-items: center;
    gap: 6px;
    height: 36px;
    padding: 0 10px;
    background-color: var(--surface-2);
    border-top: 1px solid var(--border);
    flex-shrink: 0;
  }

  .points-pill {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 24px;
    padding: 0 9px;
    border-radius: 999px;
    background-color: var(--surface);
    border: 1px solid var(--border);
    color: var(--text);
    font-size: 11.5px;
    font-weight: 600;
    transition: border-color var(--dur-fast) var(--ease-ui), background-color var(--dur-fast) var(--ease-ui);
  }

  .points-pill:hover:not(:disabled),
  .points-pill.is-active {
    border-color: var(--gold);
    background-color: var(--gold-weak);
  }

  .points-pill:disabled {
    opacity: 0.45;
  }

  .points-pill :global(.pill-gem) {
    color: var(--gold);
  }

  .pill-val {
    font-weight: 700;
    color: var(--gold);
  }

  .pill-label {
    color: var(--muted);
    font-size: 11px;
  }

  .mining-dot {
    width: 6px;
    height: 6px;
    border-radius: 999px;
    background-color: var(--green);
    animation: sh-live-pulse 1.8s ease-in-out infinite;
  }

  .chest-pill {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 24px;
    padding: 0 8px;
    border-radius: 999px;
    background-color: var(--gold-weak);
    border: 1px solid rgba(251, 191, 36, 0.5);
    color: var(--gold);
    font-size: 11px;
    font-weight: 700;
    transition: filter var(--dur-fast) var(--ease-ui);
  }

  .chest-pill:hover:not(:disabled) {
    filter: brightness(1.1);
  }

  .conn-indicator {
    margin-left: auto;
    font-family: var(--font-mono);
    font-size: 9.5px;
    font-weight: 700;
    letter-spacing: 0.05em;
    color: var(--dim);
  }

  .conn-indicator.is-ok {
    color: var(--green);
  }
</style>
