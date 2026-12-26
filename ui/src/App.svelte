<script lang="ts">
  import { onMount } from 'svelte';
  import { Icon } from './components/icons';
  import { appStore } from './lib/store.svelte';
  import { attachShortcuts } from './lib/shortcuts';
  import BroadcastRail from './components/shell/BroadcastRail.svelte';
  import TopBar from './components/shell/TopBar.svelte';
  import BottomBar from './components/shell/BottomBar.svelte';
  import QuickSearchModal from './components/shell/QuickSearchModal.svelte';
  import LogsModal from './components/shell/LogsModal.svelte';
  import ToastStack from './components/shell/ToastStack.svelte';
  import Spinner from './components/ui/Spinner.svelte';

  // Wave 3 owned views & chat pane (zero-prop components reading appStore / chatStore)
  import PlayerView from './views/PlayerView.svelte';
  import QueueView from './views/QueueView.svelte';
  import FavoritesView from './views/FavoritesView.svelte';
  import FollowedView from './views/FollowedView.svelte';
  import ExploreView from './views/ExploreView.svelte';
  import ChannelView from './views/ChannelView.svelte';
  import SettingsView from './views/SettingsView.svelte';
  import ChatPane from './components/chat/ChatPane.svelte';

  let chatDragging = $state(false);

  onMount(() => {
    void appStore.init();
    const detachShortcuts = attachShortcuts();
    return () => {
      detachShortcuts();
      appStore.dispose();
    };
  });

  function startChatResize(e: PointerEvent) {
    e.preventDefault();
    chatDragging = true;
    const startX = e.clientX;
    const startW = appStore.config.chat_width || 300;
    const target = e.currentTarget as HTMLElement;
    target.setPointerCapture(e.pointerId);

    const onMove = (ev: PointerEvent) => {
      // Dragging left widens the right-side chat pane.
      appStore.setChatWidth(startW + (startX - ev.clientX), false);
    };
    const onUp = (ev: PointerEvent) => {
      chatDragging = false;
      target.releasePointerCapture(ev.pointerId);
      target.removeEventListener('pointermove', onMove);
      target.removeEventListener('pointerup', onUp);
      appStore.setChatWidth(startW + (startX - ev.clientX), true);
    };

    target.addEventListener('pointermove', onMove);
    target.addEventListener('pointerup', onUp);
  }
</script>

<div class="app-shell {appStore.isFullscreen ? 'is-fullscreen' : ''}">
  {#if !appStore.isFullscreen}
    <BroadcastRail />
  {/if}

  <div class="workspace-col">
    {#if !appStore.isFullscreen}
      <TopBar />
    {/if}

    {#if appStore.initError}
      <div class="init-banner" role="alert">
        <Icon name="CircleAlert" size={14} strokeWidth={2} />
        <span class="truncate">No se pudo conectar al backend: {appStore.initError}</span>
      </div>
    {/if}

    <div class="stage-row">
      <main
        class="central-stage {appStore.activeTab === 'player' ? 'is-player' : ''} {appStore.isFullscreen ? 'is-fullscreen' : ''}"
      >
        {#if appStore.loading}
          <div class="boot-loading">
            <Spinner size={22} color="var(--accent)" label="Iniciando StreamHub" />
            <span class="boot-label">Iniciando StreamHub...</span>
          </div>
        {:else}
          {#key appStore.activeTab}
            <div class="view-frame anim-tab-fade">
              {#if appStore.activeTab === 'player'}
                <PlayerView />
              {:else if appStore.activeTab === 'queue'}
                <QueueView />
              {:else if appStore.activeTab === 'favorites'}
                <FavoritesView />
              {:else if appStore.activeTab === 'followed'}
                <FollowedView />
              {:else if appStore.activeTab === 'explore'}
                <ExploreView />
              {:else if appStore.activeTab === 'channel'}
                <ChannelView />
              {:else if appStore.activeTab === 'settings'}
                <SettingsView />
              {/if}
            </div>
          {/key}
        {/if}
      </main>

      {#if appStore.chatPanelOpen && !appStore.isFullscreen}
        <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
        <div
          class="resize-handle-x chat-resizer {chatDragging ? 'dragging' : ''}"
          role="separator"
          aria-orientation="vertical"
          aria-label="Redimensionar panel de chat"
          onpointerdown={startChatResize}
        ></div>
        <aside class="chat-dock" aria-label="Chat">
          <ChatPane />
        </aside>
      {/if}
    </div>

    {#if !appStore.isFullscreen}
      <BottomBar />
    {/if}
  </div>
</div>

<QuickSearchModal />
<LogsModal />
<ToastStack />

<style>
  .app-shell {
    display: flex;
    width: 100%;
    height: 100%;
    overflow: hidden;
    background-color: var(--bg);
    color: var(--text);
  }

  .workspace-col {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
  }

  .init-banner {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 14px;
    background-color: var(--red-weak);
    border-bottom: 1px solid rgba(232, 69, 44, 0.4);
    color: var(--red);
    font-size: 12px;
    font-weight: 500;
    flex-shrink: 0;
  }

  .stage-row {
    display: flex;
    flex: 1;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
  }

  .central-stage {
    position: relative;
    flex: 1;
    min-width: 0;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
    background-color: var(--bg);
    padding: var(--space-lg) var(--space-xl);
    z-index: var(--z-stage);
  }

  .central-stage.is-player {
    overflow-y: auto;
    padding: 10px 14px;
    background-color: var(--bg);
  }

  .central-stage.is-fullscreen {
    padding: 0;
    overflow: hidden;
  }

  .view-frame {
    width: 100%;
    min-height: 100%;
    display: flex;
    flex-direction: column;
  }

  .central-stage.is-player .view-frame {
    height: 100%;
  }

  .boot-loading {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 12px;
    width: 100%;
    height: 100%;
    min-height: 240px;
  }

  .boot-label {
    font-size: 12.5px;
    color: var(--muted);
  }

  .chat-dock {
    display: flex;
    flex-direction: column;
    width: var(--chat-width);
    min-width: 260px;
    max-width: min(42vw, 460px);
    height: 100%;
    flex-shrink: 0;
    background-color: var(--surface);
    border-left: 1px solid var(--border);
    overflow: hidden;
  }
</style>
