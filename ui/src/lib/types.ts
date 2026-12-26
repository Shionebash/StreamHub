// Shared IPC contract between Rust backend (src-tauri/) and Svelte 5 frontend (ui/).
// Single source of truth for DTOs, events, and command payloads.

export type TabId =
  | 'player'
  | 'queue'
  | 'favorites'
  | 'followed'
  | 'explore'
  | 'channel'
  | 'settings';

export type PlayerKind = 'mpv' | 'vlc';
export type ViewMode = 'list' | 'grid';
export type RenderBackend = 'glow' | 'wgpu';

export type ThemeId =
  | 'broadcastdark'
  | 'broadcastlight'
  | 'cozydark'
  | 'cozylight'
  | 'postknight'
  | 'night'
  | 'forest'
  | 'ocean'
  | 'sakura';

export interface CustomColors {
  bg: string | null;
  surface: string | null;
  accent: string | null;
  live: string | null;
  secondary: string | null;
  text: string | null;
}

export interface Config {
  player: PlayerKind;
  renderer: RenderBackend;
  embedded: boolean;
  quality: string;
  mpv: string;
  vlc: string;
  streamlink: string;
  ffmpeg: string;
  width: number;
  height: number;
  hwaccel: boolean;
  hw_gpu: string;
  client_id: string;
  favorites: string[];
  chatterino: string;
  accent: string;
  text_only: boolean;
  theme: ThemeId;
  view: ViewMode;
  chat_width: number;
  config_version?: number;
  chat_font: number;
  chat_badges: boolean;
  chat_time: boolean;
  chat_alt: boolean;
  sidebar_collapsed: boolean;
  sidebar_width: number;
  compact: boolean;
  custom_colors: CustomColors;
  auto_update: boolean;
  embedded_volume: number;
  embedded_muted: boolean;
}

export interface ThemeTokens {
  themeId: string;
  label: string;
  isDark: boolean;
  bg: string;
  surface: string;
  surface2: string;
  surface3: string;
  border: string;
  border2: string;
  text: string;
  muted: string;
  dim: string;
  accent: string;
  accentWeak: string;
  accentMid: string;
  onAccent: string;
  green: string;
  red: string;
  gold: string;
  blue: string;
  railBg: string;
  railSurface: string;
  railBorder: string;
  railText: string;
  railMuted: string;
  railDim: string;
}

export interface ThemePreview {
  id: ThemeId;
  label: string;
  isDark: boolean;
  defaultAccent: string;
  railBg: string;
  bg: string;
  surface: string;
  accent: string;
  red: string;
}

export interface Channel {
  name: string;
  display: string;
  audio_only: boolean;
}

export interface LiveInfo {
  live: boolean;
  viewers: number;
  game: string;
  title: string;
  thumbnail_url: string;
  user_id: string;
}

export interface UserInfo {
  id: string;
  login: string;
  display_name: string;
  profile_image_url: string;
  offline_image_url: string;
  description: string;
  broadcaster_type: string;
  created_at: string;
}

export interface FollowedChannel {
  broadcaster_id: string;
  broadcaster_login: string;
  broadcaster_name: string;
  followed_at: string;
}

export interface Game {
  id: string;
  name: string;
  box_art_url: string;
}

export interface StreamInfo {
  user_login: string;
  user_id: string;
  user_name: string;
  game_name: string;
  title: string;
  viewer_count: number;
  thumbnail_url: string;
  started_at: string;
  type: string;
}

export interface SearchResult {
  id: string;
  broadcaster_login: string;
  display_name: string;
  game_name: string;
  title: string;
  is_live: boolean;
  thumbnail_url: string;
  started_at: string;
  viewer_count: number;
}

export interface VideoInfo {
  id: string;
  user_id: string;
  user_login: string;
  user_name: string;
  title: string;
  description: string;
  created_at: string;
  published_at: string;
  url: string;
  thumbnail_url: string;
  view_count: number;
  language: string;
  type: string;
  duration: string;
}

export interface ClipInfo {
  id: string;
  url: string;
  embed_url: string;
  broadcaster_id: string;
  broadcaster_name: string;
  creator_name: string;
  video_id: string;
  game_id: string;
  language: string;
  title: string;
  view_count: number;
  created_at: string;
  thumbnail_url: string;
  duration: number;
}

export interface Page<T> {
  items: T[];
  cursor: string | null;
}

export interface SearchData {
  query: string;
  channels: SearchResult[];
  categories: Game[];
  categoriesCursor: string | null;
}

export interface ChannelProfileData {
  user: UserInfo;
  stream: StreamInfo | null;
}

export type PlayerPhase =
  | 'idle'
  | 'resolving'
  | 'loading'
  | 'playing'
  | 'buffering'
  | 'paused'
  | 'ended'
  | 'error';

export interface PlayerSnapshot {
  active: boolean;
  channel: string;
  title: string | null;
  isVod: boolean;
  phase: PlayerPhase;
  phaseLabel: string;
  quality: string;
  audioOnly: boolean;
  volume: number;
  muted: boolean;
  paused: boolean;
  timePos: number;
  duration: number;
  startedAtMs: number | null;
  error: string | null;
}

export interface RunningSnapshot {
  external: string[];
  media: string[];
  launching: string[];
}

export interface ChatEmoteSpan {
  id: string;
  start: number;
  end: number;
}

export type ChatEventKind =
  | 'message'
  | 'system'
  | 'notice'
  | 'whisper'
  | 'action'
  | 'status'
  | 'emoteSets'
  | 'delete'
  | 'clear';

export interface ChatEventDto {
  kind: ChatEventKind;
  channel: string;
  login: string;
  display: string;
  color: string | null;
  badges: string[];
  text: string;
  emotes: ChatEmoteSpan[];
  bits: number;
  atMs: number;
  connected: boolean | null;
  id: string;
  reply: [string, string] | null;
}

export type EmoteOrigin = '7TV' | 'Twitch' | 'BTTV' | 'FFZ';

export interface EmoteEntryDto {
  name: string;
  url: string;
  origin: EmoteOrigin;
  owner: string;
}

export interface EmoteCacheEntry {
  channel: string;
  bytes: number;
  files: number;
  updated: number | null;
}

export interface DeviceFlowPrompt {
  device_code: string;
  user_code: string;
  verification_uri: string;
  interval: number;
  expires_in: number;
}

export interface DeviceAuthState {
  prompt: DeviceFlowPrompt | null;
  error: string | null;
}

export interface CustomReward {
  id: string;
  title: string;
  prompt: string;
  cost: number;
  background_color: string;
  is_enabled: boolean;
  is_paused: boolean;
  is_in_stock: boolean;
  is_user_input_required: boolean;
  cooldown_expires_at: string | null;
}

export interface ChannelPointsContext {
  channel_id: string;
  points_name: string;
  is_enabled: boolean;
  balance: number | null;
  available_claim_id: string | null;
  rewards: CustomReward[];
}

export interface Chest {
  channel: string;
  channel_id: string;
  claim_id: string;
  points: number;
}

export interface MiningSnapshot {
  running: boolean;
  connected: boolean;
  hasToken: boolean;
  pubsubUnavailable: boolean;
  authError: string | null;
  points: Record<string, number>;
  contexts: Record<string, ChannelPointsContext>;
  watchTicks: Record<string, number>;
  chests: Chest[];
  drops: Record<string, [number, number]>;
  log: string[];
  deviceAuth: DeviceAuthState | null;
}

export type DownloadStatusDto =
  | { type: 'starting' }
  | { type: 'downloading'; bytes: number }
  | { type: 'remuxing' }
  | { type: 'done'; path: string; bytes: number }
  | { type: 'failed'; error: string }
  | { type: 'cancelled' };

export interface DownloadJobDto {
  id: number;
  channel: string;
  title: string;
  kind: 'vod' | 'clip';
  quality: string;
  destDir: string;
  status: DownloadStatusDto;
  startedAtMs: number;
}

export interface ReleaseInfo {
  tag: string;
  versionLabel: string;
  htmlUrl: string;
  notes: string;
  assetName: string | null;
  assetKind: 'installer' | 'zip' | 'standaloneExe' | null;
  downloadUrl: string | null;
  checksumUrl: string | null;
}

export type UpdateStateDto =
  | { state: 'idle' }
  | { state: 'checking' }
  | { state: 'upToDate'; latest: string | null }
  | { state: 'available'; release: ReleaseInfo }
  | { state: 'downloading'; label: string }
  | { state: 'ready'; versionLabel: string }
  | { state: 'error'; message: string };

export interface ToastPayload {
  message: string;
  level: 'info' | 'success' | 'error';
}

export interface DetectedTools {
  mpv: string | null;
  vlc: string | null;
  streamlink: string | null;
  ffmpeg: string | null;
  chatterino: string | null;
}

export interface BootstrapPayload {
  config: Config;
  hasCreds: boolean;
  tokenMasked: boolean;
  myLogin: string;
  version: string;
  queue: Channel[];
  live: Record<string, LiveInfo>;
  avatars: Record<string, string>;
  themeTokens: ThemeTokens;
  themePreviews: ThemePreview[];
  player: PlayerSnapshot;
  running: RunningSnapshot;
  mining: MiningSnapshot;
  downloads: DownloadJobDto[];
  updater: UpdateStateDto;
  chatConnected: boolean;
  chatChannels: string[];
  defaultDownloadDir: string;
  isInstalledMode: boolean;
}
