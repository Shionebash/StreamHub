use tauri::{AppHandle, State};

use crate::state::{AppState, ChatEventDto, EmoteEntryDto};
use crate::{chat, emote_cache};

fn normalize_channel(raw: &str) -> String {
    raw.trim().trim_start_matches('#').to_lowercase()
}

#[tauri::command]
pub fn chat_join(
    app: AppHandle,
    state: State<'_, AppState>,
    channel: String,
) -> Result<(), String> {
    let ch = normalize_channel(&channel);
    if ch.is_empty() {
        return Err("Canal vacío".to_string());
    }
    let tx = state.ensure_chat_thread();
    {
        let mut g = state.lock();
        if !g.chat_channels.contains(&ch) {
            g.chat_channels.push(ch.clone());
        }
    }
    tx.send(chat::Command::Join(ch.clone()))
        .map_err(|e| format!("no se pudo unir al chat: {e}"))?;
    state.load_channel_emotes(app, &ch);
    Ok(())
}

#[tauri::command]
pub fn chat_part(state: State<'_, AppState>, channel: String) -> Result<(), String> {
    let ch = normalize_channel(&channel);
    let tx = {
        let mut g = state.lock();
        g.chat_channels.retain(|c| c != &ch);
        g.chat_tx.clone()
    };
    if let Some(tx) = tx {
        let _ = tx.send(chat::Command::Part(ch));
    }
    Ok(())
}

#[tauri::command]
pub fn chat_send(
    state: State<'_, AppState>,
    channel: String,
    message: String,
    reply_parent_id: Option<String>,
) -> Result<(), String> {
    let ch = normalize_channel(&channel);
    let text = message.trim().to_string();
    if ch.is_empty() || text.is_empty() {
        return Err("Canal o mensaje vacío".to_string());
    }
    let tx = state.ensure_chat_thread();
    tx.send(chat::Command::Send {
        channel: ch,
        text,
        reply_to: reply_parent_id.filter(|s| !s.trim().is_empty()),
    })
    .map_err(|e| format!("no se pudo enviar el mensaje: {e}"))
}

#[tauri::command]
pub fn chat_whisper(
    state: State<'_, AppState>,
    target: String,
    message: String,
) -> Result<(), String> {
    let user = normalize_channel(&target);
    let text = message.trim().to_string();
    if user.is_empty() || text.is_empty() {
        return Err("Usuario o mensaje vacío".to_string());
    }
    let tx = state.ensure_chat_thread();
    tx.send(chat::Command::Whisper { user, text })
        .map_err(|e| format!("no se pudo enviar whisper: {e}"))
}

#[tauri::command]
pub async fn chat_load_history(channel: String) -> Result<Vec<ChatEventDto>, String> {
    let ch = normalize_channel(&channel);
    if ch.is_empty() {
        return Ok(Vec::new());
    }
    tokio::task::spawn_blocking(move || {
        let events = chat::recent_messages(&ch)?;
        Ok(events.iter().map(ChatEventDto::from).collect())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn chat_get_emotes(
    state: State<'_, AppState>,
    channel: String,
) -> Result<Vec<EmoteEntryDto>, String> {
    let ch = normalize_channel(&channel);
    Ok(state.build_emotes_for_channel(&ch))
}

#[tauri::command]
pub fn emote_cache_scan() -> Result<Vec<emote_cache::Entry>, String> {
    Ok(emote_cache::scan())
}

#[tauri::command]
pub fn emote_cache_clear(
    app: AppHandle,
    state: State<'_, AppState>,
    channel: Option<String>,
) -> Result<(), String> {
    if let Some(ch) = channel.filter(|s| !s.trim().is_empty()) {
        let clean = normalize_channel(&ch);
        let freed = emote_cache::clear_channel(&clean);
        {
            let mut g = state.lock();
            g.seven_channel.remove(&clean);
            g.external_channel.remove(&clean);
            g.external_sources.retain(|(c, _)| c != &clean);
            g.emote_generation = g.emote_generation.wrapping_add(1);
        }
        AppState::emit_emotes_updated(&app, &clean);
        AppState::emit_toast(
            &app,
            format!("Caché de #{clean} vaciada ({})", emote_cache::human_bytes(freed)),
            "success",
        );
    } else {
        let freed = emote_cache::clear_all();
        {
            let mut g = state.lock();
            g.seven_global.clear();
            g.seven_mine.clear();
            g.seven_channel.clear();
            g.external_global.clear();
            g.external_global_sources.clear();
            g.external_channel.clear();
            g.external_sources.clear();
            g.emote_generation = g.emote_generation.wrapping_add(1);
        }
        AppState::emit_emotes_updated(&app, "*");
        AppState::emit_toast(
            &app,
            format!("Caché de emotes vaciada ({})", emote_cache::human_bytes(freed)),
            "success",
        );
    }
    Ok(())
}
