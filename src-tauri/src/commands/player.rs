use tauri::{AppHandle, State};

use crate::embedded_win::{EmbeddedWinPlayer, PlayerSnapshot};
use crate::state::AppState;
use crate::{mining, player};

fn replace_embedded(
    app: &AppHandle,
    state: &AppState,
    channel: String,
    source: String,
    title: Option<String>,
    is_vod: bool,
    audio_only: bool,
    quality_override: Option<String>,
) -> Result<PlayerSnapshot, String> {
    let (mut cfg, token, old_player, mining_tx, last_bounds) = {
        let mut g = state.lock();
        let mut cfg = g.cfg.clone();
        if let Some(q) = quality_override.filter(|s| !s.trim().is_empty()) {
            cfg.quality = q;
        }
        (
            cfg,
            g.token.clone(),
            g.embedded.take(),
            g.mining_tx.clone(),
            g.last_embedded_bounds,
        )
    };

    if let Some(old) = old_player {
        let old_ch = old.channel();
        if let Some(ref mtx) = mining_tx {
            if !old_ch.is_empty() {
                let _ = mtx.send(mining::Command::Unwatch(old_ch));
            }
        }
        old.shutdown(app);
    }

    // Clamp volume cleanly before spawning.
    cfg.embedded_volume = cfg.embedded_volume.clamp(0, 100);

    let player = EmbeddedWinPlayer::new(
        app,
        &cfg,
        &token,
        &channel,
        &source,
        title,
        is_vod,
        audio_only,
    )?;
    if !audio_only {
        if let Some((x, y, w, h, true)) = last_bounds {
            player.set_bounds(app, x, y, w, h, true);
        }
    }
    let snap = player.snapshot();

    if !is_vod && !channel.is_empty() {
        if let Some(ref mtx) = mining_tx {
            let _ = mtx.send(mining::Command::Watch(channel.clone()));
            let _ = mtx.send(mining::Command::RefreshChannel(channel));
        }
    }

    state.lock().embedded = Some(player);
    state.emit_player(app);
    Ok(snap)
}

#[tauri::command]
pub async fn embedded_play(
    app: AppHandle,
    channel: String,
    audio_only: Option<bool>,
    quality: Option<String>,
) -> Result<PlayerSnapshot, String> {
    let clean = channel.trim().trim_start_matches('#').to_lowercase();
    if clean.is_empty() {
        return Err("Canal vacío".to_string());
    }
    let source = format!("twitch.tv/{clean}");
    let app_clone = app.clone();
    let clean_clone = clean.clone();
    let snap = tauri::async_runtime::spawn_blocking(move || {
        use tauri::Manager as _;
        let state = app_clone.state::<AppState>();
        replace_embedded(
            &app_clone,
            state.inner(),
            clean_clone,
            source,
            None,
            false,
            audio_only.unwrap_or(false),
            quality,
        )
    })
    .await
    .map_err(|e| format!("Error interno al abrir reproductor: {e}"))??;
    use tauri::Manager as _;
    app.state::<AppState>().load_channel_emotes(app.clone(), &clean);
    Ok(snap)
}

#[tauri::command]
pub async fn embedded_play_media(
    app: AppHandle,
    url: String,
    title: Option<String>,
    is_vod: Option<bool>,
) -> Result<PlayerSnapshot, String> {
    let source = url.trim().to_string();
    if source.is_empty() {
        return Err("URL vacía".to_string());
    }
    let app_clone = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        use tauri::Manager as _;
        let state = app_clone.state::<AppState>();
        replace_embedded(
            &app_clone,
            state.inner(),
            "media".to_string(),
            source,
            title,
            is_vod.unwrap_or(true),
            false,
            None,
        )
    })
    .await
    .map_err(|e| format!("Error interno al abrir medio: {e}"))?
}

#[tauri::command]
pub fn embedded_stop(app: AppHandle, state: State<'_, AppState>) -> Result<PlayerSnapshot, String> {
    let (old_player, mining_tx) = {
        let mut g = state.lock();
        (g.embedded.take(), g.mining_tx.clone())
    };
    if let Some(old) = old_player {
        let old_ch = old.channel();
        if let Some(ref mtx) = mining_tx {
            if !old_ch.is_empty() {
                let _ = mtx.send(mining::Command::Unwatch(old_ch));
            }
        }
        old.shutdown(&app);
    }
    let snap = state.player_snapshot();
    state.emit_player(&app);
    Ok(snap)
}

#[tauri::command]
pub fn embedded_set_bounds(
    app: AppHandle,
    state: State<'_, AppState>,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    visible: bool,
) -> Result<(), String> {
    let mut g = state.lock();
    g.last_embedded_bounds = Some((x, y, w, h, visible));
    if let Some(ref p) = g.embedded {
        p.set_bounds(&app, x, y, w, h, visible);
    }
    Ok(())
}

#[tauri::command]
pub fn embedded_toggle_pause(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    if let Some(ref p) = state.lock().embedded {
        p.toggle_pause();
    }
    state.emit_player(&app);
    Ok(())
}

#[tauri::command]
pub fn embedded_toggle_mute(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let cfg = {
        let mut g = state.lock();
        if let Some(ref p) = g.embedded {
            p.toggle_mute();
        }
        g.cfg.embedded_muted = !g.cfg.embedded_muted;
        g.cfg.clone()
    };
    let _ = cfg.save();
    state.emit_player(&app);
    Ok(())
}

#[tauri::command]
pub fn embedded_set_volume(
    app: AppHandle,
    state: State<'_, AppState>,
    volume: i64,
) -> Result<(), String> {
    let vol = volume.clamp(0, 100);
    let cfg = {
        let mut g = state.lock();
        if let Some(ref p) = g.embedded {
            p.set_volume(vol);
        }
        g.cfg.embedded_volume = vol;
        g.cfg.clone()
    };
    let _ = cfg.save();
    state.emit_player(&app);
    Ok(())
}

#[tauri::command]
pub fn embedded_set_quality(
    app: AppHandle,
    state: State<'_, AppState>,
    quality: String,
) -> Result<(), String> {
    let q = quality.trim().to_string();
    if q.is_empty() {
        return Err("Calidad inválida".to_string());
    }
    let cfg = {
        let mut g = state.lock();
        if let Some(ref p) = g.embedded {
            p.set_quality(&q);
        }
        g.cfg.quality = q;
        g.cfg.clone()
    };
    let _ = cfg.save();
    state.emit_player(&app);
    Ok(())
}

#[tauri::command]
pub fn embedded_set_audio_only(
    app: AppHandle,
    state: State<'_, AppState>,
    audio_only: bool,
) -> Result<(), String> {
    if let Some(ref p) = state.lock().embedded {
        p.set_audio_only(audio_only);
    }
    state.emit_player(&app);
    Ok(())
}

#[tauri::command]
pub fn embedded_seek(
    app: AppHandle,
    state: State<'_, AppState>,
    seconds: f64,
    relative: Option<bool>,
) -> Result<(), String> {
    let _ = relative;
    if let Some(ref p) = state.lock().embedded {
        p.seek(seconds);
    }
    state.emit_player(&app);
    Ok(())
}

#[tauri::command]
pub fn embedded_open_external(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let (info, cfg, token) = {
        let g = state.lock();
        let Some(ref p) = g.embedded else {
            return Err("No hay reproducción activa".to_string());
        };
        (
            (
                p.channel(),
                p.source(),
                p.quality(),
                p.audio_only(),
                p.is_vod(),
            ),
            g.cfg.clone(),
            g.token.clone(),
        )
    };
    let (channel, source, quality, audio_only, is_vod) = info;
    let state_clone = state.inner().clone();
    std::thread::Builder::new()
        .name("handoff-external".into())
        .spawn(move || {
            let res = player::launch_media(
                &cfg,
                &channel,
                &source,
                &channel,
                &quality,
                audio_only,
                !is_vod,
                &token,
                None,
            );
            match res {
                Ok(stream) => {
                    if is_vod {
                        state_clone.lock().media_running.push((channel, stream));
                    } else {
                        state_clone.lock().running.insert(channel, stream);
                    }
                    state_clone.emit_running(&app);
                }
                Err(err) => {
                    AppState::emit_toast(
                        &app,
                        format!("Error al abrir reproductor externo: {err}"),
                        "error",
                    );
                }
            }
        })
        .ok();
    Ok(())
}
