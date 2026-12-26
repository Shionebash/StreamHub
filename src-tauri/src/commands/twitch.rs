use std::collections::HashMap;

use serde::Serialize;
use tauri::{AppHandle, State};

use crate::state::{AppState, LiveInfo};
use crate::twitch::{
    ClipInfo, FollowedChannel, Game, Page, SearchResult, StreamInfo, TwitchClient, UserInfo,
    VideoInfo,
};

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchData {
    pub query: String,
    pub channels: Vec<SearchResult>,
    pub categories: Vec<Game>,
    pub categories_cursor: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ChannelProfileData {
    pub user: UserInfo,
    pub stream: Option<StreamInfo>,
}

fn require_creds(state: &AppState) -> Result<(String, String), String> {
    state
        .credentials()
        .ok_or_else(|| "Configura Client ID y token de Twitch en Ajustes".to_string())
}

#[tauri::command]
pub async fn refresh_live(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<HashMap<String, LiveInfo>, String> {
    let (client_id, token) = require_creds(&state)?;
    let (my_id, other_logins, all_logins) = {
        let g = state.lock();
        let mut other = Vec::new();
        for ch in &g.queue {
            let l = ch.name.trim().to_lowercase();
            if !l.is_empty() && !other.contains(&l) {
                other.push(l);
            }
        }
        for fav in &g.cfg.favorites {
            let l = fav.trim().to_lowercase();
            if !l.is_empty() && !other.contains(&l) {
                other.push(l);
            }
        }
        let mut all = other.clone();
        for f in &g.followed {
            let l = f.broadcaster_login.trim().to_lowercase();
            if !l.is_empty() && !all.contains(&l) {
                all.push(l);
            }
        }
        (g.my_id.clone(), other, all)
    };

    if all_logins.is_empty() && my_id.is_empty() {
        return Ok(state.lock().live.clone());
    }

    let state_clone = state.inner().clone();
    tokio::task::spawn_blocking(move || {
        let streams =
            crate::state::fetch_live_map(&client_id, &token, &my_id, &other_logins, &all_logins)?;
        state_clone.apply_live_streams(streams, &all_logins);
        state_clone.emit_live(&app);
        Ok(state_clone.lock().live.clone())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn fetch_followed(
    state: State<'_, AppState>,
    cursor: Option<String>,
) -> Result<Page<FollowedChannel>, String> {
    let _ = cursor;
    let (client_id, token) = require_creds(&state)?;
    let state_clone = state.inner().clone();
    tokio::task::spawn_blocking(move || {
        let client = TwitchClient::new(&client_id, &token).map_err(|e| e.to_string())?;
        let my_id = {
            let existing = state_clone.lock().my_id.clone();
            if !existing.is_empty() {
                existing
            } else {
                let me = client
                    .get_me()
                    .map_err(|e| e.to_string())?
                    .ok_or_else(|| "No se pudo obtener el usuario autenticado".to_string())?;
                let mut g = state_clone.lock();
                g.my_id = me.id.clone();
                g.my_login = me.login.to_lowercase();
                if !me.profile_image_url.is_empty() {
                    g.avatars
                        .insert(me.login.to_lowercase(), me.profile_image_url.clone());
                }
                me.id
            }
        };
        let channels = client.get_followed(&my_id).map_err(|e| e.to_string())?;
        {
            let mut g = state_clone.lock();
            for ch in &channels {
                if !ch.broadcaster_id.is_empty() {
                    g.channel_ids
                        .insert(ch.broadcaster_login.to_lowercase(), ch.broadcaster_id.clone());
                }
            }
            g.followed = channels.clone();
        }
        Ok(Page {
            items: channels,
            cursor: None,
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn fetch_games(
    state: State<'_, AppState>,
    cursor: Option<String>,
) -> Result<Page<Game>, String> {
    let (client_id, token) = require_creds(&state)?;
    tokio::task::spawn_blocking(move || {
        let client = TwitchClient::new(&client_id, &token).map_err(|e| e.to_string())?;
        client
            .get_top_games(cursor.as_deref())
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn fetch_explore_streams(
    state: State<'_, AppState>,
    game_id: Option<String>,
    cursor: Option<String>,
) -> Result<Page<StreamInfo>, String> {
    let (client_id, token) = require_creds(&state)?;
    tokio::task::spawn_blocking(move || {
        let client = TwitchClient::new(&client_id, &token).map_err(|e| e.to_string())?;
        let target_game = match game_id.filter(|s| !s.trim().is_empty()) {
            Some(id) => id,
            None => {
                let top = client.get_top_games(None).map_err(|e| e.to_string())?;
                top.items
                    .into_iter()
                    .next()
                    .map(|g| g.id)
                    .unwrap_or_else(|| "509658".to_string())
            }
        };
        client
            .get_streams_by_game(&target_game, cursor.as_deref())
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn search_twitch(
    state: State<'_, AppState>,
    query: String,
) -> Result<SearchData, String> {
    let (client_id, token) = require_creds(&state)?;
    let q = query.trim().to_string();
    if q.is_empty() {
        return Ok(SearchData {
            query: q,
            channels: Vec::new(),
            categories: Vec::new(),
            categories_cursor: None,
        });
    }
    tokio::task::spawn_blocking(move || {
        let client = TwitchClient::new(&client_id, &token).map_err(|e| e.to_string())?;
        let channels = client.search_channels(&q).map_err(|e| e.to_string())?;
        let cat_page = client
            .search_categories(&q, None)
            .unwrap_or_default();
        Ok(SearchData {
            query: q,
            channels,
            categories: cat_page.items,
            categories_cursor: cat_page.cursor,
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn search_more_categories(
    state: State<'_, AppState>,
    query: String,
    cursor: String,
) -> Result<Page<Game>, String> {
    let (client_id, token) = require_creds(&state)?;
    tokio::task::spawn_blocking(move || {
        let client = TwitchClient::new(&client_id, &token).map_err(|e| e.to_string())?;
        client
            .search_categories(&query, Some(&cursor))
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn fetch_channel_profile(
    state: State<'_, AppState>,
    login: String,
) -> Result<ChannelProfileData, String> {
    let (client_id, token) = require_creds(&state)?;
    let clean = login.trim().trim_start_matches('#').to_lowercase();
    if clean.is_empty() {
        return Err("Login vacío".to_string());
    }
    let state_clone = state.inner().clone();
    tokio::task::spawn_blocking(move || {
        let client = TwitchClient::new(&client_id, &token).map_err(|e| e.to_string())?;
        let users = client
            .get_users(std::slice::from_ref(&clean))
            .map_err(|e| e.to_string())?;
        let user = users
            .get(&clean)
            .cloned()
            .ok_or_else(|| format!("Canal no encontrado: {clean}"))?;
        let streams = client
            .get_streams(std::slice::from_ref(&clean))
            .unwrap_or_default();
        let stream = streams.get(&clean).cloned();
        {
            let mut g = state_clone.lock();
            g.channel_ids.insert(clean.clone(), user.id.clone());
            if !user.profile_image_url.is_empty() {
                g.avatars
                    .insert(clean.clone(), user.profile_image_url.clone());
            }
            if let Some(ref s) = stream {
                g.live.insert(
                    clean,
                    LiveInfo {
                        live: true,
                        viewers: s.viewer_count,
                        game: s.game_name.clone(),
                        title: s.title.clone(),
                        thumbnail_url: s.thumbnail_url.clone(),
                        user_id: s.user_id.clone(),
                    },
                );
            }
        }
        Ok(ChannelProfileData { user, stream })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn fetch_channel_videos(
    state: State<'_, AppState>,
    user_id: String,
    sort: Option<String>,
    cursor: Option<String>,
) -> Result<Page<VideoInfo>, String> {
    let (client_id, token) = require_creds(&state)?;
    let video_type = match sort.as_deref().unwrap_or("all") {
        "archive" | "highlight" | "upload" | "all" => sort.unwrap_or_else(|| "all".to_string()),
        _ => "all".to_string(),
    };
    tokio::task::spawn_blocking(move || {
        let client = TwitchClient::new(&client_id, &token).map_err(|e| e.to_string())?;
        client
            .get_videos(&user_id, &video_type, cursor.as_deref())
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn fetch_channel_clips(
    state: State<'_, AppState>,
    user_id: String,
    period: Option<String>,
    cursor: Option<String>,
) -> Result<Page<ClipInfo>, String> {
    let _ = period;
    let (client_id, token) = require_creds(&state)?;
    tokio::task::spawn_blocking(move || {
        let client = TwitchClient::new(&client_id, &token).map_err(|e| e.to_string())?;
        client
            .get_clips(&user_id, cursor.as_deref())
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn fetch_avatars(
    state: State<'_, AppState>,
    logins: Vec<String>,
) -> Result<HashMap<String, String>, String> {
    let (client_id, token) = require_creds(&state)?;
    let missing: Vec<String> = {
        let g = state.lock();
        let mut out = Vec::new();
        for raw in &logins {
            let l = raw.trim().trim_start_matches('#').to_lowercase();
            if !l.is_empty() && !g.avatars.contains_key(&l) && !out.contains(&l) {
                out.push(l);
            }
        }
        out
    };
    if missing.is_empty() {
        let g = state.lock();
        return Ok(logins
            .into_iter()
            .filter_map(|raw| {
                let l = raw.trim().trim_start_matches('#').to_lowercase();
                g.avatars.get(&l).map(|url| (l, url.clone()))
            })
            .collect());
    }

    let state_clone = state.inner().clone();
    tokio::task::spawn_blocking(move || {
        let client = TwitchClient::new(&client_id, &token).map_err(|e| e.to_string())?;
        let users = client.get_users(&missing).map_err(|e| e.to_string())?;
        let mut fetched = HashMap::new();
        {
            let mut g = state_clone.lock();
            for (login, user) in users {
                if !user.id.is_empty() {
                    g.channel_ids.insert(login.clone(), user.id);
                }
                if !user.profile_image_url.is_empty() {
                    g.avatars
                        .insert(login.clone(), user.profile_image_url.clone());
                    fetched.insert(login, user.profile_image_url);
                }
            }
        }
        Ok(fetched)
    })
    .await
    .map_err(|e| e.to_string())?
}
