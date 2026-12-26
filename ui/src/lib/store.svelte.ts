// Core reactive application store using Svelte 5 runes.

import type { UnlistenFn } from '@tauri-apps/api/event';
import { ipc } from './ipc';
import { normalizeLogin } from './format';
import { chatStore } from './chatStore.svelte';
import type {
  Channel,
  Config,
  CustomColors,
  DownloadJobDto,
  LiveInfo,
  MiningSnapshot,
  PlayerSnapshot,
  RunningSnapshot,
  TabId,
  ThemeId,
  ThemePreview,
  ThemeTokens,
  ToastPayload,
  UpdateStateDto,
} from './types';

export interface ToastItem extends ToastPayload {
  id: number;
  createdAt: number;
  durationMs: number;
}

export interface LiveRailItem {
  login: string;
  display: string;
  info: LiveInfo;
  isPlaying: boolean;
  isExternal: boolean;
  isFavorite: boolean;
  avatar: string | null;
  audioOnly: boolean;
}

const DEFAULT_CONFIG: Config = {
  player: 'mpv',
  renderer: 'glow',
  embedded: true,
  quality: 'best',
  mpv: '',
  vlc: '',
  streamlink: '',
  ffmpeg: '',
  width: 1280,
  height: 720,
  hwaccel: false,
  hw_gpu: '',
  client_id: '',
  favorites: [],
  chatterino: '',
  accent: '#3b82f6',
  text_only: false,
  theme: 'broadcastdark',
  view: 'list',
  chat_width: 300,
  config_version: 1,
  chat_font: 13,
  chat_badges: true,
  chat_time: true,
  chat_alt: true,
  sidebar_collapsed: false,
  sidebar_width: 218,
  compact: false,
  custom_colors: {
    bg: null,
    surface: null,
    accent: null,
    live: null,
    secondary: null,
    text: null,
  },
  auto_update: true,
  embedded_volume: 70,
  embedded_muted: false,
};

const DEFAULT_PLAYER: PlayerSnapshot = {
  active: false,
  channel: '',
  title: null,
  isVod: false,
  phase: 'idle',
  phaseLabel: '',
  quality: 'best',
  audioOnly: false,
  volume: 80,
  muted: false,
  paused: false,
  timePos: 0,
  duration: 0,
  startedAtMs: null,
  error: null,
};

const DEFAULT_MINING: MiningSnapshot = {
  running: false,
  connected: false,
  hasToken: false,
  pubsubUnavailable: false,
  authError: null,
  points: {},
  contexts: {},
  watchTicks: {},
  chests: [],
  drops: {},
  log: [],
  deviceAuth: null,
};

const DEFAULT_TOKENS: ThemeTokens = {
  themeId: 'broadcastdark',
  label: 'Broadcast Dark',
  isDark: true,
  bg: '#0c1018',
  surface: '#141b26',
  surface2: '#1c2535',
  surface3: '#253147',
  border: '#253248',
  border2: '#374966',
  text: '#f1f5f9',
  muted: '#a3b3c9',
  dim: '#7587a1',
  accent: '#3b82f6',
  accentWeak: 'rgba(59, 130, 246, 0.125)',
  accentMid: 'rgba(59, 130, 246, 0.25)',
  onAccent: '#ffffff',
  green: '#34d399',
  red: '#e8452c',
  gold: '#fbbf24',
  blue: '#60a5fa',
  railBg: '#101b2e',
  railSurface: '#182742',
  railBorder: '#1e2f4c',
  railText: '#f1f5f9',
  railMuted: '#9fb3ce',
  railDim: '#6b82a3',
};

function hexToRgba(color: string, alpha: number): string {
  const m = /^#([0-9a-f]{6})$/i.exec(color.trim());
  if (!m) return color;
  const v = parseInt(m[1], 16);
  const r = (v >> 16) & 255;
  const g = (v >> 8) & 255;
  const b = v & 255;
  return `rgba(${r}, ${g}, ${b}, ${alpha})`;
}

/** Linearly mix two #rrggbb colors into a flat opaque #rrggbb tone. */
function mixHex(baseHex: string, tintHex: string, weight: number): string {
  const mb = /^#([0-9a-f]{6})$/i.exec(baseHex.trim());
  const mt = /^#([0-9a-f]{6})$/i.exec(tintHex.trim());
  if (!mb || !mt) return hexToRgba(tintHex, weight);
  const t = Math.max(0, Math.min(1, weight));
  const vb = parseInt(mb[1], 16);
  const vt = parseInt(mt[1], 16);
  const lerp = (a: number, b: number) => Math.round(a + (b - a) * t);
  const r = lerp((vb >> 16) & 255, (vt >> 16) & 255);
  const g = lerp((vb >> 8) & 255, (vt >> 8) & 255);
  const b = lerp(vb & 255, vt & 255);
  return `#${r.toString(16).padStart(2, '0')}${g.toString(16).padStart(2, '0')}${b.toString(16).padStart(2, '0')}`;
}

/** Update every theme CSS custom property on :root in one synchronous batch (zero flicker). */
export function applyThemeTokens(tokens: ThemeTokens): void {
  if (typeof document === 'undefined') return;
  const root = document.documentElement;
  const s = root.style;
  s.setProperty('color-scheme', tokens.isDark ? 'dark' : 'light');
  root.dataset.theme = tokens.themeId;

  s.setProperty('--bg', tokens.bg);
  s.setProperty('--surface', tokens.surface);
  s.setProperty('--surface-2', tokens.surface2);
  s.setProperty('--surface-3', tokens.surface3);
  s.setProperty('--border', tokens.border);
  s.setProperty('--border-2', tokens.border2);
  s.setProperty('--text', tokens.text);
  s.setProperty('--muted', tokens.muted);
  s.setProperty('--dim', tokens.dim);
  s.setProperty('--accent', tokens.accent);
  s.setProperty('--accent-weak', tokens.accentWeak);
  s.setProperty('--accent-mid', tokens.accentMid);
  s.setProperty('--on-accent', tokens.onAccent);
  s.setProperty('--green', tokens.green);
  s.setProperty('--green-weak', hexToRgba(tokens.green, 0.14));
  s.setProperty('--red', tokens.red);
  s.setProperty('--red-weak', hexToRgba(tokens.red, 0.14));
  s.setProperty('--gold', tokens.gold);
  s.setProperty('--gold-weak', hexToRgba(tokens.gold, 0.14));
  s.setProperty('--blue', tokens.blue);
  s.setProperty('--rail-bg', tokens.railBg);
  s.setProperty('--rail-surface', tokens.railSurface);
  s.setProperty('--rail-border', tokens.railBorder);
  s.setProperty('--rail-text', tokens.railText);
  s.setProperty('--rail-muted', tokens.railMuted);
  s.setProperty('--rail-dim', tokens.railDim);
  s.setProperty(
    '--backdrop',
    tokens.isDark ? 'rgba(4, 7, 13, 0.72)' : 'rgba(15, 23, 42, 0.48)'
  );

  // Theme-adaptive flat fills for the Broadcast Deck Flat icon theme
  if (tokens.isDark) {
    s.setProperty('--icon-fill', mixHex(tokens.surface2, tokens.accent, 0.26));
    s.setProperty('--icon-fill-muted', mixHex(tokens.surface2, tokens.muted, 0.2));
    s.setProperty('--icon-fill-accent', mixHex(tokens.surface2, tokens.accent, 0.42));
    s.setProperty('--icon-fill-live', mixHex(tokens.surface2, tokens.red, 0.34));
    s.setProperty('--icon-fill-gold', mixHex(tokens.surface2, tokens.gold, 0.3));
    s.setProperty('--icon-fill-mint', mixHex(tokens.surface2, tokens.green, 0.28));
  } else {
    s.setProperty('--icon-fill', mixHex(tokens.surface, tokens.accent, 0.16));
    s.setProperty('--icon-fill-muted', mixHex(tokens.surface, tokens.muted, 0.13));
    s.setProperty('--icon-fill-accent', mixHex(tokens.surface, tokens.accent, 0.26));
    s.setProperty('--icon-fill-live', mixHex(tokens.surface, tokens.red, 0.18));
    s.setProperty('--icon-fill-gold', mixHex(tokens.surface, tokens.gold, 0.22));
    s.setProperty('--icon-fill-mint', mixHex(tokens.surface, tokens.green, 0.18));
  }

  // Committed dark rail icon fills (rail stays dark in both dark and light themes)
  s.setProperty('--rail-icon-fill', mixHex(tokens.railSurface, tokens.accent, 0.28));
  s.setProperty('--rail-icon-fill-muted', mixHex(tokens.railSurface, tokens.railMuted, 0.2));
  s.setProperty('--rail-icon-fill-accent', mixHex(tokens.railSurface, tokens.accent, 0.44));
  s.setProperty('--rail-icon-fill-live', mixHex(tokens.railSurface, tokens.red, 0.36));
  s.setProperty('--rail-icon-fill-gold', mixHex(tokens.railSurface, tokens.gold, 0.32));
  s.setProperty('--rail-icon-fill-mint', mixHex(tokens.railSurface, tokens.green, 0.3));
}

class AppStore {
  // Lifecycle
  initialized = $state(false);
  loading = $state(true);
  initError = $state<string | null>(null);

  // Backend state
  config = $state<Config>(structuredClone(DEFAULT_CONFIG));
  hasCreds = $state(false);
  tokenMasked = $state(false);
  myLogin = $state('');
  version = $state('1.7.0');
  queue = $state<Channel[]>([]);
  live = $state<Record<string, LiveInfo>>({});
  avatars = $state<Record<string, string>>({});
  themeTokens = $state<ThemeTokens>(DEFAULT_TOKENS);
  themePreviews = $state<ThemePreview[]>([]);
  player = $state<PlayerSnapshot>({ ...DEFAULT_PLAYER });
  running = $state<RunningSnapshot>({ external: [], media: [], launching: [] });
  mining = $state<MiningSnapshot>(structuredClone(DEFAULT_MINING));
  downloads = $state<DownloadJobDto[]>([]);
  updater = $state<UpdateStateDto>({ state: 'idle' });
  defaultDownloadDir = $state('');
  isInstalledMode = $state(false);

  // Navigation & shell UI
  activeTab = $state<TabId>('player');
  selectedChannel = $state<string | null>(null);
  exploreGameFilter = $state<{ id: string; name: string } | null>(null);
  isFullscreen = $state(false);
  chatPanelOpen = $state(false);
  quickSearchOpen = $state(false);
  logsOpen = $state(false);
  logsChannel = $state<string | null>(null);
  pointsPopupOpen = $state(false);
  externalOverlayOpen = $state(false);
  toasts = $state<ToastItem[]>([]);
  refreshingLive = $state(false);

  // Private internals
  private nextToastId = 1;
  private toastTimers = new Map<number, ReturnType<typeof setTimeout>>();
  private unlisteners: UnlistenFn[] = [];
  private configSaveTimer: ReturnType<typeof setTimeout> | null = null;
  private avatarInflight = new Set<string>();

  // Derived selectors
  isDark = $derived(this.themeTokens.isDark);
  anyModalOpen = $derived(
    this.quickSearchOpen || this.logsOpen || this.pointsPopupOpen || this.externalOverlayOpen
  );

  favoriteSet = $derived(new Set(this.config.favorites.map((f) => f.toLowerCase())));

  externalSet = $derived(new Set(this.running.external.map((n) => n.toLowerCase())));

  liveChannels = $derived.by<LiveRailItem[]>(() => {
    const queueMap = new Map<string, Channel>();
    for (const ch of this.queue) {
      queueMap.set(ch.name.toLowerCase(), ch);
    }

    const activePlayerCh = this.player.active ? this.player.channel.toLowerCase() : '';
    const items: LiveRailItem[] = [];
    const seen = new Set<string>();

    for (const [rawLogin, info] of Object.entries(this.live)) {
      const login = rawLogin.toLowerCase();
      if (!info?.live || seen.has(login)) continue;
      seen.add(login);
      const q = queueMap.get(login);
      items.push({
        login,
        display: q?.display || login,
        info,
        isPlaying: activePlayerCh === login,
        isExternal: this.externalSet.has(login),
        isFavorite: this.favoriteSet.has(login),
        avatar: this.avatars[login] || null,
        audioOnly: q?.audio_only ?? false,
      });
    }

    items.sort((a, b) => {
      if (a.isPlaying !== b.isPlaying) return a.isPlaying ? -1 : 1;
      return (b.info.viewers ?? 0) - (a.info.viewers ?? 0);
    });
    return items;
  });

  liveCount = $derived(this.liveChannels.length);

  maxViewers = $derived.by(() => {
    let m = 0;
    for (const item of this.liveChannels) {
      if (item.info.viewers > m) m = item.info.viewers;
    }
    return Math.max(m, 1);
  });

  activeExternalCount = $derived(this.running.external.length + this.running.media.length);

  activeDownloadsCount = $derived(
    this.downloads.filter(
      (d) =>
        d.status.type === 'starting' ||
        d.status.type === 'downloading' ||
        d.status.type === 'remuxing'
    ).length
  );

  totalChests = $derived(this.mining.chests.length);

  hasUpdateAction = $derived(
    this.updater.state === 'available' ||
      this.updater.state === 'ready' ||
      this.updater.state === 'downloading'
  );

  async init(): Promise<void> {
    if (this.initialized) return;
    this.loading = true;
    this.initError = null;

    applyThemeTokens(this.themeTokens);

    try {
      const data = await ipc.getBootstrap();
      this.config = data.config;
      this.hasCreds = data.hasCreds;
      this.tokenMasked = data.tokenMasked;
      this.myLogin = data.myLogin;
      this.version = data.version;
      this.queue = data.queue;
      this.live = data.live ?? {};
      this.avatars = data.avatars ?? {};
      this.themeTokens = data.themeTokens;
      this.themePreviews = data.themePreviews ?? [];
      this.player = data.player;
      this.running = data.running;
      this.mining = data.mining;
      this.downloads = data.downloads ?? [];
      this.updater = data.updater;
      this.defaultDownloadDir = data.defaultDownloadDir;
      this.isInstalledMode = data.isInstalledMode;

      applyThemeTokens(this.themeTokens);
      this.syncLayoutVars();
      chatStore.hydrateInitial(data.chatChannels ?? [], data.chatConnected);

      if (this.player.active && this.player.channel && !this.player.isVod) {
        this.chatPanelOpen = true;
        chatStore.setActiveChannel(this.player.channel);
      }

      if (this.queue.length > 0 && !this.selectedChannel) {
        this.selectedChannel = this.queue[0].name;
      }

      await this.subscribeEvents();
      this.initialized = true;
    } catch (err) {
      this.initError = err instanceof Error ? err.message : String(err);
      this.initialized = true;
    } finally {
      this.loading = false;
    }
  }

  private async subscribeEvents(): Promise<void> {
    this.disposeListeners();
    const handlers = await Promise.all([
      onOrNoop('live://updated', (live) => {
        this.live = live;
      }),
      onOrNoop('running://updated', (running) => {
        this.running = running;
      }),
      onOrNoop('player://snapshot', (snapshot) => {
        this.player = snapshot;
        this.syncEmbeddedAttr();
      }),
      onOrNoop('chat://event', (ev) => {
        chatStore.handleEvent(ev);
      }),
      onOrNoop('chat://status', (status) => {
        chatStore.handleStatus(status);
      }),
      onOrNoop('chat://emotes-updated', (payload) => {
        chatStore.handleEmotesUpdated(payload);
      }),
      onOrNoop('mining://state', (mining) => {
        this.mining = mining;
      }),
      onOrNoop('download://updated', (downloads) => {
        this.downloads = downloads;
      }),
      onOrNoop('updater://state', (updater) => {
        this.updater = updater;
      }),
      onOrNoop('toast://show', (toast) => {
        this.showToast(toast.message, toast.level);
      }),
    ]);
    this.unlisteners = handlers;
  }

  private disposeListeners(): void {
    for (const un of this.unlisteners) {
      try {
        un();
      } catch {
        // Ignore teardown errors
      }
    }
    this.unlisteners = [];
  }

  dispose(): void {
    this.disposeListeners();
    if (this.configSaveTimer) {
      clearTimeout(this.configSaveTimer);
      this.configSaveTimer = null;
    }
    for (const t of this.toastTimers.values()) clearTimeout(t);
    this.toastTimers.clear();
  }

  private syncLayoutVars(): void {
    if (typeof document === 'undefined') return;
    const root = document.documentElement;
    root.dataset.compact = this.config.compact ? 'true' : 'false';
    root.style.setProperty('--rail-width', `${this.clampSidebarWidth(this.config.sidebar_width)}px`);
    root.style.setProperty('--chat-width', `${this.clampChatWidth(this.config.chat_width)}px`);
    this.syncEmbeddedAttr();
  }

  private syncEmbeddedAttr(): void {
    if (typeof document === 'undefined') return;
    document.documentElement.dataset.embeddedActive =
      this.player.active && this.activeTab === 'player' ? 'true' : 'false';
  }

  private clampSidebarWidth(w: number): number {
    return Math.max(192, Math.min(280, Math.round(w || 218)));
  }

  private clampChatWidth(w: number): number {
    const maxW =
      typeof window !== 'undefined'
        ? Math.min(460, Math.floor(window.innerWidth * 0.42))
        : 460;
    return Math.max(260, Math.min(Math.max(260, maxW), Math.round(w || 300)));
  }

  // -------------------------------------------------------------------------
  // Navigation & Overlays
  // -------------------------------------------------------------------------

  setTab(tab: TabId): void {
    if (tab !== 'player' && this.isFullscreen) {
      this.isFullscreen = false;
    }
    this.activeTab = tab;
    this.syncEmbeddedAttr();
  }

  openChannel(login: string): void {
    const normalized = normalizeLogin(login);
    if (!normalized) return;
    this.selectedChannel = normalized;
    this.setTab('channel');
    void this.ensureAvatars([normalized]);
  }

  openExploreGame(gameId: string, gameName: string): void {
    this.exploreGameFilter = { id: gameId, name: gameName };
    this.setTab('explore');
  }

  clearExploreGame(): void {
    this.exploreGameFilter = null;
  }

  toggleChatPanel(): void {
    this.chatPanelOpen = !this.chatPanelOpen;
  }

  toggleFullscreen(): void {
    if (this.activeTab !== 'player') {
      this.activeTab = 'player';
    }
    this.isFullscreen = !this.isFullscreen;
    this.syncEmbeddedAttr();
  }

  setFullscreen(value: boolean): void {
    this.isFullscreen = value;
    this.syncEmbeddedAttr();
  }

  openQuickSearch(): void {
    this.quickSearchOpen = true;
  }

  closeQuickSearch(): void {
    this.quickSearchOpen = false;
  }

  openLogs(channel?: string | null): void {
    this.logsChannel = channel ?? null;
    this.logsOpen = true;
  }

  closeLogs(): void {
    this.logsOpen = false;
  }

  // -------------------------------------------------------------------------
  // Layout sizing
  // -------------------------------------------------------------------------

  toggleSidebarCollapsed(): void {
    this.updateConfig({ sidebar_collapsed: !this.config.sidebar_collapsed });
  }

  setSidebarWidth(width: number, persist = true): void {
    const clamped = this.clampSidebarWidth(width);
    this.config.sidebar_width = clamped;
    if (typeof document !== 'undefined') {
      document.documentElement.style.setProperty('--rail-width', `${clamped}px`);
    }
    if (persist) this.scheduleConfigSave();
  }

  setChatWidth(width: number, persist = true): void {
    const clamped = this.clampChatWidth(width);
    this.config.chat_width = clamped;
    if (typeof document !== 'undefined') {
      document.documentElement.style.setProperty('--chat-width', `${clamped}px`);
    }
    if (persist) this.scheduleConfigSave();
  }

  // -------------------------------------------------------------------------
  // Config & Theme
  // -------------------------------------------------------------------------

  updateConfig(patch: Partial<Config>, immediate = false): void {
    this.config = { ...this.config, ...patch };
    this.syncLayoutVars();
    if (immediate) {
      void this.flushConfigSave();
    } else {
      this.scheduleConfigSave();
    }
  }

  private scheduleConfigSave(): void {
    if (this.configSaveTimer) clearTimeout(this.configSaveTimer);
    this.configSaveTimer = setTimeout(() => {
      void this.flushConfigSave();
    }, 260);
  }

  async flushConfigSave(): Promise<boolean> {
    if (this.configSaveTimer) {
      clearTimeout(this.configSaveTimer);
      this.configSaveTimer = null;
    }
    try {
      await ipc.saveConfig($state.snapshot(this.config));
      return true;
    } catch (err) {
      this.showToast(`No se pudo guardar la configuración: ${errText(err)}`, 'error');
      return false;
    }
  }

  async setTheme(theme: ThemeId, accent?: string): Promise<void> {
    try {
      const tokens = await ipc.setTheme(theme, accent);
      this.themeTokens = tokens;
      this.config = {
        ...this.config,
        theme,
        accent: accent ?? tokens.accent,
      };
      applyThemeTokens(tokens);
    } catch (err) {
      this.showToast(`Error al cambiar tema: ${errText(err)}`, 'error');
    }
  }

  async toggleDarkLight(): Promise<void> {
    const nextTheme: ThemeId = this.isDark ? 'broadcastlight' : 'broadcastdark';
    const preview = this.themePreviews.find((t) => t.id === nextTheme);
    await this.setTheme(nextTheme, preview?.defaultAccent);
  }

  async setCustomColors(colors: CustomColors): Promise<void> {
    try {
      const tokens = await ipc.setCustomColors(colors);
      this.themeTokens = tokens;
      this.config = { ...this.config, custom_colors: colors };
      applyThemeTokens(tokens);
    } catch (err) {
      this.showToast(`Error al aplicar colores: ${errText(err)}`, 'error');
    }
  }

  // -------------------------------------------------------------------------
  // Playback
  // -------------------------------------------------------------------------

  async playEmbedded(channel: string, audioOnly?: boolean, quality?: string): Promise<void> {
    const login = normalizeLogin(channel);
    if (!login) return;
    this.setTab('player');
    try {
      const snap = await ipc.embeddedPlay(login, audioOnly, quality);
      this.player = snap;
      this.syncEmbeddedAttr();
      this.chatPanelOpen = true;
      void chatStore.joinChannel(login);
      void this.ensureAvatars([login]);
    } catch (err) {
      this.showToast(`No se pudo reproducir ${login}: ${errText(err)}`, 'error');
    }
  }

  async playMediaEmbedded(url: string, title?: string, isVod = true): Promise<void> {
    this.setTab('player');
    try {
      const snap = await ipc.embeddedPlayMedia(url, title, isVod);
      this.player = snap;
      this.syncEmbeddedAttr();
    } catch (err) {
      this.showToast(`No se pudo reproducir el medio: ${errText(err)}`, 'error');
    }
  }

  async stopEmbedded(): Promise<void> {
    try {
      const snap = await ipc.embeddedStop();
      this.player = snap;
      this.syncEmbeddedAttr();
    } catch (err) {
      this.showToast(`Error al detener reproductor: ${errText(err)}`, 'error');
    }
  }

  async playExternal(channel: string, audioOnly?: boolean): Promise<void> {
    const login = normalizeLogin(channel);
    if (!login) return;
    try {
      await ipc.playChannel(login, audioOnly);
      this.chatPanelOpen = true;
      void chatStore.joinChannel(login);
      this.showToast(`Abriendo ${login} en reproductor externo`, 'info');
    } catch (err) {
      this.showToast(`Error al abrir ${login}: ${errText(err)}`, 'error');
    }
  }

  async stopExternal(channel: string): Promise<void> {
    try {
      await ipc.stopChannel(channel);
    } catch (err) {
      this.showToast(`Error al detener ${channel}: ${errText(err)}`, 'error');
    }
  }

  async stopAllExternal(): Promise<void> {
    try {
      await ipc.stopAll();
      this.showToast('Reproductores externos detenidos', 'info');
    } catch (err) {
      this.showToast(`Error al detener procesos: ${errText(err)}`, 'error');
    }
  }

  // -------------------------------------------------------------------------
  // Queue & Channels
  // -------------------------------------------------------------------------

  async addChannel(raw: string, display?: string, audioOnly = false): Promise<boolean> {
    const login = normalizeLogin(raw);
    if (!login) return false;
    try {
      const queue = await ipc.addChannel(login, display || login, audioOnly);
      this.queue = queue;
      this.showToast(`${display || login} añadido a la cola`, 'success');
      void this.ensureAvatars([login]);
      void this.refreshLive();
      return true;
    } catch (err) {
      this.showToast(`No se pudo añadir ${login}: ${errText(err)}`, 'error');
      return false;
    }
  }

  async removeChannel(name: string): Promise<void> {
    try {
      this.queue = await ipc.removeChannel(name);
    } catch (err) {
      this.showToast(`Error al quitar canal: ${errText(err)}`, 'error');
    }
  }

  async toggleFavorite(name: string): Promise<void> {
    const login = normalizeLogin(name);
    if (!login) return;
    try {
      const favorites = await ipc.toggleFavorite(login);
      this.config = { ...this.config, favorites };
    } catch (err) {
      this.showToast(`Error al actualizar favoritos: ${errText(err)}`, 'error');
    }
  }

  async toggleAudio(name: string): Promise<void> {
    try {
      this.queue = await ipc.toggleAudio(name);
    } catch (err) {
      this.showToast(`Error al cambiar modo audio: ${errText(err)}`, 'error');
    }
  }

  async refreshLive(): Promise<void> {
    if (this.refreshingLive) return;
    this.refreshingLive = true;
    try {
      const live = await ipc.refreshLive();
      this.live = live;
    } catch (err) {
      this.showToast(`Error al actualizar directos: ${errText(err)}`, 'error');
    } finally {
      this.refreshingLive = false;
    }
  }

  async ensureAvatars(logins: string[]): Promise<void> {
    const missing = Array.from(
      new Set(
        logins
          .map((l) => normalizeLogin(l))
          .filter((l) => l && !this.avatars[l] && !this.avatarInflight.has(l))
      )
    );
    if (missing.length === 0) return;
    for (const l of missing) this.avatarInflight.add(l);
    try {
      const fetched = await ipc.fetchAvatars(missing);
      if (fetched && Object.keys(fetched).length > 0) {
        this.avatars = { ...this.avatars, ...fetched };
      }
    } catch {
      // Soft fail for avatar fetches
    } finally {
      for (const l of missing) this.avatarInflight.delete(l);
    }
  }

  // -------------------------------------------------------------------------
  // Toasts
  // -------------------------------------------------------------------------

  showToast(message: string, level: ToastPayload['level'] = 'info', durationMs = 3600): void {
    const id = this.nextToastId++;
    const item: ToastItem = { id, message, level, createdAt: Date.now(), durationMs };
    // Cap stack to 4 visible toasts so bottom-right never crowds the stage.
    const next = [...this.toasts, item];
    if (next.length > 4) {
      const evicted = next.shift();
      if (evicted) {
        const oldTimer = this.toastTimers.get(evicted.id);
        if (oldTimer) {
          clearTimeout(oldTimer);
          this.toastTimers.delete(evicted.id);
        }
      }
    }
    this.toasts = next;
    const timer = setTimeout(() => this.dismissToast(id), durationMs);
    this.toastTimers.set(id, timer);
  }

  dismissToast(id: number): void {
    const timer = this.toastTimers.get(id);
    if (timer) {
      clearTimeout(timer);
      this.toastTimers.delete(id);
    }
    this.toasts = this.toasts.filter((t) => t.id !== id);
  }
}

async function onOrNoop<K extends keyof import('./ipc').StreamHubEvents>(
  event: K,
  handler: (payload: import('./ipc').StreamHubEvents[K]) => void
): Promise<UnlistenFn> {
  const { onEvent } = await import('./ipc');
  return onEvent(event, handler);
}

function errText(err: unknown): string {
  return err instanceof Error ? err.message : String(err);
}

export const appStore = new AppStore();
