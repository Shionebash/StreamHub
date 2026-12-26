use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use tauri::{AppHandle, State};

use crate::downloader::{self, DownloadRequest, DownloadStatus, MediaKind};
use crate::state::{now_ms, AppState, DownloadJobDto};

#[tauri::command]
pub fn download_start(
    app: AppHandle,
    state: State<'_, AppState>,
    channel: String,
    title: String,
    url: String,
    kind: String,
    quality: String,
    dest_dir: Option<String>,
) -> Result<DownloadJobDto, String> {
    let source_url = url.trim().to_string();
    if source_url.is_empty() {
        return Err("URL de descarga vacía".to_string());
    }
    let media_kind = if kind.eq_ignore_ascii_case("clip") {
        MediaKind::Clip
    } else {
        MediaKind::Vod
    };
    let dest = dest_dir
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(downloader::default_download_dir);

    let cancel = Arc::new(AtomicBool::new(false));
    let (id, job, req, tx) = {
        let mut g = state.lock();
        let id = g.next_dl_id;
        g.next_dl_id = g.next_dl_id.wrapping_add(1);
        let job = DownloadJobDto {
            id,
            channel: channel.trim().to_lowercase(),
            title: title.trim().to_string(),
            kind: media_kind,
            quality: if quality.trim().is_empty() {
                g.cfg.quality.clone()
            } else {
                quality.trim().to_string()
            },
            dest_dir: dest.to_string_lossy().to_string(),
            status: DownloadStatus::Starting,
            started_at_ms: now_ms(),
        };
        let req = DownloadRequest {
            id,
            channel: job.channel.clone(),
            title: job.title.clone(),
            source_url,
            quality: job.quality.clone(),
            kind: media_kind,
            dest_dir: dest,
            token: g.token.clone(),
            cfg: g.cfg.clone(),
        };
        g.downloads.insert(0, job.clone());
        g.download_cancels.insert(id, Arc::clone(&cancel));
        (id, job, req, g.download_events_tx.clone())
    };
    let _ = id;
    downloader::spawn_download(req, tx, cancel);
    state.emit_downloads(&app);
    Ok(job)
}

#[tauri::command]
pub fn download_cancel(
    app: AppHandle,
    state: State<'_, AppState>,
    id: u64,
) -> Result<(), String> {
    let cancel = state.lock().download_cancels.get(&id).cloned();
    if let Some(flag) = cancel {
        flag.store(true, Ordering::Relaxed);
    }
    state.emit_downloads(&app);
    Ok(())
}

#[tauri::command]
pub fn download_list(state: State<'_, AppState>) -> Result<Vec<DownloadJobDto>, String> {
    Ok(state.lock().downloads.clone())
}
