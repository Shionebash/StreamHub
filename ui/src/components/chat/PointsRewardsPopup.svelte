<script lang="ts">
  import { onMount } from 'svelte';
  import { Icon } from '../icons';
  import { appStore } from '../../lib/store.svelte';
  import { ipc } from '../../lib/ipc';
  import { formatNumber, formatPoints } from '../../lib/format';
  import Badge from '../ui/Badge.svelte';
  import Button from '../ui/Button.svelte';
  import Spinner from '../ui/Spinner.svelte';
  import type { Chest, CustomReward } from '../../lib/types';

  interface Props {
    channel: string;
    onClose: () => void;
  }

  let { channel, onClose }: Props = $props();

  let refreshing = $state(false);
  let claimingIds = $state<Record<string, boolean>>({});
  let redeemingId = $state<string | null>(null);
  let expandedRewardId = $state<string | null>(null);
  let rewardInput = $state('');

  let chKey = $derived(channel.toLowerCase());
  let ctx = $derived(appStore.mining.contexts[chKey] ?? null);
  let balance = $derived(
    ctx?.balance ?? appStore.mining.points[chKey] ?? null
  );
  let pointsName = $derived(ctx?.points_name || 'Puntos del canal');
  let rewards = $derived(ctx?.rewards ?? []);

  let channelChests = $derived.by<Chest[]>(() => {
    const direct = appStore.mining.chests.filter((c) => c.channel.toLowerCase() === chKey);
    if (
      ctx?.available_claim_id &&
      !direct.some((c) => c.claim_id === ctx.available_claim_id)
    ) {
      return [
        ...direct,
        {
          channel: chKey,
          channel_id: ctx.channel_id,
          claim_id: ctx.available_claim_id,
          points: 50,
        },
      ];
    }
    return direct;
  });

  let otherChests = $derived(
    appStore.mining.chests.filter((c) => c.channel.toLowerCase() !== chKey)
  );

  onMount(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.stopPropagation();
        onClose();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  });

  async function refreshChannel() {
    if (refreshing || !chKey) return;
    refreshing = true;
    try {
      await ipc.miningRefreshChannel(chKey);
    } catch (err) {
      appStore.showToast(
        err instanceof Error ? err.message : 'No se pudieron actualizar los puntos',
        'error'
      );
    } finally {
      setTimeout(() => (refreshing = false), 400);
    }
  }

  async function claimChest(chest: Chest) {
    if (claimingIds[chest.claim_id]) return;
    claimingIds = { ...claimingIds, [chest.claim_id]: true };
    try {
      await ipc.miningClaimChest(chest.channel, chest.channel_id, chest.claim_id);
      appStore.showToast(`Reclamando cofre (+${chest.points}) en #${chest.channel}`, 'success');
    } catch (err) {
      appStore.showToast(
        err instanceof Error ? err.message : 'Error al reclamar cofre',
        'error'
      );
    } finally {
      const next = { ...claimingIds };
      delete next[chest.claim_id];
      claimingIds = next;
    }
  }

  async function startMining() {
    try {
      await ipc.miningStart();
    } catch (err) {
      appStore.showToast(
        err instanceof Error ? err.message : 'No se pudo iniciar la minería',
        'error'
      );
    }
  }

  function isDisabledReward(reward: CustomReward): boolean {
    if (!reward.is_enabled || reward.is_paused || !reward.is_in_stock) return true;
    if (balance !== null && balance < reward.cost) return true;
    return false;
  }

  function statusLabel(reward: CustomReward): string | null {
    if (!reward.is_enabled) return 'Desactivada';
    if (reward.is_paused) return 'Pausada';
    if (!reward.is_in_stock) return 'Agotada';
    if (balance !== null && balance < reward.cost) return 'Saldo insuf.';
    return null;
  }

  let rewardItems = $derived.by(() =>
    rewards.map((reward) => ({
      reward,
      disabled: isDisabledReward(reward),
      status: statusLabel(reward),
      expanded: expandedRewardId === reward.id,
    }))
  );

  async function handleRedeemClick(reward: CustomReward) {
    if (!ctx || isDisabledReward(reward) || redeemingId) return;
    if (reward.is_user_input_required && expandedRewardId !== reward.id) {
      expandedRewardId = reward.id;
      rewardInput = '';
      return;
    }
    const text = reward.is_user_input_required ? rewardInput.trim() : null;
    if (reward.is_user_input_required && !text) {
      appStore.showToast('Escribe un mensaje para canjear esta recompensa', 'info');
      return;
    }
    redeemingId = reward.id;
    try {
      await ipc.miningRedeemReward(ctx.channel_id, reward.id, text);
      appStore.showToast(`Canjeando «${reward.title}»`, 'success');
      expandedRewardId = null;
      rewardInput = '';
    } catch (err) {
      appStore.showToast(
        err instanceof Error ? err.message : 'Error al canjear recompensa',
        'error'
      );
    } finally {
      redeemingId = null;
    }
  }
</script>

<div class="points-popover anim-modal-in" role="dialog" aria-label="Puntos y recompensas del canal">
  <div class="pop-head">
    <div class="head-left">
      <Icon name="Gem" size={14} strokeWidth={1.75} class="gem-icon" />
      <div class="head-titles">
        <span class="head-name truncate">{pointsName}</span>
        <span class="head-ch mono">#{chKey}</span>
      </div>
    </div>

    <div class="head-actions">
      <button
        type="button"
        class="icon-action"
        title="Actualizar puntos y recompensas"
        aria-label="Actualizar puntos y recompensas"
        disabled={!appStore.mining.running || refreshing}
        onclick={refreshChannel}
      >
        <Icon name="RefreshCw" size={13} strokeWidth={1.75} class={refreshing ? 'spin' : ''} />
      </button>
      <button type="button" class="icon-action" title="Cerrar" aria-label="Cerrar" onclick={onClose}>
        <Icon name="X" size={14} strokeWidth={1.75} />
      </button>
    </div>
  </div>

  <div class="balance-band">
    <span class="balance-label">Saldo disponible</span>
    <span class="balance-value mono">
      {balance !== null ? formatNumber(balance) : '—'}
    </span>
  </div>

  <div class="pop-scroll">
    {#if !appStore.mining.hasToken}
      <div class="notice-card">
        <Icon name="KeyRound" size={15} strokeWidth={1.75} />
        <p>Conecta tu sesión de puntos en Ajustes para reclamar cofres y canjear recompensas.</p>
        <Button
          variant="primary"
          size="sm"
          onclick={() => {
            onClose();
            appStore.setTab('settings');
          }}
        >
          Ir a Ajustes
        </Button>
      </div>
    {:else if !appStore.mining.running}
      <div class="notice-card">
        <p>El motor de puntos está detenido.</p>
        <Button variant="primary" size="sm" onclick={startMining}>
          {#snippet icon()}<Icon name="Play" size={12} strokeWidth={1.75} />{/snippet}
          Iniciar minería
        </Button>
      </div>
    {/if}

    {#if channelChests.length > 0}
      <div class="section-block">
        <span class="section-label">Cofres disponibles</span>
        {#each channelChests as chest (chest.claim_id)}
          <button
            type="button"
            class="chest-btn"
            disabled={Boolean(claimingIds[chest.claim_id])}
            onclick={() => claimChest(chest)}
          >
            <Icon name="Gift" size={14} strokeWidth={1.75} />
            <span class="chest-copy">Cofre de bonificación</span>
            <Badge variant="amber" compact>+{chest.points}</Badge>
          </button>
        {/each}
      </div>
    {/if}

    {#if otherChests.length > 0}
      <div class="section-block">
        <span class="section-label">Otros canales</span>
        {#each otherChests as chest (chest.claim_id)}
          <button
            type="button"
            class="chest-btn is-secondary"
            disabled={Boolean(claimingIds[chest.claim_id])}
            onclick={() => claimChest(chest)}
          >
            <Icon name="Gift" size={13} strokeWidth={1.75} />
            <span class="chest-copy truncate">#{chest.channel}</span>
            <Badge variant="amber" compact>+{chest.points}</Badge>
          </button>
        {/each}
      </div>
    {/if}

    <div class="section-block">
      <div class="section-head">
        <span class="section-label">Recompensas</span>
        <span class="section-count mono">{rewards.length}</span>
      </div>

      {#if rewards.length === 0}
        <p class="empty-rewards">
          No hay recompensas personalizadas cargadas para #{chKey}.
        </p>
      {:else}
        <div class="rewards-list">
          {#each rewardItems as item (item.reward.id)}
            <div class="reward-card {item.disabled ? 'is-disabled' : ''}">
              <div class="reward-top">
                <span
                  class="reward-swatch"
                  style:background-color={item.reward.background_color || 'var(--accent)'}
                  aria-hidden="true"
                ></span>
                <div class="reward-meta">
                  <div class="reward-title-row">
                    <span class="reward-title">{item.reward.title}</span>
                    <span class="reward-cost mono">
                      <Icon name="Gem" size={10} strokeWidth={1.75} />
                      {formatPoints(item.reward.cost)}
                    </span>
                  </div>
                  {#if item.reward.prompt}
                    <p class="reward-prompt">{item.reward.prompt}</p>
                  {/if}
                </div>
              </div>

              {#if item.expanded && item.reward.is_user_input_required}
                <form
                  class="reward-input-form"
                  onsubmit={(e) => {
                    e.preventDefault();
                    void handleRedeemClick(item.reward);
                  }}
                >
                  <input
                    type="text"
                    class="sh-input reward-text-input"
                    placeholder="Escribe el mensaje requerido..."
                    bind:value={rewardInput}
                    maxlength="500"
                  />
                  <div class="reward-form-actions">
                    <Button
                      variant="ghost"
                      size="sm"
                      onclick={() => {
                        expandedRewardId = null;
                        rewardInput = '';
                      }}
                    >
                      Cancelar
                    </Button>
                    <Button
                      variant="primary"
                      size="sm"
                      type="submit"
                      disabled={redeemingId === item.reward.id || !rewardInput.trim()}
                    >
                      {#if redeemingId === item.reward.id}
                        <Spinner size={12} />
                      {/if}
                      Confirmar
                    </Button>
                  </div>
                </form>
              {:else}
                <div class="reward-foot">
                  {#if item.status}
                    <Badge variant="neutral" compact>{item.status}</Badge>
                  {:else}
                    <span class="ready-dot">Disponible</span>
                  {/if}
                  <Button
                    variant={item.disabled ? 'secondary' : 'primary'}
                    size="sm"
                    disabled={item.disabled || redeemingId === item.reward.id}
                    onclick={() => handleRedeemClick(item.reward)}
                  >
                    {#if redeemingId === item.reward.id}
                      <Spinner size={12} />
                    {/if}
                    {item.reward.is_user_input_required ? 'Redactar' : 'Canjear'}
                  </Button>
                </div>
              {/if}
            </div>
          {/each}
        </div>
      {/if}
    </div>
  </div>
</div>

<style>
  .points-popover {
    position: absolute;
    bottom: calc(100% + 6px);
    left: 8px;
    right: 8px;
    max-height: 410px;
    z-index: var(--z-popover);
    display: flex;
    flex-direction: column;
    border-radius: var(--radius-card);
    background-color: var(--surface);
    border: 1px solid var(--border-2);
    box-shadow: 0 12px 28px rgba(0, 0, 0, 0.44);
    overflow: hidden;
  }

  .pop-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 9px 10px;
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
  }

  .head-left {
    display: flex;
    align-items: center;
    gap: 7px;
    min-width: 0;
  }

  .head-left :global(.gem-icon) {
    color: var(--gold);
    flex-shrink: 0;
  }

  .head-titles {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .head-name {
    font-size: 12px;
    font-weight: 700;
    color: var(--text);
    line-height: 1.2;
  }

  .head-ch {
    font-size: 10.5px;
    color: var(--dim);
  }

  .head-actions {
    display: flex;
    align-items: center;
    gap: 3px;
    flex-shrink: 0;
  }

  .icon-action {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    border-radius: 5px;
    color: var(--muted);
  }

  .icon-action:hover:not(:disabled) {
    background-color: var(--surface-2);
    color: var(--text);
  }

  .icon-action:disabled {
    opacity: 0.4;
  }

  .icon-action :global(.spin) {
    animation: sh-spin 0.72s linear infinite;
  }

  .balance-band {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    padding: 8px 12px;
    background-color: var(--surface-2);
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
  }

  .balance-label {
    font-size: 11px;
    color: var(--muted);
  }

  .balance-value {
    font-size: 17px;
    font-weight: 700;
    color: var(--gold);
    line-height: 1.1;
  }

  .pop-scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 10px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .notice-card {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 8px;
    padding: 10px;
    border-radius: var(--radius-control);
    background-color: var(--surface-2);
    border: 1px solid var(--border);
    font-size: 11.5px;
    color: var(--muted);
  }

  .section-block {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .section-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .section-label {
    font-size: 10.5px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--dim);
  }

  .section-count {
    font-size: 10.5px;
    color: var(--dim);
  }

  .chest-btn {
    display: flex;
    align-items: center;
    gap: 7px;
    width: 100%;
    padding: 7px 9px;
    border-radius: var(--radius-control);
    background-color: var(--gold-weak);
    border: 1px solid rgba(251, 191, 36, 0.42);
    color: var(--gold);
    font-size: 12px;
    font-weight: 600;
    transition: filter var(--dur-fast) var(--ease-ui);
  }

  .chest-btn.is-secondary {
    background-color: var(--surface-2);
    border-color: var(--border);
    color: var(--text);
  }

  .chest-btn:hover:not(:disabled) {
    filter: brightness(1.08);
  }

  .chest-copy {
    flex: 1;
    text-align: left;
  }

  .empty-rewards {
    font-size: 11.5px;
    color: var(--dim);
    padding: 8px 0;
  }

  .rewards-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .reward-card {
    display: flex;
    flex-direction: column;
    gap: 7px;
    padding: 8px;
    border-radius: var(--radius-control);
    background-color: var(--surface-2);
    border: 1px solid var(--border);
  }

  .reward-card.is-disabled {
    opacity: 0.65;
  }

  .reward-top {
    display: flex;
    gap: 8px;
    min-width: 0;
  }

  .reward-swatch {
    width: 6px;
    border-radius: 3px;
    flex-shrink: 0;
  }

  .reward-meta {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .reward-title-row {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 6px;
  }

  .reward-title {
    font-size: 12px;
    font-weight: 600;
    color: var(--text);
    overflow-wrap: anywhere;
  }

  .reward-cost {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    font-size: 11px;
    font-weight: 700;
    color: var(--gold);
    flex-shrink: 0;
  }

  .reward-prompt {
    font-size: 11px;
    color: var(--muted);
    line-height: 1.3;
    overflow-wrap: anywhere;
  }

  .reward-foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
  }

  .ready-dot {
    font-size: 10.5px;
    color: var(--green);
    font-weight: 600;
  }

  .reward-input-form {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .reward-text-input {
    width: 100%;
    height: 28px;
    font-size: 11.5px;
    background-color: var(--surface);
  }

  .reward-form-actions {
    display: flex;
    justify-content: flex-end;
    gap: 5px;
  }
</style>
