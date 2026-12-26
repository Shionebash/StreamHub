//! Background downloader for Twitch VODs and Clips using bundled Streamlink
//! and optional FFmpeg remuxing (`.ts` -> `.mp4`).

use crate::{config::Config, player};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::Duration;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaKind {
    Vod,
    Clip,
}

impl MediaKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Vod => "VOD",
            Self::Clip => "Clip",
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum DownloadStatus {
    Starting,
    Downloading { bytes: u64 },
    Remuxing,
    Done { path: PathBuf, bytes: u64 },
    Failed { error: String },
    Cancelled,
}

impl DownloadStatus {
    pub fn is_active(&self) -> bool {
        matches!(
            self,
            Self::Starting | Self::Downloading { .. } | Self::Remuxing
        )
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct DownloadEvent {
    pub id: u64,
    pub status: DownloadStatus,
}

pub struct DownloadRequest {
    pub id: u64,
    pub channel: String,
    pub title: String,
    pub source_url: String,
    pub quality: String,
    pub kind: MediaKind,
    pub dest_dir: PathBuf,
    pub token: String,
    pub cfg: Config,
}

pub fn default_download_dir() -> PathBuf {
    if let Some(dirs) = directories::UserDirs::new() {
        if let Some(dl) = dirs.download_dir() {
            return dl.to_path_buf();
        }
        if let Some(vid) = dirs.video_dir() {
            return vid.to_path_buf();
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

pub fn sanitize_filename(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len().min(80));
    for ch in raw.chars() {
        if out.len() >= 72 {
            break;
        }
        let bad = matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
            || ch.is_control();
        if bad {
            out.push('_');
        } else {
            out.push(ch);
        }
    }
    let trimmed = out.trim().trim_matches('.');
    if trimmed.is_empty() {
        "twitch_video".to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

pub fn spawn_download(
    req: DownloadRequest,
    tx: Sender<DownloadEvent>,
    cancel: Arc<AtomicBool>,
) {
    let _ = std::thread::Builder::new()
        .name(format!("dl-{}", req.id))
        .spawn(move || {
            let emit = |status: DownloadStatus| {
                let _ = tx.send(DownloadEvent { id: req.id, status });
            };

            emit(DownloadStatus::Starting);

            let streamlink = match player::resolve_tool(
                &req.cfg.streamlink,
                "streamlink",
                "instala Streamlink o configura su ruta",
            ) {
                Ok(p) => p,
                Err(err) => {
                    emit(DownloadStatus::Failed {
                        error: format!("{err:#}"),
                    });
                    return;
                }
            };

            let ffmpeg = player::resolve_tool(&req.cfg.ffmpeg, "ffmpeg", "").ok();

            if let Err(err) = std::fs::create_dir_all(&req.dest_dir) {
                emit(DownloadStatus::Failed {
                    error: format!("No se pudo crear carpeta de descargas: {err}"),
                });
                return;
            }

            let base = format!(
                "{}_{}_{}",
                sanitize_filename(&req.channel),
                sanitize_filename(&req.title),
                req.id
            );

            let (download_path, mp4_target) = if ffmpeg.is_some() {
                (
                    req.dest_dir.join(format!("{base}.part.ts")),
                    Some(req.dest_dir.join(format!("{base}.mp4"))),
                )
            } else {
                (req.dest_dir.join(format!("{base}.ts")), None)
            };

            let _ = std::fs::remove_file(&download_path);

            let quality_spec = build_quality_spec(&req.quality, req.kind);
            let cfg_guard = match player::write_streamlink_auth_config(&req.token) {
                Ok(g) => g,
                Err(err) => {
                    emit(DownloadStatus::Failed {
                        error: format!("{err:#}"),
                    });
                    return;
                }
            };

            let mut cmd = Command::new(&streamlink);
            cmd.arg("--force")
                .arg("--webbrowser-headless=true")
                .arg("--loglevel")
                .arg("error")
                .arg("-o")
                .arg(&download_path);
            if let Some(guard) = &cfg_guard {
                cmd.arg("--config").arg(guard.path());
            }
            cmd.arg(&req.source_url)
                .arg(&quality_spec)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::piped());

            #[cfg(windows)]
            cmd.creation_flags(CREATE_NO_WINDOW);

            let mut child = match cmd.spawn() {
                Ok(c) => c,
                Err(err) => {
                    emit(DownloadStatus::Failed {
                        error: format!("No se pudo iniciar Streamlink: {err}"),
                    });
                    return;
                }
            };

            let status_res = wait_with_progress(&mut child, &download_path, &cancel, &emit);
            drop(cfg_guard);

            match status_res {
                WaitOutcome::Cancelled => {
                    let _ = std::fs::remove_file(&download_path);
                    emit(DownloadStatus::Cancelled);
                    return;
                }
                WaitOutcome::Failed(err) => {
                    let _ = std::fs::remove_file(&download_path);
                    emit(DownloadStatus::Failed { error: err });
                    return;
                }
                WaitOutcome::Ok => {}
            }

            let downloaded_bytes = std::fs::metadata(&download_path)
                .map(|m| m.len())
                .unwrap_or(0);
            if downloaded_bytes == 0 {
                let _ = std::fs::remove_file(&download_path);
                emit(DownloadStatus::Failed {
                    error: "Streamlink terminó sin escribir datos (VOD privado o solo para subs)".into(),
                });
                return;
            }

            if let (Some(ffmpeg_path), Some(mp4_path)) = (ffmpeg, mp4_target) {
                emit(DownloadStatus::Remuxing);
                let _ = std::fs::remove_file(&mp4_path);
                let mut ff = Command::new(&ffmpeg_path);
                ff.args(["-y", "-loglevel", "error", "-i"])
                    .arg(&download_path)
                    .args(["-c", "copy", "-movflags", "+faststart"])
                    .arg(&mp4_path)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::piped());

                #[cfg(windows)]
                ff.creation_flags(CREATE_NO_WINDOW);

                let remux_ok = match ff.spawn() {
                    Ok(mut ff_child) => {
                        match wait_cancellable(&mut ff_child, &cancel) {
                            WaitOutcome::Cancelled => {
                                let _ = std::fs::remove_file(&download_path);
                                let _ = std::fs::remove_file(&mp4_path);
                                emit(DownloadStatus::Cancelled);
                                return;
                            }
                            WaitOutcome::Ok => mp4_path.exists(),
                            WaitOutcome::Failed(_) => false,
                        }
                    }
                    Err(_) => false,
                };

                if remux_ok {
                    let _ = std::fs::remove_file(&download_path);
                    let final_bytes = std::fs::metadata(&mp4_path)
                        .map(|m| m.len())
                        .unwrap_or(downloaded_bytes);
                    emit(DownloadStatus::Done {
                        path: mp4_path,
                        bytes: final_bytes,
                    });
                    return;
                }

                // Fallback: keep the downloaded `.ts` so the user does not lose progress.
                let fallback_ts = req.dest_dir.join(format!("{base}.ts"));
                let final_path = if std::fs::rename(&download_path, &fallback_ts).is_ok() {
                    fallback_ts
                } else {
                    download_path
                };
                emit(DownloadStatus::Done {
                    path: final_path,
                    bytes: downloaded_bytes,
                });
                return;
            }

            emit(DownloadStatus::Done {
                path: download_path,
                bytes: downloaded_bytes,
            });
        });
}

fn build_quality_spec(quality: &str, kind: MediaKind) -> String {
    let q = quality.trim();
    if kind == MediaKind::Clip || q.is_empty() || q == "best" {
        return "best,worst".to_string();
    }
    if q == "audio_only" {
        return "audio_only,worst".to_string();
    }
    let mut list = vec![q];
    for fallback in ["best", "1080p60", "720p60", "720p", "480p", "360p", "worst"] {
        if !list.contains(&fallback) {
            list.push(fallback);
        }
    }
    list.join(",")
}

enum WaitOutcome {
    Ok,
    Cancelled,
    Failed(String),
}

fn kill_tree(child: &mut Child) {
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill")
            .args(["/F", "/T", "/PID", &child.id().to_string()])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
    }
    let _ = child.kill();
    let _ = child.wait();
}

fn read_stderr_tail(child: &mut Child) -> String {
    use std::io::Read;
    let Some(mut pipe) = child.stderr.take() else {
        return String::new();
    };
    let mut buf = Vec::new();
    let _ = pipe.read_to_end(&mut buf);
    let text = String::from_utf8_lossy(&buf);
    text.lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("")
        .trim()
        .to_string()
}

fn wait_with_progress(
    child: &mut Child,
    path: &Path,
    cancel: &AtomicBool,
    emit: &impl Fn(DownloadStatus),
) -> WaitOutcome {
    let mut last_bytes = 0u64;
    loop {
        if cancel.load(Ordering::Relaxed) {
            kill_tree(child);
            return WaitOutcome::Cancelled;
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                if status.success() {
                    return WaitOutcome::Ok;
                }
                let err = read_stderr_tail(child);
                let msg = if err.is_empty() {
                    format!("Streamlink terminó con código {status}")
                } else {
                    err
                };
                return WaitOutcome::Failed(msg);
            }
            Ok(None) => {
                let bytes = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
                if bytes != last_bytes {
                    last_bytes = bytes;
                    emit(DownloadStatus::Downloading { bytes });
                }
                std::thread::sleep(Duration::from_millis(250));
            }
            Err(err) => {
                kill_tree(child);
                return WaitOutcome::Failed(format!("Error esperando descarga: {err}"));
            }
        }
    }
}

fn wait_cancellable(child: &mut Child, cancel: &AtomicBool) -> WaitOutcome {
    loop {
        if cancel.load(Ordering::Relaxed) {
            kill_tree(child);
            return WaitOutcome::Cancelled;
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                if status.success() {
                    return WaitOutcome::Ok;
                }
                let err = read_stderr_tail(child);
                return WaitOutcome::Failed(err);
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(200)),
            Err(err) => {
                kill_tree(child);
                return WaitOutcome::Failed(err.to_string());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_filename_strips_windows_invalid_chars() {
        assert_eq!(sanitize_filename("Stream: #1 / Test?"), "Stream_ #1 _ Test_");
        assert_eq!(sanitize_filename("..."), "twitch_video");
    }

    #[test]
    fn format_bytes_human_readable() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(2048), "2 KB");
        assert_eq!(format_bytes(5 * 1024 * 1024), "5.0 MB");
    }
}
