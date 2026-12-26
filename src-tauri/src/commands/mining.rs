use tauri::{AppHandle, State};

use crate::config;
use crate::gql::DeviceFlowPrompt;
use crate::mining;
use crate::state::AppState;

#[tauri::command]
pub async fn mining_start_device_auth(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<DeviceFlowPrompt, String> {
    let state_clone = state.inner().clone();
    tokio::task::spawn_blocking(move || state_clone.spawn_device_auth_blocking(app))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn mining_cancel_device_auth(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    state.cancel_device_auth_internal();
    state.emit_mining(&app);
    Ok(())
}

#[tauri::command]
pub fn mining_logout(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    state.stop_mining_internal(&app);
    state.cancel_device_auth_internal();
    let _ = config::delete_mining_token();
    {
        let mut g = state.lock();
        g.mining_token.clear();
        g.mining_points.clear();
        g.mining_contexts.clear();
        g.mining_watch_ticks.clear();
        g.mining_chests.clear();
        g.mining_drops.clear();
        g.mining_auth_error = None;
        g.mining_log
            .push("Sesión de minería cerrada".to_string());
    }
    state.emit_mining(&app);
    AppState::emit_toast(&app, "Sesión de minería cerrada", "info");
    Ok(())
}

#[tauri::command]
pub async fn mining_start(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let state_clone = state.inner().clone();
    tokio::task::spawn_blocking(move || state_clone.start_mining_internal(&app))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn mining_stop(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    state.stop_mining_internal(&app);
    Ok(())
}

#[tauri::command]
pub fn mining_refresh_channel(state: State<'_, AppState>, channel: String) -> Result<(), String> {
    let clean = channel.trim().trim_start_matches('#').to_lowercase();
    if clean.is_empty() {
        return Err("Canal vacío".to_string());
    }
    let tx = state
        .lock()
        .mining_tx
        .clone()
        .ok_or_else(|| "El motor de puntos no está activo".to_string())?;
    tx.send(mining::Command::RefreshChannel(clean))
        .map_err(|e| format!("no se pudo refrescar el canal: {e}"))
}

#[tauri::command]
pub fn mining_redeem_reward(
    state: State<'_, AppState>,
    channel_id: String,
    reward_id: String,
    user_input: Option<String>,
) -> Result<(), String> {
    let (tx, channel, resolved_channel_id, reward) = {
        let g = state.lock();
        let tx = g
            .mining_tx
            .clone()
            .ok_or_else(|| "El motor de puntos no está activo".to_string())?;
        let found = g.mining_contexts.iter().find_map(|(ch, ctx)| {
            if ctx.channel_id == channel_id || ch.eq_ignore_ascii_case(&channel_id) {
                ctx.rewards
                    .iter()
                    .find(|r| r.id == reward_id)
                    .map(|r| (ch.clone(), ctx.channel_id.clone(), r.clone()))
            } else {
                None
            }
        });
        let Some((channel, resolved_channel_id, reward)) = found else {
            return Err("No se encontró la recompensa solicitada".to_string());
        };
        (tx, channel, resolved_channel_id, reward)
    };
    tx.send(mining::Command::Redeem {
        channel,
        channel_id: resolved_channel_id,
        reward,
        text_input: user_input.filter(|s| !s.trim().is_empty()),
    })
    .map_err(|e| format!("no se pudo canjear la recompensa: {e}"))
}

#[tauri::command]
pub fn mining_claim_chest(
    state: State<'_, AppState>,
    channel: String,
    channel_id: String,
    claim_id: String,
) -> Result<(), String> {
    let (tx, points) = {
        let g = state.lock();
        let tx = g
            .mining_tx
            .clone()
            .ok_or_else(|| "El motor de puntos no está activo".to_string())?;
        let points = g
            .mining_chests
            .iter()
            .find(|c| c.claim_id == claim_id)
            .map(|c| c.points)
            .unwrap_or(50);
        (tx, points)
    };
    tx.send(mining::Command::Claim(mining::Chest {
        channel: channel.trim().to_lowercase(),
        channel_id,
        claim_id,
        points,
    }))
    .map_err(|e| format!("no se pudo reclamar el cofre: {e}"))
}
