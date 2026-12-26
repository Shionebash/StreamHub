use tauri::{AppHandle, State};

use crate::player::{self, Geometry};
use crate::state::{save_queue_atomic, AppState, Channel};

fn normalize_login(raw: &str) -> String {
    raw.trim().trim_start_matches('#').to_lowercase()
}

fn grid_geometry(app: &AppHandle, index: usize, total: usize) -> Geometry {
    let (screen_width, screen_height) = app
        .primary_monitor()
        .ok()
        .flatten()
        .map(|m| {
            let s = m.size();
            (s.width.max(640), s.height.max(480))
        })
        .unwrap_or((1920, 1080));

    let columns = (total as f64).sqrt().ceil().max(1.0) as u32;
    let rows = (total as u32).div_ceil(columns).max(1);
    let width = (screen_width / columns).max(320);
    let height = (screen_height / rows).max(240);
    let column = (index as u32) % columns;
    let row = (index as u32) / columns;

    Geometry {
        x: (column * width) as i32,
        y: (row * height) as i32,
        width,
        height,
    }
}

fn spawn_external_launch(
    app: AppHandle,
    state: AppState,
    name: String,
    audio_only: bool,
    geometry: Option<Geometry>,
) {
    let (cfg, token) = {
        let mut g = state.lock();
        if g.running.contains_key(&name) || g.launching.contains(&name) {
            return;
        }
        g.launching.insert(name.clone());
        (g.cfg.clone(), g.token.clone())
    };
    state.emit_running(&app);

    let quality = cfg.quality.clone();
    std::thread::Builder::new()
        .name(format!("launch-{name}"))
        .spawn(move || {
            let res = player::launch_at(&cfg, &name, &quality, audio_only, &token, geometry);
            match res {
                Ok(stream) => {
                    let mut g = state.lock();
                    g.launching.remove(&name);
                    g.running.insert(name.clone(), stream);
                }
                Err(err) => {
                    state.lock().launching.remove(&name);
                    AppState::emit_toast(
                        &app,
                        format!("Error al abrir {name}: {err}"),
                        "error",
                    );
                }
            }
            state.emit_running(&app);
        })
        .ok();
}

#[tauri::command]
pub fn add_channel(
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
    display: Option<String>,
    audio_only: Option<bool>,
) -> Result<Vec<Channel>, String> {
    let login = normalize_login(&name);
    if login.is_empty() {
        return Err("Nombre de canal vacío".to_string());
    }
    let queue = {
        let mut g = state.lock();
        if !g.queue.iter().any(|c| c.name.eq_ignore_ascii_case(&login)) {
            g.queue.push(Channel {
                name: login.clone(),
                display: display
                    .map(|d| d.trim().to_string())
                    .filter(|d| !d.is_empty())
                    .unwrap_or_else(|| name.trim().to_string()),
                audio_only: audio_only.unwrap_or(false),
            });
            save_queue_atomic(&g.queue)?;
        }
        g.queue.clone()
    };
    state.spawn_live_refresh(app);
    Ok(queue)
}

#[tauri::command]
pub fn remove_channel(state: State<'_, AppState>, name: String) -> Result<Vec<Channel>, String> {
    let login = normalize_login(&name);
    let queue = {
        let mut g = state.lock();
        g.queue.retain(|c| !c.name.eq_ignore_ascii_case(&login));
        save_queue_atomic(&g.queue)?;
        g.queue.clone()
    };
    Ok(queue)
}

#[tauri::command]
pub fn toggle_favorite(state: State<'_, AppState>, name: String) -> Result<Vec<String>, String> {
    let login = normalize_login(&name);
    if login.is_empty() {
        return Err("Nombre de canal vacío".to_string());
    }
    let (favorites, cfg) = {
        let mut g = state.lock();
        if let Some(pos) = g
            .cfg
            .favorites
            .iter()
            .position(|f| f.eq_ignore_ascii_case(&login))
        {
            g.cfg.favorites.remove(pos);
        } else {
            g.cfg.favorites.push(login);
        }
        (g.cfg.favorites.clone(), g.cfg.clone())
    };
    cfg.save().map_err(|e| e.to_string())?;
    Ok(favorites)
}

#[tauri::command]
pub fn toggle_audio(state: State<'_, AppState>, name: String) -> Result<Vec<Channel>, String> {
    let login = normalize_login(&name);
    let queue = {
        let mut g = state.lock();
        if let Some(ch) = g.queue.iter_mut().find(|c| c.name.eq_ignore_ascii_case(&login)) {
            ch.audio_only = !ch.audio_only;
            save_queue_atomic(&g.queue)?;
        }
        g.queue.clone()
    };
    Ok(queue)
}

#[tauri::command]
pub fn play_channel(
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
    audio_only: Option<bool>,
) -> Result<(), String> {
    let login = normalize_login(&name);
    if login.is_empty() {
        return Err("Canal inválido".to_string());
    }
    let default_audio = state
        .lock()
        .queue
        .iter()
        .find(|c| c.name.eq_ignore_ascii_case(&login))
        .map(|c| c.audio_only)
        .unwrap_or(false);
    spawn_external_launch(
        app,
        state.inner().clone(),
        login,
        audio_only.unwrap_or(default_audio),
        None,
    );
    Ok(())
}

#[tauri::command]
pub fn play_queue_all(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let channels: Vec<(String, bool)> = state
        .lock()
        .queue
        .iter()
        .map(|c| (c.name.to_lowercase(), c.audio_only))
        .collect();
    if channels.is_empty() {
        return Err("La cola está vacía".to_string());
    }
    for (name, audio_only) in channels {
        spawn_external_launch(app.clone(), state.inner().clone(), name, audio_only, None);
    }
    Ok(())
}

#[tauri::command]
pub fn play_queue_grid(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let channels: Vec<(String, bool)> = state
        .lock()
        .queue
        .iter()
        .map(|c| (c.name.to_lowercase(), c.audio_only))
        .collect();
    if channels.is_empty() {
        return Err("La cola está vacía".to_string());
    }
    let total = channels.len();
    for (index, (name, audio_only)) in channels.into_iter().enumerate() {
        let geometry = grid_geometry(&app, index, total);
        spawn_external_launch(
            app.clone(),
            state.inner().clone(),
            name,
            audio_only,
            Some(geometry),
        );
    }
    AppState::emit_toast(
        &app,
        format!("Abriendo {total} ventana(s) en cuadrícula"),
        "info",
    );
    Ok(())
}

#[tauri::command]
pub fn stop_channel(
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
) -> Result<(), String> {
    let login = normalize_login(&name);
    let stream = state.lock().running.remove(&login);
    if let Some(mut s) = stream {
        player::stop(&mut s);
    }
    state.emit_running(&app);
    Ok(())
}

#[tauri::command]
pub fn stop_all(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let (mut running, mut media) = {
        let mut g = state.lock();
        g.launching.clear();
        (
            std::mem::take(&mut g.running),
            std::mem::take(&mut g.media_running),
        )
    };
    for (_, mut s) in running.drain() {
        player::stop(&mut s);
    }
    for (_, mut s) in media.drain(..) {
        player::stop(&mut s);
    }
    state.emit_running(&app);
    Ok(())
}

#[tauri::command]
pub fn play_media_external(
    app: AppHandle,
    state: State<'_, AppState>,
    url: String,
    title: Option<String>,
) -> Result<(), String> {
    let source = url.trim().to_string();
    if source.is_empty() {
        return Err("URL de medio vacía".to_string());
    }
    let display_title = title
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| source.clone());
    let log_key = format!("media_{}", crate::state::now_ms());
    let (cfg, token) = {
        let g = state.lock();
        (g.cfg.clone(), g.token.clone())
    };
    let quality = cfg.quality.clone();
    let state_clone = state.inner().clone();
    std::thread::Builder::new()
        .name("launch-media".into())
        .spawn(move || {
            match player::launch_media(
                &cfg,
                &log_key,
                &source,
                &display_title,
                &quality,
                false,
                false,
                &token,
                None,
            ) {
                Ok(stream) => {
                    state_clone.lock().media_running.push((display_title, stream));
                    state_clone.emit_running(&app);
                }
                Err(err) => {
                    AppState::emit_toast(
                        &app,
                        format!("Error al abrir medio: {err}"),
                        "error",
                    );
                }
            }
        })
        .ok();
    Ok(())
}
