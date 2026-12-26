<script lang="ts">
  import { Icon } from '../icons';
  import { appStore } from '../../lib/store.svelte';
  import { ipc } from '../../lib/ipc';
  import Modal from '../ui/Modal.svelte';
  import Button from '../ui/Button.svelte';

  let logText = $state('');
  let loading = $state(false);
  let autoRefresh = $state(true);
  let copied = $state(false);
  let preEl = $state<HTMLPreElement | null>(null);

  let channelOptions = $derived.by(() => {
    const set = new Set<string>();
    if (appStore.player.channel) set.add(appStore.player.channel.toLowerCase());
    for (const ch of appStore.running.external) set.add(ch.toLowerCase());
    for (const ch of appStore.queue) set.add(ch.name.toLowerCase());
    return Array.from(set).sort();
  });

  async function loadLogs() {
    if (loading) return;
    loading = true;
    try {
      const content = await ipc.getLogs(appStore.logsChannel);
      logText = content || '(Sin registros aún)';
      queueMicrotask(() => {
        if (preEl) preEl.scrollTop = preEl.scrollHeight;
      });
    } catch (err) {
      logText = `Error al cargar registros: ${err instanceof Error ? err.message : String(err)}`;
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    if (!appStore.logsOpen) return;
    const _ch = appStore.logsChannel;
    void loadLogs();
    if (!autoRefresh) return;
    const timer = setInterval(() => {
      void loadLogs();
    }, 2500);
    return () => clearInterval(timer);
  });

  async function copyLogs() {
    try {
      await navigator.clipboard.writeText(logText);
      copied = true;
      setTimeout(() => (copied = false), 1400);
    } catch {
      appStore.showToast('No se pudo copiar al portapapeles', 'error');
    }
  }
</script>

<Modal
  open={appStore.logsOpen}
  onclose={() => appStore.closeLogs()}
  title="Registros de StreamHub"
  subtitle={appStore.logsChannel ? `Canal: ${appStore.logsChannel}` : 'Registro general de la aplicación'}
  width="760px"
  maxHeight="80vh"
>
  {#snippet headerActions()}
    <label class="auto-label">
      <input type="checkbox" bind:checked={autoRefresh} />
      <span>Auto</span>
    </label>
    <Button size="sm" variant="ghost" onclick={copyLogs}>
      {#snippet icon()}
        {#if copied}
          <Icon name="Check" size={12} strokeWidth={2} />
        {:else}
          <Icon name="Copy" size={12} strokeWidth={1.75} />
        {/if}
      {/snippet}
      {copied ? 'Copiado' : 'Copiar'}
    </Button>
    <Button size="sm" variant="secondary" onclick={loadLogs} disabled={loading}>
      {#snippet icon()}<Icon name="RefreshCw" size={12} strokeWidth={1.75} />{/snippet}
      Actualizar
    </Button>
  {/snippet}

  <div class="logs-toolbar">
    <span class="logs-label">Fuente:</span>
    <select
      class="sh-select logs-select"
      value={appStore.logsChannel ?? ''}
      onchange={(e) => {
        const val = (e.currentTarget as HTMLSelectElement).value;
        appStore.logsChannel = val || null;
      }}
    >
      <option value="">Aplicación (General)</option>
      {#each channelOptions as ch (ch)}
        <option value={ch}>{ch}</option>
      {/each}
    </select>
  </div>

  <pre bind:this={preEl} class="logs-view mono selectable">{logText}</pre>
</Modal>

<style>
  .auto-label {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: 11.5px;
    color: var(--muted);
    cursor: pointer;
    margin-right: 4px;
  }

  .logs-toolbar {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 14px;
    border-bottom: 1px solid var(--border);
    background-color: var(--surface-2);
    flex-shrink: 0;
  }

  .logs-label {
    font-size: 11.5px;
    font-weight: 600;
    color: var(--muted);
  }

  .logs-select {
    min-width: 210px;
    padding: 4px 8px;
    font-size: 12px;
  }

  .logs-view {
    flex: 1;
    min-height: 280px;
    max-height: 58vh;
    overflow: auto;
    padding: 12px 14px;
    background-color: var(--bg);
    color: var(--text);
    font-size: 11.5px;
    line-height: 1.5;
    white-space: pre-wrap;
    word-break: break-word;
  }
</style>
