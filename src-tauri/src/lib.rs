pub mod chat;
pub mod commands;
pub mod config;
pub mod credentials;
pub mod downloader;
pub mod embedded_win;
pub mod emote_cache;
pub mod emotes;
pub mod events;
pub mod gql;
pub mod mining;
pub mod player;
pub mod pubsub;
pub mod seven_tv;
pub mod sevent;
pub mod state;
pub mod theme;
pub mod twitch;
pub mod updater;
pub mod ws;

use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::io::Read;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;
use std::time::Duration;

use tauri::http::{header, Response, StatusCode};
use tauri::Manager;

const MAX_EMOTE_BYTES: u64 = 8 * 1024 * 1024;

fn emote_http_client() -> &'static reqwest::blocking::Client {
    static CLIENT: OnceLock<reqwest::blocking::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::blocking::Client::builder()
            .user_agent(format!("StreamHub/{}", updater::CURRENT_VERSION))
            .timeout(Duration::from_secs(12))
            .redirect(reqwest::redirect::Policy::limited(3))
            .build()
            .unwrap_or_default()
    })
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => {
                let hi = (bytes[i + 1] as char).to_digit(16);
                let lo = (bytes[i + 2] as char).to_digit(16);
                if let (Some(h), Some(l)) = (hi, lo) {
                    out.push(((h << 4) | l) as u8);
                    i += 3;
                } else {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn parse_emote_query(uri: &str) -> (String, String) {
    let query = uri.split_once('?').map(|(_, q)| q).unwrap_or("");
    let mut channel = String::new();
    let mut url = String::new();
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            match k {
                "channel" => channel = percent_decode(v),
                "url" => url = percent_decode(v),
                _ => {}
            }
        }
    }
    if channel.is_empty() {
        channel = "_global".to_string();
    }
    (channel, url)
}

fn is_allowed_emote_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    if rest.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return false;
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') {
        return false;
    }
    let host = authority
        .split(':')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(
        host.as_str(),
        "static-cdn.jtvnw.net" | "cdn.7tv.app" | "cdn.betterttv.net" | "cdn.frankerfacez.com"
    ) || host.ends_with(".jtvnw.net")
        || host.ends_with(".twitch.tv")
        || host.ends_with(".7tv.app")
}

fn emote_cache_path(channel: &str, url: &str) -> std::path::PathBuf {
    let mut hasher = DefaultHasher::new();
    url.hash(&mut hasher);
    let hash = hasher.finish();
    let clean = url.split(['?', '#']).next().unwrap_or(url);
    let ext = clean.rsplit('.').next().unwrap_or("");
    let ext = if !ext.is_empty()
        && ext.len() <= 5
        && ext.chars().all(|c| c.is_ascii_alphanumeric())
    {
        ext.to_ascii_lowercase()
    } else {
        "img".to_string()
    };
    emote_cache::channel_dir(channel)
        .join("img")
        .join(format!("{hash:016x}.{ext}"))
}

fn sniff_image_mime(bytes: &[u8], header_ct: Option<&str>) -> &'static str {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return "image/png";
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return "image/gif";
    }
    if bytes.starts_with(b"\xff\xd8\xff") {
        return "image/jpeg";
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return "image/webp";
    }
    if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" && (&bytes[8..12] == b"avif" || &bytes[8..12] == b"avis") {
        return "image/avif";
    }
    if let Some(ct) = header_ct {
        let lower = ct.to_ascii_lowercase();
        if lower.contains("webp") {
            return "image/webp";
        }
        if lower.contains("gif") {
            return "image/gif";
        }
        if lower.contains("png") {
            return "image/png";
        }
        if lower.contains("jpeg") || lower.contains("jpg") {
            return "image/jpeg";
        }
        if lower.contains("avif") {
            return "image/avif";
        }
    }
    "application/octet-stream"
}

fn emote_response(status: StatusCode, content_type: &str, body: Vec<u8>, immutable: bool) -> Response<Vec<u8>> {
    let mut builder = Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*");
    if immutable {
        builder = builder.header(header::CACHE_CONTROL, "public, max-age=31536000, immutable");
    }
    builder.body(body).unwrap()
}

fn handle_emote_request(uri: &str) -> Response<Vec<u8>> {
    static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

    let (channel, url) = parse_emote_query(uri);
    if !is_allowed_emote_url(&url) {
        return emote_response(
            StatusCode::FORBIDDEN,
            "text/plain",
            b"forbidden emote host".to_vec(),
            false,
        );
    }

    let path = emote_cache_path(&channel, &url);
    if let Ok(bytes) = fs::read(&path) {
        let mime = sniff_image_mime(&bytes, None);
        return emote_response(StatusCode::OK, mime, bytes, true);
    }

    let resp = match emote_http_client().get(&url).send() {
        Ok(r) => r,
        Err(err) => {
            return emote_response(
                StatusCode::BAD_GATEWAY,
                "text/plain",
                err.to_string().into_bytes(),
                false,
            );
        }
    };

    if !is_allowed_emote_url(resp.url().as_str()) {
        return emote_response(
            StatusCode::FORBIDDEN,
            "text/plain",
            b"forbidden redirect host".to_vec(),
            false,
        );
    }

    if !resp.status().is_success() {
        return emote_response(
            StatusCode::NOT_FOUND,
            "text/plain",
            format!("HTTP {}", resp.status()).into_bytes(),
            false,
        );
    }

    let header_ct = resp
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());

    let mut bytes = Vec::new();
    if let Err(err) = resp.take(MAX_EMOTE_BYTES + 1).read_to_end(&mut bytes) {
        return emote_response(
            StatusCode::BAD_GATEWAY,
            "text/plain",
            err.to_string().into_bytes(),
            false,
        );
    }
    if bytes.len() as u64 > MAX_EMOTE_BYTES {
        return emote_response(
            StatusCode::PAYLOAD_TOO_LARGE,
            "text/plain",
            b"emote image too large".to_vec(),
            false,
        );
    }

    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let fname = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("emote");
    let tmp = path.with_file_name(format!("{fname}.{}.{seq}.tmp", std::process::id()));
    if fs::write(&tmp, &bytes).is_ok() && fs::rename(&tmp, &path).is_err() {
        let _ = fs::remove_file(&tmp);
    }

    let mime = sniff_image_mime(&bytes, header_ct.as_deref());
    emote_response(StatusCode::OK, mime, bytes, true)
}

pub fn run() {
    let app_state = state::AppState::new();
    let setup_state = app_state.clone();

    let app = tauri::Builder::default()
        .manage(app_state)
        .register_asynchronous_uri_scheme_protocol("sh-emote", |_ctx, request, responder| {
            let uri = request.uri().to_string();
            std::thread::Builder::new()
                .name("sh-emote".into())
                .spawn(move || {
                    let resp = handle_emote_request(&uri);
                    responder.respond(resp);
                })
                .ok();
        })
        .setup(move |app| {
            let handle = app.handle().clone();
            events::spawn_bridges(handle.clone(), setup_state.clone());
            setup_state.spawn_identity_refresh(handle.clone());
            setup_state.load_global_emotes(handle.clone());

            if setup_state.lock().cfg.auto_update {
                let u_state = setup_state.clone();
                let u_app = handle.clone();
                std::thread::Builder::new()
                    .name("startup-update-check".into())
                    .spawn(move || {
                        if let Ok(updater::UpdateCheck::Available(release)) =
                            updater::check_latest()
                        {
                            let mut g = u_state.lock();
                            g.available_release = Some(release.clone());
                            g.update_state = state::UpdateStateDto::Available { release };
                            drop(g);
                            u_state.emit_updater(&u_app);
                        }
                    })
                    .ok();
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // app
            commands::app::get_bootstrap,
            commands::app::save_config,
            commands::app::detect_tools,
            commands::app::save_credentials,
            commands::app::clear_credentials,
            commands::app::set_theme,
            commands::app::set_custom_colors,
            commands::app::get_theme_tokens,
            commands::app::pick_file,
            commands::app::pick_folder,
            commands::app::open_external,
            commands::app::reveal_path,
            commands::app::get_logs,
            // twitch
            commands::twitch::refresh_live,
            commands::twitch::fetch_followed,
            commands::twitch::fetch_games,
            commands::twitch::fetch_explore_streams,
            commands::twitch::search_twitch,
            commands::twitch::search_more_categories,
            commands::twitch::fetch_channel_profile,
            commands::twitch::fetch_channel_videos,
            commands::twitch::fetch_channel_clips,
            commands::twitch::fetch_avatars,
            // queue
            commands::queue::add_channel,
            commands::queue::remove_channel,
            commands::queue::toggle_favorite,
            commands::queue::toggle_audio,
            commands::queue::play_channel,
            commands::queue::play_queue_all,
            commands::queue::play_queue_grid,
            commands::queue::stop_channel,
            commands::queue::stop_all,
            commands::queue::play_media_external,
            // player
            commands::player::embedded_play,
            commands::player::embedded_play_media,
            commands::player::embedded_stop,
            commands::player::embedded_set_bounds,
            commands::player::embedded_toggle_pause,
            commands::player::embedded_toggle_mute,
            commands::player::embedded_set_volume,
            commands::player::embedded_set_quality,
            commands::player::embedded_set_audio_only,
            commands::player::embedded_seek,
            commands::player::embedded_open_external,
            // chat
            commands::chat::chat_join,
            commands::chat::chat_part,
            commands::chat::chat_send,
            commands::chat::chat_whisper,
            commands::chat::chat_load_history,
            commands::chat::chat_get_emotes,
            commands::chat::emote_cache_scan,
            commands::chat::emote_cache_clear,
            // mining
            commands::mining::mining_start_device_auth,
            commands::mining::mining_cancel_device_auth,
            commands::mining::mining_logout,
            commands::mining::mining_start,
            commands::mining::mining_stop,
            commands::mining::mining_refresh_channel,
            commands::mining::mining_redeem_reward,
            commands::mining::mining_claim_chest,
            // downloads
            commands::downloads::download_start,
            commands::downloads::download_cancel,
            commands::downloads::download_list,
            // updater
            commands::updater::updater_check,
            commands::updater::updater_download,
            commands::updater::updater_apply_restart,
        ])
        .build(tauri::generate_context!())
        .expect("error while building StreamHub");

    app.run(|app_handle, event| {
        if let tauri::RunEvent::Exit = event {
            app_handle.state::<state::AppState>().shutdown(app_handle);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_decode_preserves_plus_and_decodes_hex() {
        assert_eq!(
            percent_decode("https%3A%2F%2Fcdn.7tv.app%2Femote%2Fa+b%20c%2F2x.webp"),
            "https://cdn.7tv.app/emote/a+b c/2x.webp"
        );
    }

    #[test]
    fn allowed_emote_urls_validate_hosts_and_scheme() {
        assert!(is_allowed_emote_url("https://static-cdn.jtvnw.net/emoticons/v2/123/default/dark/2.0"));
        assert!(is_allowed_emote_url("https://cdn.7tv.app/emote/abc/2x.webp"));
        assert!(is_allowed_emote_url("https://edge.7tv.app/emote/abc/2x.webp"));
        assert!(is_allowed_emote_url("https://cdn.betterttv.net/emote/xyz/2x"));
        assert!(is_allowed_emote_url("https://cdn.frankerfacez.com/emote/99/2"));
        assert!(is_allowed_emote_url("https://sub.jtvnw.net/a.png"));
        assert!(!is_allowed_emote_url("http://cdn.7tv.app/emote/abc/2x.webp"));
        assert!(!is_allowed_emote_url("https://evil.example/a.png"));
        assert!(!is_allowed_emote_url("https://user@cdn.7tv.app/a.png"));
    }

    #[test]
    fn parse_emote_query_extracts_channel_and_url() {
        let (ch, url) = parse_emote_query(
            "http://sh-emote.localhost/img?channel=test&url=https%3A%2F%2Fcdn.7tv.app%2Femote%2F123%2F2x.webp",
        );
        assert_eq!(ch, "test");
        assert_eq!(url, "https://cdn.7tv.app/emote/123/2x.webp");

        let (default_ch, _) = parse_emote_query(
            "sh-emote://localhost/img?url=https%3A%2F%2Fcdn.7tv.app%2Femote%2F1%2F2x.webp",
        );
        assert_eq!(default_ch, "_global");
    }
}
