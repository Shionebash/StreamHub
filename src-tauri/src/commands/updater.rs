use std::time::Instant;

use tauri::{AppHandle, State};

use crate::state::{AppState, UpdateStateDto};
use crate::updater::{self, UpdateCheck};

#[tauri::command]
pub async fn updater_check(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<UpdateStateDto, String> {
    {
        let mut g = state.lock();
        g.update_state = UpdateStateDto::Checking;
        g.last_update_check = Instant::now();
    }
    state.emit_updater(&app);

    let state_clone = state.inner().clone();
    let result = tokio::task::spawn_blocking(updater::check_latest)
        .await
        .map_err(|e| e.to_string())?;

    let new_state = match result {
        Ok(UpdateCheck::UpToDate { latest, .. }) => UpdateStateDto::UpToDate { latest },
        Ok(UpdateCheck::Available(release)) => {
            state_clone.lock().available_release = Some(release.clone());
            UpdateStateDto::Available { release }
        }
        Err(err) => UpdateStateDto::Error {
            message: err.to_string(),
        },
    };
    state_clone.lock().update_state = new_state.clone();
    state_clone.emit_updater(&app);
    Ok(new_state)
}

#[tauri::command]
pub async fn updater_download(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let release = state
        .lock()
        .available_release
        .clone()
        .ok_or_else(|| "No hay ninguna actualización disponible para descargar".to_string())?;

    {
        let mut g = state.lock();
        g.update_state = UpdateStateDto::Downloading {
            label: release.version_label.clone(),
        };
    }
    state.emit_updater(&app);

    let state_clone = state.inner().clone();
    let res = tokio::task::spawn_blocking(move || updater::download_and_stage(&release))
        .await
        .map_err(|e| e.to_string())?;

    match res {
        Ok(staged) => {
            let label = staged.version_label.clone();
            let mut g = state_clone.lock();
            g.staged_update = Some(staged);
            g.update_state = UpdateStateDto::Ready {
                version_label: label.clone(),
            };
            drop(g);
            state_clone.emit_updater(&app);
            AppState::emit_toast(
                &app,
                format!("Actualización {label} lista para instalar"),
                "success",
            );
            Ok(())
        }
        Err(err) => {
            let msg = err.to_string();
            state_clone.lock().update_state = UpdateStateDto::Error {
                message: msg.clone(),
            };
            state_clone.emit_updater(&app);
            Err(msg)
        }
    }
}

#[tauri::command]
pub fn updater_apply_restart(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let staged = state
        .lock()
        .staged_update
        .clone()
        .ok_or_else(|| "No hay ninguna actualización descargada".to_string())?;
    updater::apply_and_restart(&staged).map_err(|e| e.to_string())?;
    state.shutdown(&app);
    app.exit(0);
    Ok(())
}
