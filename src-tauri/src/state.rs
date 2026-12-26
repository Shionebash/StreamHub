use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use crate::config::{self, Config};
use crate::downloader::{self, DownloadEvent, DownloadStatus, MediaKind};
use crate::embedded_win::{EmbeddedWinPlayer, PlayerSnapshot};
use crate::gql::{ChannelPointsContext, DeviceAuthEvent, DeviceFlowPrompt, GqlClient};
use crate::theme::{self, ThemeTokens};
use crate::twitch::{FollowedChannel, StreamInfo, TwitchClient};
use crate::{chat, emote_cache, emotes, mining, player, seven_tv, sevent, updater};

// ---------------------------------------------------------------------------
// Shared IPC DTOs (mirrors ui/src/lib/types.ts)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Channel {
    pub name: String,
    #[serde(default)]
    pub display: String,
    #[serde(default)]
    pub audio_only: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LiveInfo {
    pub live: bool,
    pub viewers: u64,
    pub game: String,
    pub title: String,
    pub thumbnail_url: String,
    pub user_id: String,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct RunningSnapshot {
    pub external: Vec<String>,
    pub media: Vec<String>,
    pub launching: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ChatEmoteSpan {
    pub id: String,
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ChatEventKind {
    Message,
    System,
    Notice,
    Whisper,
    Action,
    Status,
    EmoteSets,
    Delete,
    Clear,
}

impl From<chat::Kind> for ChatEventKind {
    fn from(kind: chat::Kind) -> Self {
        match kind {
            chat::Kind::Message => Self::Message,
            chat::Kind::System => Self::System,
            chat::Kind::Notice => Self::Notice,
            chat::Kind::Whisper => Self::Whisper,
            chat::Kind::Action => Self::Action,
            chat::Kind::Status => Self::Status,
            chat::Kind::EmoteSets => Self::EmoteSets,
            chat::Kind::Delete => Self::Delete,
            chat::Kind::Clear => Self::Clear,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatEventDto {
    pub kind: ChatEventKind,
    pub channel: String,
    pub login: String,
    pub display: String,
    pub color: Option<String>,
    pub badges: Vec<String>,
    pub text: String,
    pub emotes: Vec<ChatEmoteSpan>,
    pub bits: u32,
    pub at_ms: u64,
    pub connected: Option<bool>,
    pub id: String,
    pub reply: Option<(String, String)>,
}

impl From<&chat::ChatEvent> for ChatEventDto {
    fn from(ev: &chat::ChatEvent) -> Self {
        let at_ms = ev
            .at
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or_else(|_| now_ms());
        Self {
            kind: ev.kind.into(),
            channel: ev.channel.clone(),
            login: ev.login.clone(),
            display: ev.display.clone(),
            color: ev.color.clone(),
            badges: ev.badges.clone(),
            text: ev.text.clone(),
            emotes: ev
                .emotes
                .iter()
                .map(|e| ChatEmoteSpan {
                    id: e.id.clone(),
                    start: e.start,
                    end: e.end,
                })
                .collect(),
            bits: ev.bits,
            at_ms,
            connected: ev.connected,
            id: ev.id.clone(),
            reply: ev.reply.clone(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum EmoteOrigin {
    #[serde(rename = "7TV")]
    SevenTv,
    Twitch,
    #[serde(rename = "BTTV")]
    Bttv,
    #[serde(rename = "FFZ")]
    Ffz,
}

#[derive(Clone, Debug, Serialize)]
pub struct EmoteEntryDto {
    pub name: String,
    pub url: String,
    pub origin: EmoteOrigin,
    pub owner: String,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct DeviceAuthState {
    pub prompt: Option<DeviceFlowPrompt>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MiningSnapshot {
    pub running: bool,
    pub connected: bool,
    pub has_token: bool,
    pub pubsub_unavailable: bool,
    pub auth_error: Option<String>,
    pub points: HashMap<String, u64>,
    pub contexts: HashMap<String, ChannelPointsContext>,
    pub watch_ticks: HashMap<String, u64>,
    pub chests: Vec<mining::Chest>,
    pub drops: HashMap<String, (u64, u64)>,
    pub log: Vec<String>,
    pub device_auth: Option<DeviceAuthState>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadJobDto {
    pub id: u64,
    pub channel: String,
    pub title: String,
    pub kind: MediaKind,
    pub quality: String,
    pub dest_dir: String,
    pub status: DownloadStatus,
    pub started_at_ms: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum UpdateStateDto {
    Idle,
    Checking,
    UpToDate { latest: Option<String> },
    Available { release: updater::ReleaseInfo },
    Downloading { label: String },
    #[serde(rename_all = "camelCase")]
    Ready { version_label: String },
    Error { message: String },
}

#[derive(Clone, Debug, Serialize)]
pub struct ToastPayload {
    pub message: String,
    pub level: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BootstrapPayload {
    pub config: Config,
    pub has_creds: bool,
    pub token_masked: bool,
    pub my_login: String,
    pub version: String,
    pub queue: Vec<Channel>,
    pub live: HashMap<String, LiveInfo>,
    pub avatars: HashMap<String, String>,
    pub theme_tokens: ThemeTokens,
    pub theme_previews: Vec<theme::ThemePreview>,
    pub player: PlayerSnapshot,
    pub running: RunningSnapshot,
    pub mining: MiningSnapshot,
    pub downloads: Vec<DownloadJobDto>,
    pub updater: UpdateStateDto,
    pub chat_connected: bool,
    pub chat_channels: Vec<String>,
    pub default_download_dir: String,
    pub is_installed_mode: bool,
}

#[derive(Serialize, Deserialize, Default)]
struct PersistedQueue {
    #[serde(default)]
    queue: Vec<Channel>,
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn queue_path() -> PathBuf {
    config::data_dir().join("queue.json")
}

pub fn load_queue() -> Vec<Channel> {
    let path = queue_path();
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<PersistedQueue>(text.trim_start_matches('\u{feff}')).ok())
        .map(|p| p.queue)
        .unwrap_or_default()
}

pub fn save_queue_atomic(queue: &[Channel]) -> Result<(), String> {
    let path = queue_path();
    let tmp = path.with_extension("json.tmp");
    let text = serde_json::to_string_pretty(&PersistedQueue {
        queue: queue.to_vec(),
    })
    .map_err(|e| e.to_string())?;
    fs::write(&tmp, text).map_err(|e| format!("no se pudo escribir {}: {e}", tmp.display()))?;
    fs::rename(&tmp, &path).map_err(|e| format!("no se pudo mover {}: {e}", tmp.display()))?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Thread-safe Application State
// ---------------------------------------------------------------------------

pub struct AppInner {
    pub cfg: Config,
    pub token: String,
    pub my_login: String,
    pub my_id: String,
    pub followed: Vec<FollowedChannel>,
    pub queue: Vec<Channel>,
    pub live: HashMap<String, LiveInfo>,
    pub avatars: HashMap<String, String>,
    pub channel_ids: HashMap<String, String>,

    // External players
    pub running: HashMap<String, player::RunningStream>,
    pub media_running: Vec<(String, player::RunningStream)>,
    pub launching: HashSet<String>,

    // Embedded libmpv player
    pub embedded: Option<EmbeddedWinPlayer>,
    pub last_embedded_bounds: Option<(i32, i32, i32, i32, bool)>,

    // Chat & emotes
    pub chat_tx: Option<tokio::sync::mpsc::UnboundedSender<chat::Command>>,
    pub chat_thread: Option<std::thread::JoinHandle<()>>,
    pub chat_events_tx: Sender<chat::ChatEvent>,
    pub chat_channels: Vec<String>,
    pub chat_connected: bool,
    pub chat_emote_sets: Vec<String>,
    pub my_emotes: Vec<(String, String, String)>,
    pub my_emotes_fetched: bool,
    pub seven_global: Vec<seven_tv::SevenEmote>,
    pub seven_global_loading: bool,
    pub seven_mine: Vec<seven_tv::SevenEmote>,
    pub seven_mine_loading: bool,
    pub seven_channel: HashMap<String, Vec<seven_tv::SevenEmote>>,
    pub external_global: Vec<(String, String)>,
    pub external_global_sources: HashSet<String>,
    pub external_channel: HashMap<String, Vec<(String, String)>>,
    pub external_sources: HashSet<(String, String)>,
    pub sevent_events_tx: Sender<sevent::Event>,
    pub sevent_stops: HashMap<String, Arc<AtomicBool>>,
    pub sevent_id_to_login: HashMap<String, String>,
    pub emote_generation: u64,

    // Channel points mining
    pub mining_tx: Option<Sender<mining::Command>>,
    pub mining_stop: Option<Arc<AtomicBool>>,
    pub mining_events_tx: Sender<mining::Event>,
    pub mining_token: String,
    pub mining_running: bool,
    pub mining_connected: bool,
    pub mining_pubsub_unavailable: bool,
    pub mining_auth_error: Option<String>,
    pub mining_points: HashMap<String, u64>,
    pub mining_contexts: HashMap<String, ChannelPointsContext>,
    pub mining_watch_ticks: HashMap<String, u64>,
    pub mining_chests: Vec<mining::Chest>,
    pub mining_drops: HashMap<String, (u64, u64)>,
    pub mining_log: Vec<String>,
    pub device_auth: Option<DeviceAuthState>,
    pub device_auth_stop: Option<Arc<AtomicBool>>,

    // Downloads
    pub downloads: Vec<DownloadJobDto>,
    pub download_cancels: HashMap<u64, Arc<AtomicBool>>,
    pub download_events_tx: Sender<DownloadEvent>,
    pub next_dl_id: u64,

    // Updater
    pub update_state: UpdateStateDto,
    pub available_release: Option<updater::ReleaseInfo>,
    pub staged_update: Option<updater::StagedUpdate>,
    pub last_update_check: Instant,

    // Background guards
    pub busy_live: bool,
    pub last_live_refresh: Instant,
}

pub struct AppChannels {
    pub chat_rx: Option<std::sync::mpsc::Receiver<chat::ChatEvent>>,
    pub mining_rx: Option<std::sync::mpsc::Receiver<mining::Event>>,
    pub sevent_rx: Option<std::sync::mpsc::Receiver<sevent::Event>>,
    pub download_rx: Option<std::sync::mpsc::Receiver<DownloadEvent>>,
}

#[derive(Clone)]
pub struct AppState {
    pub inner: Arc<Mutex<AppInner>>,
    pub channels: Arc<Mutex<AppChannels>>,
}

impl AppState {
    pub fn new() -> Self {
        let cfg = Config::load();
        let token = config::load_token().unwrap_or_default();
        let mining_token = config::load_mining_token().unwrap_or_default();
        let queue = load_queue();

        let (chat_events_tx, chat_rx) = std::sync::mpsc::channel();
        let (mining_events_tx, mining_rx) = std::sync::mpsc::channel();
        let (sevent_events_tx, sevent_rx) = std::sync::mpsc::channel();
        let (download_events_tx, download_rx) = std::sync::mpsc::channel();

        let inner = AppInner {
            cfg,
            token,
            my_login: String::new(),
            my_id: String::new(),
            followed: Vec::new(),
            queue,
            live: HashMap::new(),
            avatars: HashMap::new(),
            channel_ids: HashMap::new(),
            running: HashMap::new(),
            media_running: Vec::new(),
            launching: HashSet::new(),
            embedded: None,
            last_embedded_bounds: None,
            chat_tx: None,
            chat_thread: None,
            chat_events_tx,
            chat_channels: Vec::new(),
            chat_connected: false,
            chat_emote_sets: Vec::new(),
            my_emotes: Vec::new(),
            my_emotes_fetched: false,
            seven_global: Vec::new(),
            seven_global_loading: false,
            seven_mine: Vec::new(),
            seven_mine_loading: false,
            seven_channel: HashMap::new(),
            external_global: Vec::new(),
            external_global_sources: HashSet::new(),
            external_channel: HashMap::new(),
            external_sources: HashSet::new(),
            sevent_events_tx,
            sevent_stops: HashMap::new(),
            sevent_id_to_login: HashMap::new(),
            emote_generation: 0,
            mining_tx: None,
            mining_stop: None,
            mining_events_tx,
            mining_token,
            mining_running: false,
            mining_connected: false,
            mining_pubsub_unavailable: false,
            mining_auth_error: None,
            mining_points: HashMap::new(),
            mining_contexts: HashMap::new(),
            mining_watch_ticks: HashMap::new(),
            mining_chests: Vec::new(),
            mining_drops: HashMap::new(),
            mining_log: Vec::new(),
            device_auth: None,
            device_auth_stop: None,
            downloads: Vec::new(),
            download_cancels: HashMap::new(),
            download_events_tx,
            next_dl_id: 1,
            update_state: UpdateStateDto::Idle,
            available_release: None,
            staged_update: None,
            last_update_check: Instant::now(),
            busy_live: false,
            last_live_refresh: Instant::now(),
        };

        Self {
            inner: Arc::new(Mutex::new(inner)),
            channels: Arc::new(Mutex::new(AppChannels {
                chat_rx: Some(chat_rx),
                mining_rx: Some(mining_rx),
                sevent_rx: Some(sevent_rx),
                download_rx: Some(download_rx),
            })),
        }
    }

    pub fn lock(&self) -> std::sync::MutexGuard<'_, AppInner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn credentials(&self) -> Option<(String, String)> {
        let g = self.lock();
        let client_id = g.cfg.client_id.trim().to_string();
        let token = g.token.trim().to_string();
        if client_id.is_empty() || token.is_empty() {
            None
        } else {
            Some((client_id, token))
        }
    }

    pub fn player_snapshot(&self) -> PlayerSnapshot {
        let g = self.lock();
        if let Some(ref player) = g.embedded {
            player.snapshot()
        } else {
            PlayerSnapshot::idle(
                g.cfg.embedded_volume,
                g.cfg.embedded_muted,
                &g.cfg.quality,
            )
        }
    }

    pub fn running_snapshot(&self) -> RunningSnapshot {
        let g = self.lock();
        let mut external: Vec<String> = g.running.keys().cloned().collect();
        external.sort();
        let mut media: Vec<String> = g.media_running.iter().map(|(k, _)| k.clone()).collect();
        media.sort();
        let mut launching: Vec<String> = g.launching.iter().cloned().collect();
        launching.sort();
        RunningSnapshot {
            external,
            media,
            launching,
        }
    }

    pub fn mining_snapshot(&self) -> MiningSnapshot {
        let g = self.lock();
        MiningSnapshot {
            running: g.mining_running,
            connected: g.mining_connected,
            has_token: !g.mining_token.trim().is_empty(),
            pubsub_unavailable: g.mining_pubsub_unavailable,
            auth_error: g.mining_auth_error.clone(),
            points: g.mining_points.clone(),
            contexts: g.mining_contexts.clone(),
            watch_ticks: g.mining_watch_ticks.clone(),
            chests: g.mining_chests.clone(),
            drops: g.mining_drops.clone(),
            log: g.mining_log.clone(),
            device_auth: g.device_auth.clone(),
        }
    }

    pub fn bootstrap_payload(&self) -> BootstrapPayload {
        let g = self.lock();
        let theme_tokens =
            theme::tokens_for(g.cfg.theme, &g.cfg.accent, &g.cfg.custom_colors);
        let player_snap = if let Some(ref player) = g.embedded {
            player.snapshot()
        } else {
            PlayerSnapshot::idle(
                g.cfg.embedded_volume,
                g.cfg.embedded_muted,
                &g.cfg.quality,
            )
        };
        let mut external: Vec<String> = g.running.keys().cloned().collect();
        external.sort();
        let mut media: Vec<String> = g.media_running.iter().map(|(k, _)| k.clone()).collect();
        media.sort();
        let mut launching: Vec<String> = g.launching.iter().cloned().collect();
        launching.sort();

        BootstrapPayload {
            config: g.cfg.clone(),
            has_creds: !g.cfg.client_id.trim().is_empty() && !g.token.trim().is_empty(),
            token_masked: !g.token.trim().is_empty(),
            my_login: g.my_login.clone(),
            version: updater::CURRENT_VERSION.to_string(),
            queue: g.queue.clone(),
            live: g.live.clone(),
            avatars: g.avatars.clone(),
            theme_tokens,
            theme_previews: theme::all_theme_previews(),
            player: player_snap,
            running: RunningSnapshot {
                external,
                media,
                launching,
            },
            mining: MiningSnapshot {
                running: g.mining_running,
                connected: g.mining_connected,
                has_token: !g.mining_token.trim().is_empty(),
                pubsub_unavailable: g.mining_pubsub_unavailable,
                auth_error: g.mining_auth_error.clone(),
                points: g.mining_points.clone(),
                contexts: g.mining_contexts.clone(),
                watch_ticks: g.mining_watch_ticks.clone(),
                chests: g.mining_chests.clone(),
                drops: g.mining_drops.clone(),
                log: g.mining_log.clone(),
                device_auth: g.device_auth.clone(),
            },
            downloads: g.downloads.clone(),
            updater: g.update_state.clone(),
            chat_connected: g.chat_connected,
            chat_channels: g.chat_channels.clone(),
            default_download_dir: downloader::default_download_dir()
                .to_string_lossy()
                .to_string(),
            is_installed_mode: updater::is_installed_mode(),
        }
    }

    pub fn emit_toast(app: &AppHandle, message: impl Into<String>, level: &str) {
        let _ = app.emit(
            "toast://show",
            ToastPayload {
                message: message.into(),
                level: level.to_string(),
            },
        );
    }

    pub fn emit_live(&self, app: &AppHandle) {
        let live = self.lock().live.clone();
        let _ = app.emit("live://updated", live);
    }

    pub fn emit_running(&self, app: &AppHandle) {
        let snap = self.running_snapshot();
        let _ = app.emit("running://updated", snap);
    }

    pub fn emit_mining(&self, app: &AppHandle) {
        let snap = self.mining_snapshot();
        let _ = app.emit("mining://state", snap);
    }

    pub fn emit_downloads(&self, app: &AppHandle) {
        let jobs = self.lock().downloads.clone();
        let _ = app.emit("download://updated", jobs);
    }

    pub fn emit_updater(&self, app: &AppHandle) {
        let state = self.lock().update_state.clone();
        let _ = app.emit("updater://state", state);
    }

    pub fn emit_player(&self, app: &AppHandle) {
        let snap = self.player_snapshot();
        let _ = app.emit("player://snapshot", snap);
    }

    pub fn emit_emotes_updated(app: &AppHandle, channel: &str) {
        let _ = app.emit(
            "chat://emotes-updated",
            serde_json::json!({ "channel": channel }),
        );
    }

    pub fn push_mining_log(&self, line: impl Into<String>) {
        let mut g = self.lock();
        g.mining_log.push(line.into());
        if g.mining_log.len() > 200 {
            let excess = g.mining_log.len() - 200;
            g.mining_log.drain(0..excess);
        }
    }

    // -- Identity & Live refresh -------------------------------------------

    pub fn spawn_identity_refresh(&self, app: AppHandle) {
        let Some((client_id, token)) = self.credentials() else {
            return;
        };
        let state = self.clone();
        std::thread::Builder::new()
            .name("identity".into())
            .spawn(move || {
                let Ok(client) = TwitchClient::new(&client_id, &token) else {
                    return;
                };
                if let Ok(Some(me)) = client.get_me() {
                    let login = me.login.to_lowercase();
                    let id = me.id.clone();
                    let avatar = me.profile_image_url.clone();
                    let followed = client.get_followed(&id).unwrap_or_default();
                    {
                        let mut g = state.lock();
                        g.my_login = login.clone();
                        g.my_id = id.clone();
                        g.channel_ids.insert(login.clone(), id.clone());
                        if !avatar.is_empty() {
                            g.avatars.insert(login.clone(), avatar);
                        }
                        if !followed.is_empty() {
                            for f in &followed {
                                if !f.broadcaster_id.is_empty() {
                                    g.channel_ids.insert(
                                        f.broadcaster_login.to_lowercase(),
                                        f.broadcaster_id.clone(),
                                    );
                                }
                            }
                            g.followed = followed;
                        }
                    }
                    state.load_seven_mine(app.clone());
                    state.spawn_live_refresh(app);
                }
            })
            .ok();
    }

    pub fn spawn_live_refresh(&self, app: AppHandle) {
        let (client_id, token, my_id, other_logins, all_logins) = {
            let mut g = self.lock();
            if g.busy_live {
                return;
            }
            let client_id = g.cfg.client_id.trim().to_string();
            let token = g.token.trim().to_string();
            if client_id.is_empty() || token.is_empty() {
                return;
            }
            let mut other_logins = Vec::new();
            for ch in &g.queue {
                push_unique_login(&mut other_logins, &ch.name);
            }
            for fav in &g.cfg.favorites {
                push_unique_login(&mut other_logins, fav);
            }
            let mut all_logins = other_logins.clone();
            for f in &g.followed {
                push_unique_login(&mut all_logins, &f.broadcaster_login);
            }
            if all_logins.is_empty() && g.my_id.is_empty() {
                return;
            }
            g.busy_live = true;
            g.last_live_refresh = Instant::now();
            (client_id, token, g.my_id.clone(), other_logins, all_logins)
        };

        let state = self.clone();
        std::thread::Builder::new()
            .name("live-refresh".into())
            .spawn(move || {
                let res = fetch_live_map(&client_id, &token, &my_id, &other_logins, &all_logins);
                match res {
                    Ok(streams) => {
                        state.apply_live_streams(streams, &all_logins);
                        state.emit_live(&app);
                    }
                    Err(err) => {
                        eprintln!("[live] refresh failed: {err}");
                    }
                }
                state.lock().busy_live = false;
            })
            .ok();
    }

    pub fn apply_live_streams(&self, streams: HashMap<String, StreamInfo>, queried: &[String]) {
        let mut g = self.lock();
        // Reset previously live status for queried logins so offline channels update.
        for login in queried {
            if let Some(info) = g.live.get_mut(login) {
                info.live = false;
                info.viewers = 0;
            }
        }
        for (login, s) in streams {
            let key = login.to_lowercase();
            if !s.user_id.is_empty() {
                g.channel_ids.insert(key.clone(), s.user_id.clone());
            }
            g.live.insert(
                key,
                LiveInfo {
                    live: true,
                    viewers: s.viewer_count,
                    game: s.game_name,
                    title: s.title,
                    thumbnail_url: s.thumbnail_url,
                    user_id: s.user_id,
                },
            );
        }
    }

    // -- Chat & Emotes ------------------------------------------------------

    pub fn ensure_chat_thread(&self) -> tokio::sync::mpsc::UnboundedSender<chat::Command> {
        let mut g = self.lock();
        if let Some(ref tx) = g.chat_tx {
            if g.chat_thread.is_some() {
                return tx.clone();
            }
        }
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel::<chat::Command>();
        let events = g.chat_events_tx.clone();
        let token = g.token.clone();
        let login = g.my_login.clone();
        let handle = chat::spawn(token, login, events, rx);
        g.chat_tx = Some(tx.clone());
        g.chat_thread = Some(handle);
        tx
    }

    pub fn stop_chat_thread(&self) {
        let (tx, handle) = {
            let mut g = self.lock();
            g.chat_connected = false;
            (g.chat_tx.take(), g.chat_thread.take())
        };
        if let Some(tx) = tx {
            let _ = tx.send(chat::Command::Shutdown);
        }
        if let Some(handle) = handle {
            let _ = handle.join();
        }
    }

    pub fn build_emotes_for_channel(&self, channel: &str) -> Vec<EmoteEntryDto> {
        let g = self.lock();
        let channel = channel.to_lowercase();
        let mut out: Vec<EmoteEntryDto> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();

        let push_seven =
            |emotes: &[seven_tv::SevenEmote],
             owner: &str,
             out: &mut Vec<EmoteEntryDto>,
             seen: &mut HashSet<String>| {
                for emote in emotes {
                    if seen.insert(emote.name.to_lowercase()) {
                        out.push(EmoteEntryDto {
                            name: emote.name.clone(),
                            url: emote.url.clone(),
                            origin: EmoteOrigin::SevenTv,
                            owner: owner.to_string(),
                        });
                    }
                }
            };

        // 1. 7TV: channel -> mine -> global
        if let Some(channel_emotes) = g.seven_channel.get(&channel) {
            push_seven(channel_emotes, &channel, &mut out, &mut seen);
        }
        let my_login = g.my_login.to_lowercase();
        let mine_owner = if my_login.is_empty() {
            channel.clone()
        } else {
            my_login
        };
        push_seven(&g.seven_mine, &mine_owner, &mut out, &mut seen);
        push_seven(&g.seven_global, "", &mut out, &mut seen);

        // 2. Twitch: current channel & global first, then user's other subscribed channels
        let twitch_url = |id: &str| {
            format!("https://static-cdn.jtvnw.net/emoticons/v2/{id}/default/dark/2.0")
        };
        for (id, name, owner) in &g.my_emotes {
            if (owner != &channel && !owner.is_empty()) || !seen.insert(name.to_lowercase()) {
                continue;
            }
            out.push(EmoteEntryDto {
                name: name.clone(),
                url: twitch_url(id),
                origin: EmoteOrigin::Twitch,
                owner: owner.clone(),
            });
        }
        let mut others: Vec<&(String, String, String)> = g
            .my_emotes
            .iter()
            .filter(|(_, _, owner)| !owner.is_empty() && owner != &channel)
            .collect();
        others.sort_by(|a, b| a.2.cmp(&b.2));
        for (id, name, owner) in others {
            if !seen.insert(name.to_lowercase()) {
                continue;
            }
            out.push(EmoteEntryDto {
                name: name.clone(),
                url: twitch_url(id),
                origin: EmoteOrigin::Twitch,
                owner: owner.clone(),
            });
        }

        // 3. BTTV & FFZ: channel -> global
        let origin_of = |url: &str| {
            if url.contains("betterttv.net") {
                EmoteOrigin::Bttv
            } else {
                EmoteOrigin::Ffz
            }
        };
        if let Some(list) = g.external_channel.get(&channel) {
            for (name, url) in list {
                if seen.insert(name.to_lowercase()) {
                    out.push(EmoteEntryDto {
                        name: name.clone(),
                        url: url.clone(),
                        origin: origin_of(url),
                        owner: channel.clone(),
                    });
                }
            }
        }
        for (name, url) in &g.external_global {
            if seen.insert(name.to_lowercase()) {
                out.push(EmoteEntryDto {
                    name: name.clone(),
                    url: url.clone(),
                    origin: origin_of(url),
                    owner: String::new(),
                });
            }
        }

        out
    }

    pub fn load_global_emotes(&self, app: AppHandle) {
        let (need_seven, need_external) = {
            let mut g = self.lock();
            let ns = !g.seven_global_loading && g.seven_global.is_empty();
            if ns {
                g.seven_global_loading = true;
            }
            let ne = g.external_global_sources.len() < 2;
            (ns, ne)
        };

        if need_seven {
            let state = self.clone();
            let app = app.clone();
            std::thread::Builder::new()
                .name("seven-global".into())
                .spawn(move || {
                    let cached = emote_cache::read_list::<seven_tv::SevenEmote>(
                        emote_cache::GLOBAL,
                        "7tv",
                    );
                    let mut stale = true;
                    if let Some((at, items)) = &cached {
                        stale = emote_cache::is_stale(*at);
                        let mut g = state.lock();
                        g.seven_global = items.clone();
                        g.emote_generation = g.emote_generation.wrapping_add(1);
                        drop(g);
                        AppState::emit_emotes_updated(&app, "*");
                    }
                    if stale {
                        if let Ok(emotes) = seven_tv::global_emotes() {
                            let changed = cached
                                .as_ref()
                                .map(|(_, old)| !seven_tv::same_emotes(old, &emotes))
                                .unwrap_or(true);
                            emote_cache::write_list(emote_cache::GLOBAL, "7tv", &emotes);
                            if changed {
                                let mut g = state.lock();
                                g.seven_global = emotes;
                                g.emote_generation = g.emote_generation.wrapping_add(1);
                                drop(g);
                                AppState::emit_emotes_updated(&app, "*");
                            }
                        }
                    }
                    state.lock().seven_global_loading = false;
                })
                .ok();
        }

        if need_external {
            for (source, fetcher) in [
                (
                    "bttv",
                    emotes::bttv_global as fn() -> Result<Vec<emotes::ExternalEmote>, String>,
                ),
                (
                    "ffz",
                    emotes::ffz_global as fn() -> Result<Vec<emotes::ExternalEmote>, String>,
                ),
            ] {
                {
                    let mut g = self.lock();
                    if !g.external_global_sources.insert(source.to_string()) {
                        continue;
                    }
                }
                let state = self.clone();
                let app = app.clone();
                std::thread::Builder::new()
                    .name(format!("ext-global-{source}"))
                    .spawn(move || {
                        let cached = emote_cache::read_list::<emotes::ExternalEmote>(
                            emote_cache::GLOBAL,
                            source,
                        );
                        let mut stale = true;
                        if let Some((at, items)) = &cached {
                            stale = emote_cache::is_stale(*at);
                            merge_external_global(&state, source, items);
                            AppState::emit_emotes_updated(&app, "*");
                        }
                        if stale {
                            if let Ok(list) = fetcher() {
                                let changed = cached
                                    .as_ref()
                                    .map(|(_, old)| !emotes::same_list(old, &list))
                                    .unwrap_or(true);
                                emote_cache::write_list(emote_cache::GLOBAL, source, &list);
                                if changed {
                                    merge_external_global(&state, source, &list);
                                    AppState::emit_emotes_updated(&app, "*");
                                }
                            }
                        }
                    })
                    .ok();
            }
        }
    }

    pub fn load_seven_mine(&self, app: AppHandle) {
        let my_id = {
            let mut g = self.lock();
            if g.my_id.is_empty() || g.seven_mine_loading || !g.seven_mine.is_empty() {
                return;
            }
            g.seven_mine_loading = true;
            g.my_id.clone()
        };
        let state = self.clone();
        std::thread::Builder::new()
            .name("seven-mine".into())
            .spawn(move || {
                let cached =
                    emote_cache::read_list::<seven_tv::SevenEmote>(emote_cache::MINE, "7tv");
                let mut stale = true;
                if let Some((at, items)) = &cached {
                    stale = emote_cache::is_stale(*at);
                    let mut g = state.lock();
                    g.seven_mine = items.clone();
                    g.emote_generation = g.emote_generation.wrapping_add(1);
                    drop(g);
                    AppState::emit_emotes_updated(&app, "*");
                }
                if stale {
                    if let Ok(emotes) = seven_tv::user_emotes(&my_id) {
                        let changed = cached
                            .as_ref()
                            .map(|(_, old)| !seven_tv::same_emotes(old, &emotes))
                            .unwrap_or(true);
                        emote_cache::write_list(emote_cache::MINE, "7tv", &emotes);
                        if changed {
                            let mut g = state.lock();
                            g.seven_mine = emotes;
                            g.emote_generation = g.emote_generation.wrapping_add(1);
                            drop(g);
                            AppState::emit_emotes_updated(&app, "*");
                        }
                    }
                }
                state.lock().seven_mine_loading = false;
            })
            .ok();
    }

    pub fn load_channel_emotes(&self, app: AppHandle, channel: &str) {
        let channel = channel.trim().trim_start_matches('#').to_lowercase();
        if channel.is_empty() {
            return;
        }
        self.load_global_emotes(app.clone());
        self.load_seven_mine(app.clone());

        let cached_id = {
            let g = self.lock();
            g.channel_ids
                .get(&channel)
                .cloned()
                .or_else(|| g.live.get(&channel).map(|l| l.user_id.clone()).filter(|s| !s.is_empty()))
        };

        let creds = self.credentials();
        let state = self.clone();
        std::thread::Builder::new()
            .name(format!("emotes-{channel}"))
            .spawn(move || {
                let id = match cached_id {
                    Some(id) if !id.is_empty() => id,
                    _ => {
                        let Some((client_id, token)) = creds else {
                            return;
                        };
                        let Ok(client) = TwitchClient::new(&client_id, &token) else {
                            return;
                        };
                        let Ok(users) = client.get_users(std::slice::from_ref(&channel)) else {
                            return;
                        };
                        let Some(user) = users.get(&channel) else {
                            return;
                        };
                        let id = user.id.clone();
                        let mut g = state.lock();
                        g.channel_ids.insert(channel.clone(), id.clone());
                        if !user.profile_image_url.is_empty() {
                            g.avatars
                                .insert(channel.clone(), user.profile_image_url.clone());
                        }
                        id
                    }
                };
                if id.is_empty() {
                    return;
                }

                // Start live 7TV EventAPI listener for this channel.
                {
                    let mut g = state.lock();
                    g.sevent_id_to_login.insert(id.clone(), channel.clone());
                    if !g.sevent_stops.contains_key(&channel) {
                        let stop = Arc::new(AtomicBool::new(false));
                        let events = g.sevent_events_tx.clone();
                        g.sevent_stops.insert(channel.clone(), Arc::clone(&stop));
                        let _ = sevent::spawn(id.clone(), events, stop);
                    }
                }

                // 7TV channel emotes (cache-first + stale recheck)
                {
                    let cached =
                        emote_cache::read_list::<seven_tv::SevenEmote>(&channel, "7tv");
                    let mut stale = true;
                    if let Some((at, items)) = &cached {
                        stale = emote_cache::is_stale(*at);
                        let mut g = state.lock();
                        g.seven_channel.insert(channel.clone(), items.clone());
                        g.emote_generation = g.emote_generation.wrapping_add(1);
                        drop(g);
                        AppState::emit_emotes_updated(&app, &channel);
                    }
                    if stale {
                        if let Ok(list) = seven_tv::user_emotes(&id) {
                            let changed = cached
                                .as_ref()
                                .map(|(_, old)| !seven_tv::same_emotes(old, &list))
                                .unwrap_or(true);
                            emote_cache::write_list(&channel, "7tv", &list);
                            if changed {
                                let mut g = state.lock();
                                g.seven_channel.insert(channel.clone(), list);
                                g.emote_generation = g.emote_generation.wrapping_add(1);
                                drop(g);
                                AppState::emit_emotes_updated(&app, &channel);
                            }
                        }
                    }
                }

                // BTTV & FFZ channel emotes (cache-first + stale recheck)
                for (source, fetcher) in [
                    (
                        "bttv",
                        emotes::bttv_channel
                            as fn(&str) -> Result<Vec<emotes::ExternalEmote>, String>,
                    ),
                    (
                        "ffz",
                        emotes::ffz_channel
                            as fn(&str) -> Result<Vec<emotes::ExternalEmote>, String>,
                    ),
                ] {
                    {
                        let mut g = state.lock();
                        if !g
                            .external_sources
                            .insert((channel.clone(), source.to_string()))
                        {
                            continue;
                        }
                    }
                    let cached =
                        emote_cache::read_list::<emotes::ExternalEmote>(&channel, source);
                    let mut stale = true;
                    if let Some((at, items)) = &cached {
                        stale = emote_cache::is_stale(*at);
                        merge_external_channel(&state, &channel, source, items);
                        AppState::emit_emotes_updated(&app, &channel);
                    }
                    if stale {
                        if let Ok(list) = fetcher(&id) {
                            let changed = cached
                                .as_ref()
                                .map(|(_, old)| !emotes::same_list(old, &list))
                                .unwrap_or(true);
                            emote_cache::write_list(&channel, source, &list);
                            if changed {
                                merge_external_channel(&state, &channel, source, &list);
                                AppState::emit_emotes_updated(&app, &channel);
                            }
                        }
                    }
                }
            })
            .ok();
    }

    pub fn fetch_my_emotes(&self, app: AppHandle, sets: Vec<String>) {
        if sets.is_empty() {
            return;
        }
        let (token, client_id) = {
            let g = self.lock();
            if g.token.is_empty() {
                return;
            }
            (g.token.clone(), g.cfg.client_id.clone())
        };
        let state = self.clone();
        std::thread::Builder::new()
            .name("my-emotes".into())
            .spawn(move || {
                let mut list: Vec<crate::gql::EmoteSet> = Vec::new();
                let mut helix_todo: Vec<String> = Vec::new();

                let numeric: Vec<String> = sets
                    .iter()
                    .filter(|id| !id.is_empty() && id.chars().all(|c| c.is_ascii_digit()))
                    .cloned()
                    .collect();
                if !numeric.is_empty() {
                    if let Ok(client) = GqlClient::new(&token) {
                        let (mut twitch_list, failed) = client.emote_sets(&numeric);
                        list.append(&mut twitch_list);
                        for set_id in failed {
                            if !helix_todo.contains(&set_id) {
                                helix_todo.push(set_id);
                            }
                        }
                    }
                }
                for set_id in &sets {
                    if !set_id.is_empty()
                        && !set_id.chars().all(|c| c.is_ascii_digit())
                        && !helix_todo.contains(set_id)
                    {
                        helix_todo.push(set_id.clone());
                    }
                }

                if !helix_todo.is_empty() && !client_id.trim().is_empty() {
                    if let Ok(helix) = TwitchClient::new(&client_id, &token) {
                        let mut rescued: Vec<(String, String, Vec<(String, String)>)> = Vec::new();
                        let mut owner_ids: Vec<String> = Vec::new();
                        for set_id in &helix_todo {
                            let Ok(ems) = helix.get_emote_set(set_id) else {
                                continue;
                            };
                            if ems.is_empty() {
                                continue;
                            }
                            let owner_id = ems[0].owner_id.clone();
                            for e in &ems {
                                if !e.owner_id.is_empty() && !owner_ids.contains(&e.owner_id) {
                                    owner_ids.push(e.owner_id.clone());
                                }
                            }
                            rescued.push((
                                set_id.clone(),
                                owner_id,
                                ems.into_iter().map(|e| (e.id, e.name)).collect(),
                            ));
                        }
                        let mut logins: HashMap<String, String> = HashMap::new();
                        if !owner_ids.is_empty() {
                            if let Ok(users) = helix.get_users_by_ids(&owner_ids) {
                                for (_, user) in users {
                                    logins.insert(user.id, user.login.to_lowercase());
                                }
                            }
                        }
                        for (set_id, owner_id, emotes) in rescued {
                            let owner = logins.get(&owner_id).cloned().unwrap_or_default();
                            list.push(crate::gql::EmoteSet {
                                id: set_id,
                                owner,
                                emotes,
                            });
                        }
                    }
                }

                let mut all: Vec<(String, String, String)> = Vec::new();
                let mut seen: HashSet<(String, String)> = HashSet::new();
                for set in list {
                    for (id, name) in set.emotes {
                        if seen.insert((id.clone(), set.owner.clone())) {
                            all.push((id, name, set.owner.clone()));
                        }
                    }
                }
                {
                    let mut g = state.lock();
                    g.my_emotes = all;
                    g.my_emotes_fetched = true;
                    g.emote_generation = g.emote_generation.wrapping_add(1);
                }
                AppState::emit_emotes_updated(&app, "*");
            })
            .ok();
    }

    // -- Mining -------------------------------------------------------------

    pub fn start_mining_internal(&self, app: &AppHandle) -> Result<(), String> {
        let (active_token, first_party, fallback_user_id, events_tx, watch_channels) = {
            let mut g = self.lock();
            if g.mining_running {
                return Ok(());
            }
            let (tok, fp) = if !g.mining_token.trim().is_empty() {
                (g.mining_token.trim().to_string(), true)
            } else if !g.token.trim().is_empty() {
                (g.token.trim().to_string(), false)
            } else {
                return Err("No hay token de Twitch configurado para minería".to_string());
            };
            g.mining_auth_error = None;
            g.mining_pubsub_unavailable = false;
            let mut watch = g.chat_channels.clone();
            if let Some(ref p) = g.embedded {
                let ch = p.channel();
                if !ch.is_empty() && !p.is_vod() && !watch.contains(&ch) {
                    watch.push(ch);
                }
            }
            (tok, fp, g.my_id.clone(), g.mining_events_tx.clone(), watch)
        };

        let stop = Arc::new(AtomicBool::new(false));
        let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<mining::Command>();

        // Resolve user_id via validate if needed (first-party TV token may differ).
        let user_id = crate::gql::validate_token_user_id(&active_token)
            .unwrap_or(fallback_user_id);
        if user_id.is_empty() {
            return Err("No se pudo validar el token para obtener user_id".to_string());
        }

        let _ = mining::spawn(
            active_token,
            user_id,
            first_party,
            events_tx,
            cmd_rx,
            Arc::clone(&stop),
        );

        for ch in watch_channels {
            let _ = cmd_tx.send(mining::Command::Watch(ch));
        }

        {
            let mut g = self.lock();
            g.mining_tx = Some(cmd_tx);
            g.mining_stop = Some(stop);
            g.mining_running = true;
            g.mining_log.push("Minería de puntos iniciada".to_string());
        }
        self.emit_mining(app);
        Ok(())
    }

    pub fn stop_mining_internal(&self, app: &AppHandle) {
        let (tx, stop) = {
            let mut g = self.lock();
            g.mining_running = false;
            g.mining_connected = false;
            (g.mining_tx.take(), g.mining_stop.take())
        };
        if let Some(s) = stop {
            s.store(true, Ordering::Relaxed);
        }
        if let Some(tx) = tx {
            let _ = tx.send(mining::Command::Stop);
        }
        self.emit_mining(app);
    }

    pub fn cancel_device_auth_internal(&self) {
        let stop = {
            let mut g = self.lock();
            g.device_auth = None;
            g.device_auth_stop.take()
        };
        if let Some(s) = stop {
            s.store(true, Ordering::Relaxed);
        }
    }

    pub fn spawn_device_auth_blocking(&self, app: AppHandle) -> Result<DeviceFlowPrompt, String> {
        self.cancel_device_auth_internal();
        let stop = Arc::new(AtomicBool::new(false));
        let (tx, rx) = std::sync::mpsc::channel::<DeviceAuthEvent>();
        {
            let mut g = self.lock();
            g.device_auth = Some(DeviceAuthState::default());
            g.device_auth_stop = Some(Arc::clone(&stop));
        }
        self.emit_mining(&app);

        crate::gql::spawn_device_auth(tx, Arc::clone(&stop));

        let (prompt_tx, prompt_rx) = std::sync::mpsc::channel::<Result<DeviceFlowPrompt, String>>();
        let state = self.clone();
        let app_bg = app.clone();
        std::thread::Builder::new()
            .name("device-auth-bridge".into())
            .spawn(move || {
                let mut sent_initial = false;
                while let Ok(ev) = rx.recv() {
                    match ev {
                        DeviceAuthEvent::Code(prompt) => {
                            {
                                let mut g = state.lock();
                                g.device_auth = Some(DeviceAuthState {
                                    prompt: Some(prompt.clone()),
                                    error: None,
                                });
                            }
                            state.emit_mining(&app_bg);
                            if !sent_initial {
                                sent_initial = true;
                                let _ = prompt_tx.send(Ok(prompt));
                            }
                        }
                        DeviceAuthEvent::Authorized(token) => {
                            let _ = config::save_mining_token(&token);
                            {
                                let mut g = state.lock();
                                g.mining_token = token;
                                g.device_auth = None;
                                g.device_auth_stop = None;
                                g.mining_auth_error = None;
                                g.mining_log
                                    .push("Cuenta vinculada para puntos de canal".to_string());
                            }
                            AppState::emit_toast(
                                &app_bg,
                                "Cuenta vinculada para puntos de canal",
                                "success",
                            );
                            state.emit_mining(&app_bg);
                            if !sent_initial {
                                sent_initial = true;
                                let _ = prompt_tx.send(Err("Autorizado sin código".to_string()));
                            }
                            break;
                        }
                        DeviceAuthEvent::Failed(err) => {
                            {
                                let mut g = state.lock();
                                g.device_auth = Some(DeviceAuthState {
                                    prompt: None,
                                    error: Some(err.clone()),
                                });
                                g.device_auth_stop = None;
                            }
                            state.emit_mining(&app_bg);
                            if !sent_initial {
                                sent_initial = true;
                                let _ = prompt_tx.send(Err(err));
                            }
                            break;
                        }
                    }
                }
                if !sent_initial {
                    let _ = prompt_tx
                        .send(Err("El flujo de autorización terminó inesperadamente".to_string()));
                }
            })
            .ok();

        prompt_rx
            .recv_timeout(std::time::Duration::from_secs(15))
            .map_err(|_| "Tiempo de espera agotado al solicitar código de Twitch".to_string())?
    }

    // -- Graceful Shutdown --------------------------------------------------

    pub fn shutdown(&self, app: &AppHandle) {
        let embedded = self.lock().embedded.take();
        if let Some(p) = embedded {
            p.shutdown(app);
        }
        self.stop_chat_thread();
        self.cancel_device_auth_internal();
        let (mining_tx, mining_stop, sevent_stops, mut running, mut media_running, dl_cancels) = {
            let mut g = self.lock();
            g.mining_running = false;
            g.mining_connected = false;
            (
                g.mining_tx.take(),
                g.mining_stop.take(),
                std::mem::take(&mut g.sevent_stops),
                std::mem::take(&mut g.running),
                std::mem::take(&mut g.media_running),
                std::mem::take(&mut g.download_cancels),
            )
        };
        if let Some(s) = mining_stop {
            s.store(true, Ordering::Relaxed);
        }
        if let Some(tx) = mining_tx {
            let _ = tx.send(mining::Command::Stop);
        }
        for (_, stop) in sevent_stops {
            stop.store(true, Ordering::Relaxed);
        }
        for (_, cancel) in dl_cancels {
            cancel.store(true, Ordering::Relaxed);
        }
        for (_, mut stream) in running.drain() {
            player::stop(&mut stream);
        }
        for (_, mut stream) in media_running.drain(..) {
            player::stop(&mut stream);
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

fn push_unique_login(list: &mut Vec<String>, raw: &str) {
    let login = raw.trim().trim_start_matches('#').to_lowercase();
    if !login.is_empty() && !list.contains(&login) {
        list.push(login);
    }
}

pub fn fetch_live_map(
    client_id: &str,
    token: &str,
    followed_user_id: &str,
    other_logins: &[String],
    all_logins: &[String],
) -> Result<HashMap<String, StreamInfo>, String> {
    let client = TwitchClient::new(client_id, token).map_err(|e| e.to_string())?;
    let map = if !followed_user_id.is_empty() {
        match client.get_followed_streams(followed_user_id) {
            Ok(mut followed_live) => {
                let extra: Vec<String> = other_logins
                    .iter()
                    .filter(|l| !followed_live.contains_key(l.as_str()))
                    .cloned()
                    .collect();
                if !extra.is_empty() {
                    if let Ok(extra_live) = client.get_streams(&extra) {
                        followed_live.extend(extra_live);
                    }
                }
                followed_live
            }
            Err(_) => client.get_streams(all_logins).map_err(|e| e.to_string())?,
        }
    } else {
        client.get_streams(all_logins).map_err(|e| e.to_string())?
    };
    Ok(map)
}

fn merge_external_global(state: &AppState, source: &str, items: &[emotes::ExternalEmote]) {
    let marker = if source == "bttv" {
        "betterttv.net"
    } else {
        "frankerfacez.com"
    };
    let mut g = state.lock();
    g.external_global.retain(|(_, url)| !url.contains(marker));
    g.external_global
        .extend(items.iter().map(|e| (e.name.clone(), e.url.clone())));
    g.emote_generation = g.emote_generation.wrapping_add(1);
}

fn merge_external_channel(
    state: &AppState,
    channel: &str,
    source: &str,
    items: &[emotes::ExternalEmote],
) {
    let marker = if source == "bttv" {
        "betterttv.net"
    } else {
        "frankerfacez.com"
    };
    let mut g = state.lock();
    let entry = g.external_channel.entry(channel.to_string()).or_default();
    entry.retain(|(_, url)| !url.contains(marker));
    entry.extend(items.iter().map(|e| (e.name.clone(), e.url.clone())));
    g.emote_generation = g.emote_generation.wrapping_add(1);
}
