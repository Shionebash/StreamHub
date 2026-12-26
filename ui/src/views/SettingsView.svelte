<script lang="ts">
  import { onMount } from 'svelte';
  import { Icon } from '../components/icons';
  import { appStore } from '../lib/store.svelte';
  import { ipc } from '../lib/ipc';
  import { formatBytes } from '../lib/format';
  import type { Config, CustomColors, DetectedTools, EmoteCacheEntry, PlayerKind } from '../lib/types';
  import Button from '../components/ui/Button.svelte';
  import IconButton from '../components/ui/IconButton.svelte';
  import ToggleSwitch from '../components/ui/ToggleSwitch.svelte';
  import Badge from '../components/ui/Badge.svelte';
  import SegmentedControl from '../components/ui/SegmentedControl.svelte';

  const QUALITIES = ['best', '1080p60', '720p60', '720p', '480p', '360p', 'worst'];
  const ACCENT_CHIPS = [
    { label: 'Azul Broadcast', value: '#3b82f6' },
    { label: 'Índigo', value: '#6366f1' },
    { label: 'Esmeralda', value: '#10b981' },
    { label: 'Ámbar', value: '#f59e0b' },
    { label: 'Carmesí', value: '#e8452c' },
    { label: 'Rosa', value: '#ec4899' },
  ];

  const COLOR_SLOTS: { key: keyof CustomColors; label: string }[] = [
    { key: 'bg', label: 'Fondo' },
    { key: 'surface', label: 'Superficie' },
    { key: 'accent', label: 'Acento' },
    { key: 'live', label: 'En vivo' },
    { key: 'secondary', label: 'Secundario' },
    { key: 'text', label: 'Texto' },
  ];

  const EXECUTABLES: {
    key: 'mpv' | 'vlc' | 'streamlink' | 'ffmpeg' | 'chatterino';
    label: string;
    placeholder: string;
    optional?: boolean;
  }[] = [
    { key: 'mpv', label: 'mpv', placeholder: 'Ruta automática o mpv.exe' },
    { key: 'vlc', label: 'VLC', placeholder: 'Ruta automática o vlc.exe' },
    { key: 'streamlink', label: 'Streamlink', placeholder: 'Ruta automática o streamlink.exe' },
    { key: 'ffmpeg', label: 'FFmpeg', placeholder: 'Ruta automática o ffmpeg.exe' },
    { key: 'chatterino', label: 'Chatterino', placeholder: 'Opcional: chatterino.exe', optional: true },
  ];

  const playerOptions: { value: PlayerKind; label: string }[] = [
    { value: 'mpv', label: 'mpv' },
    { value: 'vlc', label: 'VLC' },
  ];

  // Collapsible sections
  let openSections = $state({
    account: true,
    mining: true,
    player: true,
    appearance: true,
    cache: false,
    updates: true,
  });

  // Credentials draft
  let clientId = $state('');
  let oauthToken = $state('');
  let showToken = $state(false);
  let credsBusy = $state(false);

  // Mining
  let miningBusy = $state(false);

  // Emote cache
  let cacheEntries = $state<EmoteCacheEntry[]>([]);
  let cacheLoading = $state(false);

  // Updater busy
  let updaterBusy = $state(false);

  // Player & Tools draft state (explicit save)
  type ToolKey = 'mpv' | 'vlc' | 'streamlink' | 'ffmpeg' | 'chatterino';
  let draft = $state({
    embedded: appStore.config.embedded,
    player: appStore.config.player as PlayerKind,
    quality: appStore.config.quality,
    width: appStore.config.width,
    height: appStore.config.height,
    hwaccel: appStore.config.hwaccel,
    hw_gpu: appStore.config.hw_gpu,
    mpv: appStore.config.mpv,
    vlc: appStore.config.vlc,
    streamlink: appStore.config.streamlink,
    ffmpeg: appStore.config.ffmpeg,
    chatterino: appStore.config.chatterino,
  });
  let draftSynced = $state(false);
  let savingConfig = $state(false);
  let detectedTools = $state<DetectedTools | null>(null);
  let detectingTools = $state(false);

  let isDirty = $derived(
    draft.embedded !== appStore.config.embedded ||
      draft.player !== appStore.config.player ||
      draft.quality !== appStore.config.quality ||
      draft.width !== appStore.config.width ||
      draft.height !== appStore.config.height ||
      draft.hwaccel !== appStore.config.hwaccel ||
      draft.hw_gpu !== appStore.config.hw_gpu ||
      draft.mpv !== appStore.config.mpv ||
      draft.vlc !== appStore.config.vlc ||
      draft.streamlink !== appStore.config.streamlink ||
      draft.ffmpeg !== appStore.config.ffmpeg ||
      draft.chatterino !== appStore.config.chatterino
  );

  function syncDraftFromConfig() {
    draft.embedded = appStore.config.embedded;
    draft.player = appStore.config.player;
    draft.quality = appStore.config.quality;
    draft.width = appStore.config.width;
    draft.height = appStore.config.height;
    draft.hwaccel = appStore.config.hwaccel;
    draft.hw_gpu = appStore.config.hw_gpu;
    draft.mpv = appStore.config.mpv;
    draft.vlc = appStore.config.vlc;
    draft.streamlink = appStore.config.streamlink;
    draft.ffmpeg = appStore.config.ffmpeg;
    draft.chatterino = appStore.config.chatterino;
  }

  $effect(() => {
    if (appStore.initialized && !draftSynced) {
      clientId = appStore.config.client_id || '';
      syncDraftFromConfig();
      draftSynced = true;
    }
  });

  async function refreshDetectedTools() {
    detectingTools = true;
    try {
      detectedTools = await ipc.detectTools();
    } catch {
      detectedTools = null;
    } finally {
      detectingTools = false;
    }
  }

  async function handleSaveConfig() {
    if (savingConfig) return;
    savingConfig = true;
    try {
      const patch: Partial<Config> = {
        embedded: draft.embedded,
        player: draft.player,
        quality: draft.quality,
        width: Number(draft.width) || 1280,
        height: Number(draft.height) || 720,
        hwaccel: draft.hwaccel,
        hw_gpu: draft.hw_gpu.trim(),
        mpv: draft.mpv.trim(),
        vlc: draft.vlc.trim(),
        streamlink: draft.streamlink.trim(),
        ffmpeg: draft.ffmpeg.trim(),
        chatterino: draft.chatterino.trim(),
      };
      draft.width = patch.width!;
      draft.height = patch.height!;
      draft.hw_gpu = patch.hw_gpu!;
      draft.mpv = patch.mpv!;
      draft.vlc = patch.vlc!;
      draft.streamlink = patch.streamlink!;
      draft.ffmpeg = patch.ffmpeg!;
      draft.chatterino = patch.chatterino!;
      appStore.updateConfig(patch, false);
      const ok = await appStore.flushConfigSave();
      if (ok) {
        await refreshDetectedTools();
        appStore.showToast('Configuración guardada', 'success');
      }
    } finally {
      savingConfig = false;
    }
  }

  function handleDiscardDraft() {
    syncDraftFromConfig();
  }

  function isCustomToolPath(key: ToolKey): boolean {
    const val = draft[key].trim();
    if (!val) return false;
    if (key === 'chatterino') return true;
    return val.toLowerCase() !== key && val.toLowerCase() !== `${key}.exe`;
  }

  let totalCacheBytes = $derived(cacheEntries.reduce((acc, e) => acc + e.bytes, 0));
  let totalCacheFiles = $derived(cacheEntries.reduce((acc, e) => acc + e.files, 0));

  function toggleSection(key: keyof typeof openSections) {
    openSections[key] = !openSections[key];
  }

  async function handleSaveCreds(e: Event) {
    e.preventDefault();
    if (credsBusy) return;
    credsBusy = true;
    try {
      const nextClientId = clientId.trim();
      const nextToken = oauthToken.trim();
      await ipc.saveCredentials(nextClientId, nextToken);
      appStore.config = { ...appStore.config, client_id: nextClientId };
      const hasToken = Boolean(nextToken) || appStore.tokenMasked;
      appStore.tokenMasked = hasToken;
      appStore.hasCreds = Boolean(nextClientId) && hasToken;
      clientId = nextClientId;
      oauthToken = '';
      appStore.showToast('Credenciales guardadas', 'success');
      if (appStore.hasCreds) void appStore.refreshLive();
    } catch (err) {
      appStore.showToast(
        `Error al guardar credenciales: ${err instanceof Error ? err.message : String(err)}`,
        'error'
      );
    } finally {
      credsBusy = false;
    }
  }

  async function handleClearCreds() {
    if (credsBusy) return;
    credsBusy = true;
    try {
      await ipc.clearCredentials();
      clientId = '';
      oauthToken = '';
      appStore.config = { ...appStore.config, client_id: '' };
      appStore.hasCreds = false;
      appStore.tokenMasked = false;
      appStore.myLogin = '';
      appStore.showToast('Credenciales eliminadas', 'info');
    } catch (err) {
      appStore.showToast(
        `Error al borrar credenciales: ${err instanceof Error ? err.message : String(err)}`,
        'error'
      );
    } finally {
      credsBusy = false;
    }
  }

  async function handleStartDeviceAuth() {
    miningBusy = true;
    try {
      await ipc.miningStartDeviceAuth();
    } catch (err) {
      appStore.showToast(
        `No se pudo iniciar Device Code Flow: ${err instanceof Error ? err.message : String(err)}`,
        'error'
      );
    } finally {
      miningBusy = false;
    }
  }

  async function handleCancelDeviceAuth() {
    try {
      await ipc.miningCancelDeviceAuth();
    } catch {
      // Soft fail
    }
  }

  async function handleMiningLogout() {
    miningBusy = true;
    try {
      await ipc.miningLogout();
      appStore.showToast('Sesión de minería cerrada', 'info');
    } catch (err) {
      appStore.showToast(
        `Error al cerrar sesión: ${err instanceof Error ? err.message : String(err)}`,
        'error'
      );
    } finally {
      miningBusy = false;
    }
  }

  async function handleMiningToggle() {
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

  async function copyCode(code: string) {
    try {
      await navigator.clipboard.writeText(code);
      appStore.showToast('Código copiado al portapapeles', 'success');
    } catch {
      appStore.showToast('No se pudo copiar el código', 'error');
    }
  }

  async function pickExecutable(key: ToolKey) {
    try {
      const selected = await ipc.pickFile(`Seleccionar ejecutable de ${key}`, [
        ['Ejecutables', ['exe']],
      ]);
      if (selected) {
        draft[key] = selected;
      }
    } catch {
      // User cancelled or IPC error
    }
  }

  function defaultSlotHex(key: keyof CustomColors): string {
    const t = appStore.themeTokens;
    switch (key) {
      case 'bg':
        return t.bg;
      case 'surface':
        return t.surface;
      case 'accent':
        return t.accent;
      case 'live':
        return t.red;
      case 'secondary':
        return t.green;
      case 'text':
        return t.text;
    }
  }

  function currentSlotValue(key: keyof CustomColors): string {
    const v = appStore.config.custom_colors[key];
    return v && /^#[0-9a-f]{6}$/i.test(v) ? v : defaultSlotHex(key);
  }

  function updateColorSlot(key: keyof CustomColors, value: string | null) {
    const next: CustomColors = { ...appStore.config.custom_colors, [key]: value };
    void appStore.setCustomColors(next);
  }

  function resetAllColors() {
    void appStore.setCustomColors({
      bg: null,
      surface: null,
      accent: null,
      live: null,
      secondary: null,
      text: null,
    });
  }

  async function scanCache() {
    cacheLoading = true;
    try {
      cacheEntries = await ipc.emoteCacheScan();
    } catch (err) {
      appStore.showToast(
        `Error al escanear caché: ${err instanceof Error ? err.message : String(err)}`,
        'error'
      );
    } finally {
      cacheLoading = false;
    }
  }

  async function clearCache(channel?: string) {
    try {
      await ipc.emoteCacheClear(channel ?? null);
      appStore.showToast(
        channel ? `Caché eliminada para ${channel}` : 'Caché de emotes limpiada',
        'success'
      );
      void scanCache();
    } catch (err) {
      appStore.showToast(
        `Error al limpiar caché: ${err instanceof Error ? err.message : String(err)}`,
        'error'
      );
    }
  }

  async function handleUpdaterCheck() {
    updaterBusy = true;
    try {
      const res = await ipc.updaterCheck();
      appStore.updater = res;
    } catch (err) {
      appStore.showToast(
        `Error al comprobar actualizaciones: ${err instanceof Error ? err.message : String(err)}`,
        'error'
      );
    } finally {
      updaterBusy = false;
    }
  }

  async function handleUpdaterDownload() {
    updaterBusy = true;
    try {
      await ipc.updaterDownload();
    } catch (err) {
      appStore.showToast(
        `Error al descargar actualización: ${err instanceof Error ? err.message : String(err)}`,
        'error'
      );
    } finally {
      updaterBusy = false;
    }
  }

  async function handleUpdaterApply() {
    try {
      await ipc.updaterApplyRestart();
    } catch (err) {
      appStore.showToast(
        `Error al instalar actualización: ${err instanceof Error ? err.message : String(err)}`,
        'error'
      );
    }
  }

  onMount(() => {
    clientId = appStore.config.client_id || '';
    syncDraftFromConfig();
    if (appStore.initialized) draftSynced = true;
    void scanCache();
    void refreshDetectedTools();
  });
</script>

<div class="settings-view">
  <header class="view-header">
    <div class="header-left">
      <h1>Ajustes</h1>
      <span class="version mono">v{appStore.version}</span>
    </div>
    <div class="header-actions">
      {#if isDirty}
        <Badge variant="amber" compact>Cambios sin guardar</Badge>
        <Button variant="ghost" size="sm" onclick={handleDiscardDraft} disabled={savingConfig}>
          Descartar
        </Button>
      {/if}
      <Button variant="primary" size="sm" onclick={handleSaveConfig} disabled={savingConfig}>
        {#snippet icon()}<Icon name="Check" size={13} strokeWidth={2} />{/snippet}
        {savingConfig ? 'Guardando...' : 'Guardar configuración'}
      </Button>
    </div>
  </header>

  <!-- Cuenta Twitch (API) -->
  <section class="section">
    <button type="button" class="section-toggle" onclick={() => toggleSection('account')}>
      <span class="toggle-left">
        {#if openSections.account}
          <Icon name="ChevronDown" size={15} strokeWidth={1.75} />
        {:else}
          <Icon name="ChevronRight" size={15} strokeWidth={1.75} />
        {/if}
        <strong>Cuenta Twitch (API)</strong>
      </span>
      <Badge variant={appStore.hasCreds ? 'mint' : 'neutral'} compact>
        {appStore.hasCreds ? (appStore.myLogin || 'Conectada') : 'Sin configurar'}
      </Badge>
    </button>

    {#if openSections.account}
      <form class="section-body" onsubmit={handleSaveCreds}>
        <div class="field-grid">
          <label class="field">
            <span class="field-label">Client ID</span>
            <input
              type="text"
              class="sh-input mono"
              placeholder="Client ID de tu aplicación en dev.twitch.tv"
              bind:value={clientId}
            />
          </label>

          <label class="field">
            <span class="field-label">OAuth Token</span>
            <div class="password-wrap">
              <input
                type={showToken ? 'text' : 'password'}
                class="sh-input mono password-input"
                placeholder={appStore.tokenMasked
                  ? '•••••••• (token guardado, escribe para reemplazar)'
                  : 'Token OAuth de Twitch'}
                bind:value={oauthToken}
              />
              <button
                type="button"
                class="eye-btn"
                onclick={() => (showToken = !showToken)}
                aria-label={showToken ? 'Ocultar token' : 'Mostrar token'}
              >
                {#if showToken}
                  <Icon name="EyeOff" size={14} strokeWidth={1.75} />
                {:else}
                  <Icon name="Eye" size={14} strokeWidth={1.75} />
                {/if}
              </button>
            </div>
          </label>
        </div>

        <div class="row-actions">
          <Button type="submit" variant="primary" size="sm" disabled={credsBusy}>
            Guardar credenciales
          </Button>
          <Button
            variant="danger"
            size="sm"
            disabled={credsBusy || (!appStore.hasCreds && !appStore.tokenMasked)}
            onclick={handleClearCreds}
          >
            Borrar credenciales
          </Button>
        </div>
      </form>
    {/if}
  </section>

  <!-- Minería de puntos de canal -->
  <section class="section">
    <button type="button" class="section-toggle" onclick={() => toggleSection('mining')}>
      <span class="toggle-left">
        {#if openSections.mining}
          <Icon name="ChevronDown" size={15} strokeWidth={1.75} />
        {:else}
          <Icon name="ChevronRight" size={15} strokeWidth={1.75} />
        {/if}
        <strong>Minería de puntos de canal</strong>
      </span>
      {#if appStore.mining.running && appStore.mining.connected}
        <Badge variant="mint" compact>Conectada</Badge>
      {:else if appStore.mining.running}
        <Badge variant="amber" compact>Ejecutándose</Badge>
      {:else if appStore.mining.hasToken}
        <Badge variant="neutral" compact>Lista</Badge>
      {:else}
        <Badge variant="neutral" compact>Sin sesión</Badge>
      {/if}
    </button>

    {#if openSections.mining}
      <div class="section-body">
        {#if appStore.mining.authError}
          <div class="error-strip">{appStore.mining.authError}</div>
        {/if}

        {#if appStore.mining.deviceAuth?.prompt}
          <div class="device-flow-box">
            <p class="device-help">
              Abre el enlace de verificación e introduce este código para autorizar la minería:
            </p>
            <div class="device-code-row">
              <span class="device-code mono">{appStore.mining.deviceAuth.prompt.user_code}</span>
              <Button
                variant="secondary"
                size="sm"
                onclick={() => copyCode(appStore.mining.deviceAuth!.prompt!.user_code)}
              >
                {#snippet icon()}<Icon name="Copy" size={13} strokeWidth={1.75} />{/snippet}
                Copiar
              </Button>
              <Button
                variant="primary"
                size="sm"
                onclick={() =>
                  void ipc
                    .openExternal(appStore.mining.deviceAuth!.prompt!.verification_uri)
                    .catch(() => {})}
              >
                {#snippet icon()}<Icon name="ExternalLink" size={13} strokeWidth={1.75} />{/snippet}
                Abrir Twitch
              </Button>
              <Button variant="ghost" size="sm" onclick={handleCancelDeviceAuth}>
                Cancelar
              </Button>
            </div>
            <span class="device-uri mono">{appStore.mining.deviceAuth.prompt.verification_uri}</span>
          </div>
        {:else if appStore.mining.deviceAuth?.error}
          <div class="error-strip">{appStore.mining.deviceAuth.error}</div>
        {/if}

        <div class="row-actions">
          {#if !appStore.mining.hasToken}
            <Button
              variant="primary"
              size="sm"
              disabled={miningBusy}
              onclick={handleStartDeviceAuth}
            >
              Iniciar sesión (Device Code Flow)
            </Button>
          {:else}
            <Button
              variant={appStore.mining.running ? 'danger' : 'primary'}
              size="sm"
              disabled={miningBusy}
              onclick={handleMiningToggle}
            >
              {appStore.mining.running ? 'Detener minería' : 'Iniciar minería'}
            </Button>
            <Button
              variant="secondary"
              size="sm"
              disabled={miningBusy}
              onclick={handleStartDeviceAuth}
            >
              Reautenticar
            </Button>
            <Button
              variant="ghost"
              size="sm"
              disabled={miningBusy}
              onclick={handleMiningLogout}
            >
              Cerrar sesión
            </Button>
          {/if}
        </div>
      </div>
    {/if}
  </section>

  <!-- Reproductor y herramientas -->
  <section class="section">
    <button type="button" class="section-toggle" onclick={() => toggleSection('player')}>
      <span class="toggle-left">
        {#if openSections.player}
          <Icon name="ChevronDown" size={15} strokeWidth={1.75} />
        {:else}
          <Icon name="ChevronRight" size={15} strokeWidth={1.75} />
        {/if}
        <strong>Reproductor y herramientas</strong>
      </span>
      <span class="section-hint mono">{draft.player} · {draft.quality}</span>
    </button>

    {#if openSections.player}
      <div class="section-body">
        <div class="setting-row">
          <div>
            <div class="setting-title">Reproductor integrado (libmpv)</div>
            <div class="setting-desc">Reproduce directos y VODs dentro de la ventana de StreamHub.</div>
          </div>
          <ToggleSwitch
            checked={draft.embedded}
            onchange={(v) => (draft.embedded = v)}
            label="Reproductor integrado"
          />
        </div>

        <div class="setting-row">
          <div>
            <div class="setting-title">Reproductor externo</div>
            <div class="setting-desc">Usado al abrir fuera de la ventana o en cuadrícula.</div>
          </div>
          <SegmentedControl
            options={playerOptions}
            value={draft.player}
            onchange={(v) => (draft.player = v)}
            size="sm"
            ariaLabel="Reproductor externo"
          />
        </div>

        <div class="field-grid cols-3">
          <label class="field">
            <span class="field-label">Calidad por defecto</span>
            <select
              class="sh-select mono"
              bind:value={draft.quality}
            >
              {#each QUALITIES as q (q)}
                <option value={q}>{q}</option>
              {/each}
            </select>
          </label>

          <label class="field">
            <span class="field-label">Ancho cuadrícula (px)</span>
            <input
              type="number"
              class="sh-input mono"
              min="320"
              max="3840"
              step="10"
              bind:value={draft.width}
            />
          </label>

          <label class="field">
            <span class="field-label">Alto cuadrícula (px)</span>
            <input
              type="number"
              class="sh-input mono"
              min="240"
              max="2160"
              step="10"
              bind:value={draft.height}
            />
          </label>
        </div>

        <div class="setting-row">
          <div>
            <div class="setting-title">Aceleración por hardware</div>
            <div class="setting-desc">Decodificación GPU para reducir uso de CPU.</div>
          </div>
          <div class="hw-controls">
            <input
              type="text"
              class="sh-input mono gpu-input"
              placeholder="GPU (auto)"
              bind:value={draft.hw_gpu}
              aria-label="Selector de GPU"
            />
            <ToggleSwitch
              checked={draft.hwaccel}
              onchange={(v) => (draft.hwaccel = v)}
              label="Aceleración por hardware"
            />
          </div>
        </div>

        <div class="exec-list">
          {#each EXECUTABLES as ex (ex.key)}
            <label class="field">
              <div class="tool-label-row">
                <span class="field-label">{ex.label}</span>
                {#if detectedTools}
                  {#if detectedTools[ex.key]}
                    <Badge variant="mint" compact>Detectado</Badge>
                  {:else}
                    <Badge variant={ex.optional ? 'neutral' : 'live'} compact>
                      {ex.optional ? 'Opcional' : 'No encontrado'}
                    </Badge>
                  {/if}
                {/if}
              </div>
              <div class="path-row">
                <input
                  type="text"
                  class="sh-input mono path-input"
                  placeholder={ex.placeholder}
                  bind:value={draft[ex.key]}
                />
                {#if isCustomToolPath(ex.key)}
                  <IconButton
                    size={28}
                    ghost
                    title="Usar detección automática"
                    onclick={() => (draft[ex.key] = ex.key === 'chatterino' ? '' : ex.key)}
                  >
                    <Icon name="RotateCcw" size={13} strokeWidth={1.75} />
                  </IconButton>
                {/if}
                <Button
                  variant="secondary"
                  size="sm"
                  onclick={() => pickExecutable(ex.key)}
                >
                  {#snippet icon()}<Icon name="FolderOpen" size={13} strokeWidth={1.75} />{/snippet}
                  Examinar
                </Button>
              </div>
              {#if detectedTools?.[ex.key]}
                <span class="resolved-path mono truncate" title={detectedTools[ex.key] ?? ''}>
                  Detectado: {detectedTools[ex.key]}
                </span>
              {/if}
            </label>
          {/each}
        </div>

        <div class="row-actions player-actions">
          <Button variant="primary" size="sm" onclick={handleSaveConfig} disabled={savingConfig}>
            {#snippet icon()}<Icon name="Check" size={13} strokeWidth={2} />{/snippet}
            {savingConfig ? 'Guardando...' : 'Guardar configuración'}
          </Button>
          <Button
            variant="secondary"
            size="sm"
            onclick={refreshDetectedTools}
            disabled={detectingTools}
          >
            {#snippet icon()}<Icon name="RefreshCw" size={13} strokeWidth={1.75} />{/snippet}
            {detectingTools ? 'Detectando...' : 'Re-detectar herramientas'}
          </Button>
          {#if isDirty}
            <Button variant="ghost" size="sm" onclick={handleDiscardDraft} disabled={savingConfig}>
              Descartar cambios
            </Button>
          {/if}
        </div>
      </div>
    {/if}
  </section>

  <!-- Apariencia -->
  <section class="section">
    <button type="button" class="section-toggle" onclick={() => toggleSection('appearance')}>
      <span class="toggle-left">
        {#if openSections.appearance}
          <Icon name="ChevronDown" size={15} strokeWidth={1.75} />
        {:else}
          <Icon name="ChevronRight" size={15} strokeWidth={1.75} />
        {/if}
        <strong>Apariencia</strong>
      </span>
      <span class="section-hint">{appStore.themeTokens.label}</span>
    </button>

    {#if openSections.appearance}
      <div class="section-body">
        <div class="subsection-block">
          <div class="setting-title">Temas</div>
          <div class="theme-grid">
            {#each appStore.themePreviews as theme (theme.id)}
              <button
                type="button"
                class="theme-swatch {appStore.config.theme === theme.id ? 'is-active' : ''}"
                onclick={() => appStore.setTheme(theme.id, theme.defaultAccent)}
              >
                <div class="swatch-preview" style:background-color={theme.bg}>
                  <span class="swatch-rail" style:background-color={theme.railBg}></span>
                  <div class="swatch-content">
                    <span class="swatch-surface" style:background-color={theme.surface}></span>
                    <div class="swatch-dots">
                      <span class="swatch-dot" style:background-color={theme.accent}></span>
                      <span class="swatch-dot" style:background-color={theme.red}></span>
                    </div>
                  </div>
                </div>
                <span class="swatch-label truncate">{theme.label}</span>
              </button>
            {/each}
          </div>
        </div>

        <div class="subsection-block">
          <div class="setting-title">Acentos rápidos</div>
          <div class="accent-chips">
            {#each ACCENT_CHIPS as chip (chip.value)}
              <button
                type="button"
                class="accent-chip {appStore.config.accent.toLowerCase() === chip.value.toLowerCase() ? 'is-active' : ''}"
                title={chip.label}
                onclick={() => appStore.setTheme(appStore.config.theme, chip.value)}
              >
                <span class="chip-dot" style:background-color={chip.value}></span>
                <span>{chip.label}</span>
              </button>
            {/each}
          </div>
        </div>

        <div class="subsection-block">
          <div class="colors-head">
            <div class="setting-title">Colores personalizados</div>
            <Button variant="ghost" size="sm" onclick={resetAllColors}>
              {#snippet icon()}<Icon name="RotateCcw" size={12} strokeWidth={1.75} />{/snippet}
              Restablecer todo
            </Button>
          </div>
          <div class="colors-grid">
            {#each COLOR_SLOTS as slot (slot.key)}
              <div class="color-slot">
                <input
                  type="color"
                  class="color-picker"
                  value={currentSlotValue(slot.key)}
                  oninput={(e) =>
                    updateColorSlot(slot.key, (e.currentTarget as HTMLInputElement).value)}
                  aria-label="Color {slot.label}"
                />
                <div class="color-meta">
                  <span class="color-name">{slot.label}</span>
                  <span class="color-hex mono">{currentSlotValue(slot.key)}</span>
                </div>
                {#if appStore.config.custom_colors[slot.key]}
                  <IconButton
                    size={28}
                    ghost
                    title="Restablecer {slot.label}"
                    onclick={() => updateColorSlot(slot.key, null)}
                  >
                    <Icon name="RotateCcw" size={12} strokeWidth={1.75} />
                  </IconButton>
                {/if}
              </div>
            {/each}
          </div>
        </div>

        <div class="setting-row">
          <div>
            <div class="setting-title">Modo compacto</div>
            <div class="setting-desc">Reduce márgenes y radios para mostrar más información en pantalla.</div>
          </div>
          <ToggleSwitch
            checked={appStore.config.compact}
            onchange={(v) => appStore.updateConfig({ compact: v }, true)}
            label="Modo compacto"
          />
        </div>
      </div>
    {/if}
  </section>

  <!-- Caché de emotes en disco -->
  <section class="section">
    <button type="button" class="section-toggle" onclick={() => toggleSection('cache')}>
      <span class="toggle-left">
        {#if openSections.cache}
          <Icon name="ChevronDown" size={15} strokeWidth={1.75} />
        {:else}
          <Icon name="ChevronRight" size={15} strokeWidth={1.75} />
        {/if}
        <strong>Caché de emotes en disco</strong>
      </span>
      <span class="section-hint mono">{totalCacheFiles} archivos · {formatBytes(totalCacheBytes)}</span>
    </button>

    {#if openSections.cache}
      <div class="section-body">
        <div class="row-actions">
          <Button variant="secondary" size="sm" disabled={cacheLoading} onclick={scanCache}>
            {#snippet icon()}<Icon name="RefreshCw" size={13} strokeWidth={1.75} />{/snippet}
            {cacheLoading ? 'Escaneando...' : 'Refrescar caché'}
          </Button>
          <Button
            variant="danger"
            size="sm"
            disabled={cacheEntries.length === 0}
            onclick={() => clearCache()}
          >
            {#snippet icon()}<Icon name="Trash2" size={13} strokeWidth={1.75} />{/snippet}
            Vaciar toda la caché
          </Button>
        </div>

        {#if cacheEntries.length === 0}
          <p class="setting-desc">No hay emotes almacenados en disco.</p>
        {:else}
          <div class="cache-table-wrap">
            <table class="cache-table">
              <thead>
                <tr>
                  <th>Canal</th>
                  <th class="num">Archivos</th>
                  <th class="num">Tamaño</th>
                  <th class="actions-col"></th>
                </tr>
              </thead>
              <tbody>
                {#each cacheEntries as entry (entry.channel)}
                  <tr>
                    <td class="mono">{entry.channel}</td>
                    <td class="num mono">{entry.files}</td>
                    <td class="num mono">{formatBytes(entry.bytes)}</td>
                    <td class="actions-col">
                      <Button
                        variant="ghost"
                        size="sm"
                        onclick={() => clearCache(entry.channel)}
                      >
                        Limpiar
                      </Button>
                    </td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>
        {/if}
      </div>
    {/if}
  </section>

  <!-- Actualizaciones -->
  <section class="section">
    <button type="button" class="section-toggle" onclick={() => toggleSection('updates')}>
      <span class="toggle-left">
        {#if openSections.updates}
          <Icon name="ChevronDown" size={15} strokeWidth={1.75} />
        {:else}
          <Icon name="ChevronRight" size={15} strokeWidth={1.75} />
        {/if}
        <strong>Actualizaciones</strong>
      </span>
      <span class="section-hint mono">v{appStore.version}</span>
    </button>

    {#if openSections.updates}
      <div class="section-body">
        <div class="setting-row">
          <div>
            <div class="setting-title">Buscar actualizaciones automáticamente</div>
            <div class="setting-desc">Comprueba nuevas versiones al iniciar la aplicación.</div>
          </div>
          <ToggleSwitch
            checked={appStore.config.auto_update}
            onchange={(v) => appStore.updateConfig({ auto_update: v }, true)}
            label="Actualización automática"
          />
        </div>

        <div class="updater-status">
          {#if appStore.updater.state === 'idle'}
            <span class="setting-desc">Versión instalada: <span class="mono">v{appStore.version}</span></span>
          {:else if appStore.updater.state === 'checking'}
            <Badge variant="amber" compact>Comprobando...</Badge>
          {:else if appStore.updater.state === 'upToDate'}
            <Badge variant="mint" compact>
              Actualizado {appStore.updater.latest ? `(${appStore.updater.latest})` : ''}
            </Badge>
          {:else if appStore.updater.state === 'available'}
            <Badge variant="vod" compact>
              Nueva versión: {appStore.updater.release.versionLabel}
            </Badge>
          {:else if appStore.updater.state === 'downloading'}
            <Badge variant="amber" compact>Descargando {appStore.updater.label}</Badge>
          {:else if appStore.updater.state === 'ready'}
            <Badge variant="mint" compact>
              Lista para instalar ({appStore.updater.versionLabel})
            </Badge>
          {:else if appStore.updater.state === 'error'}
            <Badge variant="live" compact>{appStore.updater.message}</Badge>
          {/if}
        </div>

        <div class="row-actions">
          <Button
            variant="secondary"
            size="sm"
            disabled={updaterBusy || appStore.updater.state === 'checking'}
            onclick={handleUpdaterCheck}
          >
            {#snippet icon()}<Icon name="RefreshCw" size={13} strokeWidth={1.75} />{/snippet}
            Buscar actualizaciones
          </Button>
          {#if appStore.updater.state === 'available'}
            <Button
              variant="primary"
              size="sm"
              disabled={updaterBusy}
              onclick={handleUpdaterDownload}
            >
              {#snippet icon()}<Icon name="Download" size={13} strokeWidth={1.75} />{/snippet}
              Descargar {appStore.updater.release.versionLabel}
            </Button>
          {:else if appStore.updater.state === 'ready'}
            <Button variant="primary" size="sm" onclick={handleUpdaterApply}>
              Instalar y reiniciar
            </Button>
          {/if}
        </div>
      </div>
    {/if}
  </section>
</div>

<style>
  .settings-view {
    display: flex;
    flex-direction: column;
    gap: 10px;
    max-width: 920px;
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

  .header-left {
    display: flex;
    align-items: baseline;
    gap: 8px;
  }

  .header-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }

  .view-header h1 {
    font-size: 18px;
    font-weight: 700;
  }

  .version {
    font-size: 12px;
    color: var(--dim);
  }

  .section {
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
    background-color: var(--surface);
    overflow: hidden;
  }

  .section-toggle {
    display: flex;
    align-items: center;
    justify-content: space-between;
    width: 100%;
    padding: 11px 14px;
    text-align: left;
    color: var(--text);
    font-size: 13.5px;
    transition: background-color var(--dur-hover) var(--ease-ui);
  }

  .section-toggle:hover {
    background-color: var(--surface-2);
  }

  .toggle-left {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .section-hint {
    font-size: 11.5px;
    color: var(--muted);
  }

  .section-body {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 12px 14px 14px;
    border-top: 1px solid var(--border);
  }

  .field-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
    gap: 10px;
  }

  .field-grid.cols-3 {
    grid-template-columns: repeat(auto-fit, minmax(160px, 1fr));
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .field-label {
    font-size: 12px;
    font-weight: 600;
    color: var(--muted);
  }

  .password-wrap {
    position: relative;
    display: flex;
    align-items: center;
  }

  .password-input {
    width: 100%;
    padding-right: 34px;
  }

  .eye-btn {
    position: absolute;
    right: 6px;
    display: flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    color: var(--dim);
  }

  .eye-btn:hover {
    color: var(--text);
  }

  .row-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }

  .setting-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }

  .setting-title {
    font-size: 12.5px;
    font-weight: 600;
    color: var(--text);
  }

  .setting-desc {
    font-size: 11.5px;
    color: var(--muted);
  }

  .hw-controls {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .gpu-input {
    width: 140px;
    height: 28px;
    padding: 0 8px;
    font-size: 11.5px;
  }

  .exec-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding-top: 8px;
    border-top: 1px solid var(--border);
  }

  .path-row {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .path-input {
    flex: 1;
    min-width: 0;
  }

  .tool-label-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .resolved-path {
    font-size: 11px;
    color: var(--dim);
  }

  .player-actions {
    padding-top: 8px;
    border-top: 1px solid var(--border);
  }

  .error-strip {
    padding: 8px 10px;
    border: 1px solid rgba(232, 69, 44, 0.35);
    border-radius: var(--radius-control);
    background-color: var(--red-weak);
    color: var(--red);
    font-size: 12px;
  }

  .device-flow-box {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px;
    border: 1px solid var(--accent-mid);
    border-radius: var(--radius-control);
    background-color: var(--accent-weak);
  }

  .device-help {
    font-size: 12px;
    color: var(--text);
  }

  .device-code-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }

  .device-code {
    font-size: 18px;
    font-weight: 700;
    letter-spacing: 0.08em;
    padding: 4px 10px;
    border-radius: var(--radius-chip);
    background-color: var(--surface);
    border: 1px solid var(--border-2);
    color: var(--text);
    user-select: text;
  }

  .device-uri {
    font-size: 11.5px;
    color: var(--muted);
    user-select: text;
  }

  /* Appearance */
  .subsection-block {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .theme-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(136px, 1fr));
    gap: 8px;
  }

  .theme-swatch {
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 6px;
    text-align: left;
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
    background-color: var(--surface-2);
    transition: border-color var(--dur-hover) var(--ease-ui);
  }

  .theme-swatch:hover {
    border-color: var(--border-2);
  }

  .theme-swatch.is-active {
    border-color: var(--accent);
    background-color: var(--accent-weak);
  }

  .swatch-preview {
    display: flex;
    height: 44px;
    border-radius: 5px;
    overflow: hidden;
    border: 1px solid rgba(128, 128, 128, 0.25);
  }

  .swatch-rail {
    width: 16px;
    height: 100%;
    flex-shrink: 0;
  }

  .swatch-content {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    flex: 1;
    padding: 5px;
  }

  .swatch-surface {
    display: block;
    width: 100%;
    height: 16px;
    border-radius: 3px;
  }

  .swatch-dots {
    display: flex;
    gap: 4px;
  }

  .swatch-dot {
    width: 8px;
    height: 8px;
    border-radius: 999px;
  }

  .swatch-label {
    font-size: 11.5px;
    font-weight: 600;
    color: var(--text);
  }

  .accent-chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .accent-chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 4px 9px;
    border-radius: var(--radius-chip);
    border: 1px solid var(--border);
    background-color: var(--surface-2);
    font-size: 11.5px;
    color: var(--text);
  }

  .accent-chip.is-active {
    border-color: var(--accent);
    background-color: var(--accent-weak);
  }

  .chip-dot {
    width: 10px;
    height: 10px;
    border-radius: 999px;
  }

  .colors-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .colors-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(175px, 1fr));
    gap: 8px;
  }

  .color-slot {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px;
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
    background-color: var(--surface-2);
  }

  .color-picker {
    width: 28px;
    height: 28px;
    padding: 0;
    border: 1px solid var(--border-2);
    border-radius: 5px;
    background: none;
    cursor: pointer;
    flex-shrink: 0;
  }

  .color-meta {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
  }

  .color-name {
    font-size: 11.5px;
    font-weight: 600;
    color: var(--text);
  }

  .color-hex {
    font-size: 10.5px;
    color: var(--dim);
  }

  /* Cache table */
  .cache-table-wrap {
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
    overflow-x: auto;
  }

  .cache-table {
    width: 100%;
    border-collapse: collapse;
    font-size: 12px;
  }

  .cache-table th,
  .cache-table td {
    padding: 7px 10px;
    text-align: left;
    border-bottom: 1px solid var(--border);
  }

  .cache-table th {
    font-weight: 600;
    color: var(--muted);
    background-color: var(--surface-2);
  }

  .cache-table tbody tr:last-child td {
    border-bottom: none;
  }

  .cache-table .num {
    text-align: right;
  }

  .cache-table .actions-col {
    width: 1%;
    white-space: nowrap;
    text-align: right;
  }

  .updater-status {
    display: flex;
    align-items: center;
    gap: 8px;
  }
</style>
