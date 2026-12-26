use std::fs;
use std::process::Command;

use tauri::{AppHandle, State};

use crate::config::{self, Config};
use crate::player;
use crate::state::{AppState, BootstrapPayload};
use crate::theme::{self, CustomColors, Theme, ThemeTokens};

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedToolsDto {
    pub mpv: Option<String>,
    pub vlc: Option<String>,
    pub streamlink: Option<String>,
    pub ffmpeg: Option<String>,
    pub chatterino: Option<String>,
}

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn parse_theme(raw: &str) -> Theme {
    match raw.trim().to_ascii_lowercase().as_str() {
        "broadcastdark" => Theme::BroadcastDark,
        "broadcastlight" => Theme::BroadcastLight,
        "cozydark" => Theme::CozyDark,
        "cozylight" => Theme::CozyLight,
        "postknight" | "light" => Theme::Postknight,
        "night" | "dark" => Theme::Night,
        "forest" => Theme::Forest,
        "ocean" => Theme::Ocean,
        "sakura" => Theme::Sakura,
        _ => Theme::BroadcastDark,
    }
}

#[tauri::command]
pub fn get_bootstrap(state: State<'_, AppState>) -> Result<BootstrapPayload, String> {
    Ok(state.bootstrap_payload())
}

fn merge_config_preserving_credentials(current: &Config, mut incoming: Config) -> Config {
    // Credentials are managed exclusively via save_credentials / clear_credentials.
    incoming.client_id = current.client_id.clone();
    incoming
}

#[tauri::command]
pub fn save_config(state: State<'_, AppState>, config: Config) -> Result<(), String> {
    let mut g = state.lock();
    let next = merge_config_preserving_credentials(&g.cfg, config);
    next.save().map_err(|e| e.to_string())?;
    g.cfg = next;
    Ok(())
}

#[tauri::command]
pub fn detect_tools(state: State<'_, AppState>) -> DetectedToolsDto {
    let cfg = state.lock().cfg.clone();
    let find = |configured: &str, fallback: &str| {
        player::resolve_tool(configured, fallback, "")
            .ok()
            .map(|p| p.to_string_lossy().into_owned())
    };
    DetectedToolsDto {
        mpv: find(&cfg.mpv, "mpv"),
        vlc: find(&cfg.vlc, "vlc"),
        streamlink: find(&cfg.streamlink, "streamlink"),
        ffmpeg: find(&cfg.ffmpeg, "ffmpeg"),
        chatterino: find(&cfg.chatterino, "chatterino"),
    }
}

#[tauri::command]
pub fn save_credentials(
    app: AppHandle,
    state: State<'_, AppState>,
    client_id: String,
    token: String,
) -> Result<(), String> {
    let client_id = client_id.trim().to_string();
    let token = token
        .trim()
        .strip_prefix("oauth:")
        .unwrap_or(token.trim())
        .to_string();

    if !token.is_empty() {
        config::save_token(&token).map_err(|e| e.to_string())?;
    }

    let (chat_tx, active_token, login) = {
        let mut g = state.lock();
        let mut next_cfg = g.cfg.clone();
        next_cfg.client_id = client_id;
        next_cfg.save().map_err(|e| e.to_string())?;
        g.cfg = next_cfg;
        if !token.is_empty() {
            g.token = token;
        }
        (g.chat_tx.clone(), g.token.clone(), g.my_login.clone())
    };

    // Restart chat thread with updated identity if it is running.
    if let Some(chat_tx) = chat_tx {
        let _ = chat_tx.send(crate::chat::Command::Identity {
            token: active_token,
            login,
        });
    }

    state.spawn_identity_refresh(app.clone());
    AppState::emit_toast(&app, "Credenciales guardadas", "success");
    Ok(())
}

#[tauri::command]
pub fn clear_credentials(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let _ = config::delete_token();
    {
        let mut g = state.lock();
        let mut next_cfg = g.cfg.clone();
        next_cfg.client_id.clear();
        next_cfg.save().map_err(|e| e.to_string())?;
        g.cfg = next_cfg;
        g.token.clear();
        g.my_login.clear();
        g.my_id.clear();
        g.followed.clear();
    }
    state.stop_chat_thread();
    AppState::emit_toast(&app, "Credenciales eliminadas", "info");
    Ok(())
}

#[tauri::command]
pub fn set_theme(
    state: State<'_, AppState>,
    theme: String,
    accent: Option<String>,
) -> Result<ThemeTokens, String> {
    let parsed = parse_theme(&theme);
    let (tokens, cfg) = {
        let mut g = state.lock();
        g.cfg.theme = parsed;
        if let Some(acc) = accent {
            if !acc.trim().is_empty() {
                g.cfg.accent = acc.trim().to_string();
            }
        } else if g.cfg.accent.trim().is_empty() {
            g.cfg.accent = parsed.default_accent().to_string();
        }
        let tokens = theme::tokens_for(g.cfg.theme, &g.cfg.accent, &g.cfg.custom_colors);
        (tokens, g.cfg.clone())
    };
    cfg.save().map_err(|e| e.to_string())?;
    Ok(tokens)
}

#[tauri::command]
pub fn set_custom_colors(
    state: State<'_, AppState>,
    custom_colors: CustomColors,
) -> Result<ThemeTokens, String> {
    let (tokens, cfg) = {
        let mut g = state.lock();
        g.cfg.custom_colors = custom_colors;
        let tokens = theme::tokens_for(g.cfg.theme, &g.cfg.accent, &g.cfg.custom_colors);
        (tokens, g.cfg.clone())
    };
    cfg.save().map_err(|e| e.to_string())?;
    Ok(tokens)
}

#[tauri::command]
pub fn get_theme_tokens(state: State<'_, AppState>) -> Result<ThemeTokens, String> {
    let g = state.lock();
    Ok(theme::tokens_for(
        g.cfg.theme,
        &g.cfg.accent,
        &g.cfg.custom_colors,
    ))
}

#[tauri::command]
pub async fn pick_file(
    title: Option<String>,
    filters: Option<Vec<(String, Vec<String>)>>,
) -> Result<Option<String>, String> {
    tokio::task::spawn_blocking(move || {
        let mut dialog = rfd::FileDialog::new();
        if let Some(t) = title.filter(|s| !s.trim().is_empty()) {
            dialog = dialog.set_title(t);
        }
        if let Some(list) = filters {
            for (name, exts) in list {
                let refs: Vec<&str> = exts.iter().map(|s| s.as_str()).collect();
                dialog = dialog.add_filter(name, &refs);
            }
        }
        dialog
            .pick_file()
            .map(|p| p.to_string_lossy().to_string())
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn pick_folder(title: Option<String>) -> Result<Option<String>, String> {
    tokio::task::spawn_blocking(move || {
        let mut dialog = rfd::FileDialog::new();
        if let Some(t) = title.filter(|s| !s.trim().is_empty()) {
            dialog = dialog.set_title(t);
        }
        dialog
            .pick_folder()
            .map(|p| p.to_string_lossy().to_string())
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_external(url: String) -> Result<(), String> {
    let trimmed = url.trim();
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return Err("Solo se permiten URLs http:// o https://".to_string());
    }
    if trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("URL inválida".to_string());
    }

    #[cfg(windows)]
    {
        Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", trimmed])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("no se pudo abrir URL: {e}"))?;
        return Ok(());
    }
    #[cfg(not(windows))]
    {
        Err("open_external solo está soportado en Windows".to_string())
    }
}

#[tauri::command]
pub fn reveal_path(path: String) -> Result<(), String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("Ruta vacía".to_string());
    }
    let pb = std::path::PathBuf::from(trimmed);
    if !pb.exists() {
        return Err(format!("La ruta no existe: {trimmed}"));
    }
    #[cfg(windows)]
    {
        let mut cmd = Command::new("explorer");
        if pb.is_file() {
            cmd.arg(format!("/select,{}", pb.display()));
        } else {
            cmd.arg(pb.as_os_str());
        }
        cmd.spawn()
            .map_err(|e| format!("no se pudo abrir el explorador: {e}"))?;
        return Ok(());
    }
    #[cfg(not(windows))]
    {
        Err("reveal_path solo está soportado en Windows".to_string())
    }
}

#[tauri::command]
pub fn get_logs(channel: Option<String>) -> Result<String, String> {
    if let Some(ch) = channel.filter(|s| !s.trim().is_empty()) {
        let path = config::log_path(&ch);
        return Ok(fs::read_to_string(path).unwrap_or_default());
    }
    let dir = config::logs_dir();
    let Ok(entries) = fs::read_dir(dir) else {
        return Ok(String::new());
    };
    let mut parts = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() {
            if let Ok(text) = fs::read_to_string(&path) {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("log");
                parts.push(format!("=== {name} ===\n{text}"));
            }
        }
    }
    Ok(parts.join("\n\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_config_keeps_current_client_id_when_incoming_is_empty() {
        let current = Config {
            client_id: "existing-client-id".to_string(),
            embedded_volume: 70,
            ..Config::default()
        };
        let incoming = Config {
            client_id: String::new(),
            embedded_volume: 45,
            quality: "720p60".to_string(),
            ..Config::default()
        };

        let merged = merge_config_preserving_credentials(&current, incoming);
        assert_eq!(merged.client_id, "existing-client-id");
        assert_eq!(merged.embedded_volume, 45);
        assert_eq!(merged.quality, "720p60");
    }

    #[test]
    fn merge_config_keeps_current_client_id_when_incoming_differs() {
        let current = Config {
            client_id: "saved-id".to_string(),
            ..Config::default()
        };
        let incoming = Config {
            client_id: "stale-id".to_string(),
            ..Config::default()
        };

        let merged = merge_config_preserving_credentials(&current, incoming);
        assert_eq!(merged.client_id, "saved-id");
    }
}
