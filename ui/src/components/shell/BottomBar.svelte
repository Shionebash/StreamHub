<script lang="ts">
  import { Icon } from '../icons';
  import { appStore } from '../../lib/store.svelte';
  import Badge from '../ui/Badge.svelte';
  import Button from '../ui/Button.svelte';

  let showEmbeddedBanner = $derived(appStore.player.active && appStore.activeTab !== 'player');
  let showExternal = $derived(appStore.activeExternalCount > 0);
  let visible = $derived(showEmbeddedBanner || showExternal);
</script>

{#if visible}
  <footer class="bottom-bar" aria-label="Reproducción activa">
    <div class="bar-left">
      {#if showEmbeddedBanner}
        <button
          type="button"
          class="embedded-pill"
          onclick={() => appStore.setTab('player')}
          title="Volver al reproductor"
        >
          <Badge variant={appStore.player.isVod ? 'vod' : 'live'} compact>
            {appStore.player.isVod ? 'VOD' : 'LIVE'}
          </Badge>
          <Icon name="Play" size={11} strokeWidth={2.2} />
          <span class="pill-name truncate">{appStore.player.channel}</span>
          <span class="pill-hint">Volver al reproductor</span>
        </button>
      {/if}

      {#if showExternal}
        <div class="external-list">
          <span class="ext-heading">
            <Icon name="MonitorPlay" size={13} strokeWidth={1.75} />
            <span>Externos</span>
          </span>
          {#each appStore.running.external as ch (ch)}
            <span class="ext-chip">
              <span class="ext-dot" aria-hidden="true"></span>
              <span class="truncate">{ch}</span>
              <button
                type="button"
                class="ext-stop"
                title="Detener {ch}"
                aria-label="Detener {ch}"
                onclick={() => appStore.stopExternal(ch)}
              >
                <Icon name="X" size={11} strokeWidth={2} />
              </button>
            </span>
          {/each}
          {#each appStore.running.media as media (media)}
            <span class="ext-chip is-media">
              <span class="truncate">{media}</span>
            </span>
          {/each}
        </div>
      {/if}
    </div>

    <div class="bar-right">
      {#if showEmbeddedBanner}
        <Button size="sm" variant="ghost" onclick={() => appStore.stopEmbedded()}>
          {#snippet icon()}<Icon name="Square" size={11} strokeWidth={2} />{/snippet}
          Detener
        </Button>
      {/if}
      {#if showExternal}
        <Button size="sm" variant="danger" onclick={() => appStore.stopAllExternal()}>
          {#snippet icon()}<Icon name="Square" size={11} strokeWidth={2} />{/snippet}
          Detener todo ({appStore.activeExternalCount})
        </Button>
      {/if}
    </div>
  </footer>
{/if}

<style>
  .bottom-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-height: 36px;
    padding: 4px 12px;
    background-color: var(--surface);
    border-top: 1px solid var(--border);
    flex-shrink: 0;
    z-index: var(--z-chrome);
  }

  .bar-left {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
    flex: 1;
    overflow-x: auto;
  }

  .embedded-pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 26px;
    padding: 0 9px 0 4px;
    border-radius: var(--radius-chip);
    border: 1px solid var(--accent-mid);
    background-color: var(--accent-weak);
    color: var(--text);
    font-size: 12px;
    font-weight: 600;
    flex-shrink: 0;
    transition: background-color var(--dur-fast) var(--ease-ui);
  }

  .embedded-pill:hover {
    background-color: var(--accent-mid);
  }

  .pill-name {
    max-width: 160px;
  }

  .pill-hint {
    font-size: 11px;
    font-weight: 500;
    color: var(--muted);
  }

  .external-list {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .ext-heading {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 11px;
    font-weight: 600;
    color: var(--muted);
    flex-shrink: 0;
  }

  .ext-chip {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 24px;
    padding: 0 4px 0 8px;
    border-radius: var(--radius-chip);
    border: 1px solid var(--border);
    background-color: var(--surface-2);
    color: var(--text);
    font-size: 11.5px;
    font-weight: 500;
    max-width: 150px;
    flex-shrink: 0;
  }

  .ext-chip.is-media {
    padding-right: 8px;
    color: var(--muted);
  }

  .ext-dot {
    width: 6px;
    height: 6px;
    border-radius: 999px;
    background-color: var(--green);
    flex-shrink: 0;
  }

  .ext-stop {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 18px;
    height: 18px;
    border-radius: 4px;
    color: var(--muted);
    transition: background-color var(--dur-fast) var(--ease-ui), color var(--dur-fast) var(--ease-ui);
  }

  .ext-stop:hover {
    background-color: var(--red-weak);
    color: var(--red);
  }

  .bar-right {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
  }
</style>
