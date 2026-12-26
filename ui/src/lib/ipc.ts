// Typed wrappers around Tauri v2 invoke() and listen() matching the StreamHub IPC contract.

import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  BootstrapPayload,
  Channel,
  ChannelProfileData,
  ChatEventDto,
  ClipInfo,
  Config,
  CustomColors,
  DetectedTools,
  DeviceFlowPrompt,
  DownloadJobDto,
  EmoteCacheEntry,
  EmoteEntryDto,
  FollowedChannel,
  Game,
  LiveInfo,
  MiningSnapshot,
  Page,
  PlayerSnapshot,
  RunningSnapshot,
  SearchData,
  StreamInfo,
  ThemeId,
  ThemeTokens,
  ToastPayload,
  UpdateStateDto,
  VideoInfo,
} from './types';

// Detect Tauri runtime so `vite` preview without native shell fails softly.
export function isTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauri()) {
    throw new Error(`Tauri IPC unavailable for command "${cmd}"`);
  }
  return invoke<T>(cmd, args);
}

// ---------------------------------------------------------------------------
// Bootstrap, Config, Credentials, Theme, System
// ---------------------------------------------------------------------------

export const ipc = {
  getBootstrap: () => call<BootstrapPayload>('get_bootstrap'),
  saveConfig: (config: Config) => call<void>('save_config', { config }),
  detectTools: () => call<DetectedTools>('detect_tools'),
  saveCredentials: (clientId: string, token: string) =>
    call<void>('save_credentials', { clientId, token }),
  clearCredentials: () => call<void>('clear_credentials'),
  setTheme: (theme: ThemeId, accent?: string) =>
    call<ThemeTokens>('set_theme', { theme, accent }),
  setCustomColors: (customColors: CustomColors) =>
    call<ThemeTokens>('set_custom_colors', { customColors }),
  getThemeTokens: () => call<ThemeTokens>('get_theme_tokens'),
  pickFile: (title?: string, filters?: [string, string[]][]) =>
    call<string | null>('pick_file', { title, filters }),
  pickFolder: (title?: string) => call<string | null>('pick_folder', { title }),
  openExternal: (url: string) => call<void>('open_external', { url }),
  revealPath: (path: string) => call<void>('reveal_path', { path }),
  getLogs: (channel?: string | null) => call<string>('get_logs', { channel: channel ?? null }),

  // -------------------------------------------------------------------------
  // Twitch Data & Discovery
  // -------------------------------------------------------------------------

  refreshLive: () => call<Record<string, LiveInfo>>('refresh_live'),
  fetchFollowed: (cursor?: string | null) =>
    call<Page<FollowedChannel>>('fetch_followed', { cursor: cursor ?? null }),
  fetchGames: (cursor?: string | null) =>
    call<Page<Game>>('fetch_games', { cursor: cursor ?? null }),
  fetchExploreStreams: (gameId?: string | null, cursor?: string | null) =>
    call<Page<StreamInfo>>('fetch_explore_streams', {
      gameId: gameId ?? null,
      cursor: cursor ?? null,
    }),
  searchTwitch: (query: string) => call<SearchData>('search_twitch', { query }),
  searchMoreCategories: (query: string, cursor: string) =>
    call<Page<Game>>('search_more_categories', { query, cursor }),
  fetchChannelProfile: (login: string) =>
    call<ChannelProfileData>('fetch_channel_profile', { login }),
  fetchChannelVideos: (userId: string, sort?: string, cursor?: string | null) =>
    call<Page<VideoInfo>>('fetch_channel_videos', {
      userId,
      sort: sort ?? 'time',
      cursor: cursor ?? null,
    }),
  fetchChannelClips: (userId: string, period?: string, cursor?: string | null) =>
    call<Page<ClipInfo>>('fetch_channel_clips', {
      userId,
      period: period ?? 'week',
      cursor: cursor ?? null,
    }),
  fetchAvatars: (logins: string[]) => call<Record<string, string>>('fetch_avatars', { logins }),

  // -------------------------------------------------------------------------
  // Queue Management
  // -------------------------------------------------------------------------

  addChannel: (name: string, display?: string, audioOnly?: boolean) =>
    call<Channel[]>('add_channel', { name, display, audioOnly }),
  removeChannel: (name: string) => call<Channel[]>('remove_channel', { name }),
  toggleFavorite: (name: string) => call<string[]>('toggle_favorite', { name }),
  toggleAudio: (name: string) => call<Channel[]>('toggle_audio', { name }),

  // -------------------------------------------------------------------------
  // Playback (External & Embedded)
  // -------------------------------------------------------------------------

  playChannel: (name: string, audioOnly?: boolean) =>
    call<void>('play_channel', { name, audioOnly }),
  playQueueAll: () => call<void>('play_queue_all'),
  playQueueGrid: () => call<void>('play_queue_grid'),
  stopChannel: (name: string) => call<void>('stop_channel', { name }),
  stopAll: () => call<void>('stop_all'),
  playMediaExternal: (url: string, title?: string) =>
    call<void>('play_media_external', { url, title }),

  embeddedPlay: (channel: string, audioOnly?: boolean, quality?: string) =>
    call<PlayerSnapshot>('embedded_play', { channel, audioOnly, quality }),
  embeddedPlayMedia: (url: string, title?: string, isVod?: boolean) =>
    call<PlayerSnapshot>('embedded_play_media', { url, title, isVod }),
  embeddedStop: () => call<PlayerSnapshot>('embedded_stop'),
  embeddedSetBounds: (x: number, y: number, w: number, h: number, visible: boolean) =>
    call<void>('embedded_set_bounds', { x, y, w, h, visible }),
  embeddedTogglePause: () => call<void>('embedded_toggle_pause'),
  embeddedToggleMute: () => call<void>('embedded_toggle_mute'),
  embeddedSetVolume: (volume: number) => call<void>('embedded_set_volume', { volume }),
  embeddedSetQuality: (quality: string) => call<void>('embedded_set_quality', { quality }),
  embeddedSetAudioOnly: (audioOnly: boolean) =>
    call<void>('embedded_set_audio_only', { audioOnly }),
  embeddedSeek: (seconds: number, relative?: boolean) =>
    call<void>('embedded_seek', { seconds, relative: relative ?? false }),
  embeddedOpenExternal: () => call<void>('embedded_open_external'),

  // -------------------------------------------------------------------------
  // Chat & Emotes
  // -------------------------------------------------------------------------

  chatJoin: (channel: string) => call<void>('chat_join', { channel }),
  chatPart: (channel: string) => call<void>('chat_part', { channel }),
  chatSend: (channel: string, message: string, replyParentId?: string | null) =>
    call<void>('chat_send', {
      channel,
      message,
      replyParentId: replyParentId ?? null,
    }),
  chatWhisper: (target: string, message: string) =>
    call<void>('chat_whisper', { target, message }),
  chatLoadHistory: (channel: string) =>
    call<ChatEventDto[]>('chat_load_history', { channel }),
  chatGetEmotes: (channel: string) =>
    call<EmoteEntryDto[]>('chat_get_emotes', { channel }),
  emoteCacheScan: () => call<EmoteCacheEntry[]>('emote_cache_scan'),
  emoteCacheClear: (channel?: string | null) =>
    call<void>('emote_cache_clear', { channel: channel ?? null }),

  // -------------------------------------------------------------------------
  // Mining & Channel Points
  // -------------------------------------------------------------------------

  miningStartDeviceAuth: () => call<DeviceFlowPrompt>('mining_start_device_auth'),
  miningCancelDeviceAuth: () => call<void>('mining_cancel_device_auth'),
  miningLogout: () => call<void>('mining_logout'),
  miningStart: () => call<void>('mining_start'),
  miningStop: () => call<void>('mining_stop'),
  miningRefreshChannel: (channel: string) =>
    call<void>('mining_refresh_channel', { channel }),
  miningRedeemReward: (channelId: string, rewardId: string, userInput?: string | null) =>
    call<void>('mining_redeem_reward', {
      channelId,
      rewardId,
      userInput: userInput ?? null,
    }),
  miningClaimChest: (channel: string, channelId: string, claimId: string) =>
    call<void>('mining_claim_chest', { channel, channelId, claimId }),

  // -------------------------------------------------------------------------
  // Downloads
  // -------------------------------------------------------------------------

  downloadStart: (
    channel: string,
    title: string,
    url: string,
    kind: 'vod' | 'clip',
    quality: string,
    destDir?: string | null
  ) =>
    call<DownloadJobDto>('download_start', {
      channel,
      title,
      url,
      kind,
      quality,
      destDir: destDir ?? null,
    }),
  downloadCancel: (id: number) => call<void>('download_cancel', { id }),
  downloadList: () => call<DownloadJobDto[]>('download_list'),

  // -------------------------------------------------------------------------
  // Updater
  // -------------------------------------------------------------------------

  updaterCheck: () => call<UpdateStateDto>('updater_check'),
  updaterDownload: () => call<void>('updater_download'),
  updaterApplyRestart: () => call<void>('updater_apply_restart'),
};

// ---------------------------------------------------------------------------
// Typed Event Subscriptions
// ---------------------------------------------------------------------------

export interface StreamHubEvents {
  'live://updated': Record<string, LiveInfo>;
  'running://updated': RunningSnapshot;
  'player://snapshot': PlayerSnapshot;
  'chat://event': ChatEventDto;
  'chat://status': { connected: boolean; channel?: string };
  'chat://emotes-updated': { channel: string };
  'mining://state': MiningSnapshot;
  'download://updated': DownloadJobDto[];
  'updater://state': UpdateStateDto;
  'toast://show': ToastPayload;
}

export async function onEvent<K extends keyof StreamHubEvents>(
  event: K,
  handler: (payload: StreamHubEvents[K]) => void
): Promise<UnlistenFn> {
  if (!isTauri()) {
    return () => {};
  }
  return listen<StreamHubEvents[K]>(event, (ev) => handler(ev.payload));
}
