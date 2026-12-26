use crate::config::{self, Config, Player};
use anyhow::{bail, Context, Result};
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Browser User-Agent sent to Twitch HLS endpoints so external/embedded players
/// are not immediately discounted as raw CLI/bot clients.
pub const BROWSER_USER_AGENT: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

pub struct RunningStream {
    pub child: Child,
    pub log_path: PathBuf,
    pub started: Instant,
}

impl Drop for RunningStream {
    fn drop(&mut self) {
        // Red de seguridad: si la app se cierra mientras el reproductor sigue
        // vivo, no dejar el proceso huérfano.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Posición y tamaño de la ventana del reproductor, en píxeles físicos.
#[derive(Clone, Copy, Debug)]
pub struct Geometry {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

pub fn launch_at(
    cfg: &Config,
    channel: &str,
    quality: &str,
    audio_only: bool,
    token: &str,
    geometry: Option<Geometry>,
) -> Result<RunningStream> {
    let source = format!("twitch.tv/{channel}");
    launch_media(cfg, channel, &source, channel, quality, audio_only, true, token, geometry)
}

/// Launches an external player (mpv/VLC) for any Twitch source (live channel, VOD, or Clip).
#[allow(clippy::too_many_arguments)]
pub fn launch_media(
    cfg: &Config,
    log_key: &str,
    source: &str,
    title: &str,
    quality: &str,
    audio_only: bool,
    is_live: bool,
    token: &str,
    geometry: Option<Geometry>,
) -> Result<RunningStream> {
    let streamlink = resolve_tool(&cfg.streamlink, "streamlink", "instala Streamlink o configura su ruta")?;

    let (hls_url, _got_quality) = if audio_only {
        get_hls_url(&streamlink, token, source, &["audio_only", "worst"])
            .context("no se pudo obtener la URL de audio")?
    } else {
        let mut qualities = vec![quality.to_string()];
        for q in ["best", "1080p60", "720p60", "720p", "480p", "360p", "worst"] {
            if !qualities.iter().any(|x| x == q) {
                qualities.push(q.to_string());
            }
        }
        let refs: Vec<&str> = qualities.iter().map(|s| s.as_str()).collect();
        get_hls_url(&streamlink, token, source, &refs)
            .context("no se pudo obtener la URL del stream")?
    };

    let log_path = config::log_path(log_key);
    let log_out = File::create(&log_path)
        .with_context(|| format!("no se pudo crear {}", log_path.display()))?;
    let log_err = log_out.try_clone()?;

    let mut cmd = match cfg.player {
        Player::Vlc => {
            let vlc = resolve_tool(&cfg.vlc, "vlc", "instala VLC o configura su ruta")?;
            let mut c = Command::new(vlc);
            if is_live {
                c.arg("--loop");
            }
            c.arg(format!("--meta-title={title}"))
                .arg(format!("--http-user-agent={BROWSER_USER_AGENT}"))
                .arg("--http-referrer=https://www.twitch.tv/")
                .arg("--qt-minimal-view")
                .arg("--no-video-title-show")
                .arg("--no-one-instance")
                .arg("--no-qt-privacy-ask")
                .arg("--no-qt-error-dialogs")
                .arg("--no-media-library")
                .arg("--quiet");
            if audio_only {
                c.arg("--no-video");
            }
            if let Some(g) = geometry {
                c.arg(format!("--video-x={}", g.x))
                    .arg(format!("--video-y={}", g.y))
                    .arg(format!("--width={}", g.width))
                    .arg(format!("--height={}", g.height));
            }
            c.arg(&hls_url);
            c
        }
        Player::Mpv => {
            let mpv = resolve_tool(&cfg.mpv, "mpv", "instala mpv o configura su ruta")?;
            let mut c = Command::new(mpv);
            if is_live {
                c.arg("--loop-file=inf");
            }
            c.arg("--no-config")
                .arg(format!("--title={title}"))
                .arg(format!("--log-file={}", log_path.display()))
                .arg(format!("--user-agent={BROWSER_USER_AGENT}"))
                .arg("--referrer=https://www.twitch.tv/")
                .arg("--http-header-fields=Origin: https://www.twitch.tv")
                .arg("--force-window=yes")
                .arg("--keep-open=no")
                .arg("--volume=70")
                .arg("--audio-exclusive=no")
                .arg("--cache=yes");
            if audio_only {
                c.arg("--no-video").arg("--volume=100");
            }
            if cfg.hwaccel {
                c.arg("--hwdec=auto-safe");
            }
            if let Some(g) = geometry {
                c.arg(format!(
                    "--geometry={}x{}{:+}{:+}",
                    g.width, g.height, g.x, g.y
                ));
            }
            c.arg(&hls_url);
            c
        }
    };

    cmd.stdin(Stdio::null())
        .stdout(Stdio::from(log_out))
        .stderr(Stdio::from(log_err));

    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let child = cmd
        .spawn()
        .with_context(|| format!("no se pudo iniciar el reproductor para {title}"))?;

    Ok(RunningStream {
        child,
        log_path,
        started: Instant::now(),
    })
}

pub(crate) struct TempFileGuard(PathBuf);

impl TempFileGuard {
    pub(crate) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Normalizes a Twitch OAuth token into the `OAuth <token>` header value
/// required by Streamlink's `twitch-api-header=Authorization=...`.
pub(crate) fn format_streamlink_auth(token: &str) -> Option<String> {
    let cleaned = token.replace(['\r', '\n'], "");
    let mut trimmed = cleaned.trim();
    for prefix in ["oauth:", "OAuth ", "Bearer "] {
        if trimmed.len() >= prefix.len() && trimmed[..prefix.len()].eq_ignore_ascii_case(prefix) {
            trimmed = trimmed[prefix.len()..].trim();
        }
    }
    if trimmed.is_empty() {
        None
    } else {
        Some(format!("OAuth {trimmed}"))
    }
}

/// Writes a temporary Streamlink config file containing the Twitch OAuth header
/// so the token is never exposed in process command-line arguments.
pub(crate) fn write_streamlink_auth_config(token: &str) -> Result<Option<TempFileGuard>> {
    let Some(auth_value) = format_streamlink_auth(token) else {
        return Ok(None);
    };
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let cfg_path = std::env::temp_dir().join(format!(
        "streamhub-sl-{}-{nanos}.cfg",
        std::process::id()
    ));
    std::fs::write(&cfg_path, format!("twitch-api-header=Authorization={auth_value}\n"))
        .context("no se pudo escribir la configuración temporal de Streamlink")?;
    Ok(Some(TempFileGuard(cfg_path)))
}

fn streamlink_hls_args(
    auth_cfg: Option<&Path>,
    source: &str,
    quality_spec: &str,
) -> Vec<std::ffi::OsString> {
    let mut args = vec![
        std::ffi::OsString::from("--stream-url"),
        std::ffi::OsString::from("--webbrowser-headless=true"),
    ];
    if let Some(cfg_path) = auth_cfg {
        args.push(std::ffi::OsString::from("--config"));
        args.push(cfg_path.as_os_str().to_os_string());
    }
    args.push(std::ffi::OsString::from(source));
    args.push(std::ffi::OsString::from(quality_spec));
    args
}

fn should_retry_with_auth(err_text: &str) -> bool {
    let lower = err_text.to_lowercase();
    let clearly_offline = lower.contains("no playable streams")
        || lower.contains("not currently live")
        || lower.contains("offline")
        || lower.contains("404");
    if clearly_offline {
        return false;
    }
    lower.contains("unauthorized")
        || lower.contains("authorization")
        || lower.contains("forbidden")
        || lower.contains("403")
        || lower.contains("401")
        || lower.contains("subscriber")
        || lower.contains("restricted")
        || lower.contains("private")
}

/// Resolves the HLS URL in a single anonymous Streamlink invocation using
/// comma-separated quality fallbacks, headless webbrowser mode, and a 20s
/// timeout.
///
/// Tries anonymously first so a third-party Helix OAuth token does not get
/// rejected by Twitch's web GQL and trigger Streamlink's `client-integrity`
/// browser fallback unnecessarily. If playback fails with an auth/restriction
/// error and a token is configured, retries once with a temporary Streamlink
/// config file containing the OAuth header (never exposed on the command line).
pub(crate) fn get_hls_url(
    streamlink: &Path,
    token: &str,
    source: &str,
    qualities: &[&str],
) -> Result<(String, String)> {
    let quality_spec = if qualities.is_empty() {
        "best,worst".to_string()
    } else {
        qualities.join(",")
    };

    match run_streamlink_hls(streamlink, None, source, &quality_spec) {
        Ok(url) => Ok((url, quality_spec)),
        Err(err) => {
            if format_streamlink_auth(token).is_some()
                && should_retry_with_auth(&format!("{err:#}"))
            {
                let cfg_guard = write_streamlink_auth_config(token)?;
                let auth_path = cfg_guard.as_ref().map(TempFileGuard::path);
                let url = run_streamlink_hls(streamlink, auth_path, source, &quality_spec)?;
                return Ok((url, quality_spec));
            }
            Err(err)
        }
    }
}

fn kill_process_tree(child: &mut Child) {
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

fn run_streamlink_hls(
    streamlink: &Path,
    auth_cfg: Option<&Path>,
    source: &str,
    quality_spec: &str,
) -> Result<String> {
    let mut cmd = Command::new(streamlink);
    cmd.args(streamlink_hls_args(auth_cfg, source, quality_spec))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let mut child = cmd.spawn().context("no se pudo ejecutar Streamlink")?;
    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();

    let out_reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut pipe) = stdout_pipe {
            let _ = pipe.read_to_end(&mut buf);
        }
        buf
    });
    let err_reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut pipe) = stderr_pipe {
            let _ = pipe.read_to_end(&mut buf);
        }
        buf
    });

    let deadline = Instant::now() + Duration::from_secs(20);
    let timed_out = loop {
        match child.try_wait() {
            Ok(Some(_)) => break false,
            Ok(None) => {
                if Instant::now() >= deadline {
                    kill_process_tree(&mut child);
                    break true;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(err) => {
                kill_process_tree(&mut child);
                bail!("error esperando a Streamlink: {err}");
            }
        }
    };

    let stdout_bytes = out_reader.join().unwrap_or_default();
    let stderr_bytes = err_reader.join().unwrap_or_default();

    if timed_out {
        bail!("Streamlink tardó demasiado en responder (timeout 20s)");
    }

    let stdout = String::from_utf8_lossy(&stdout_bytes);
    if let Some(url) = stdout.lines().rev().find(|l| l.trim().starts_with("http")) {
        return Ok(url.trim().to_string());
    }
    let stderr = String::from_utf8_lossy(&stderr_bytes);
    let last_error = stderr
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .or_else(|| stdout.lines().rev().find(|l| !l.trim().is_empty()))
        .unwrap_or("sin salida")
        .to_string();
    bail!("Streamlink no devolvió una URL ({last_error})")
}

pub fn stop(stream: &mut RunningStream) {
    kill_process_tree(&mut stream.child);
}

fn strip_matching_quotes(value: &str) -> &str {
    let trimmed = value.trim();
    if trimmed.len() >= 2 {
        let bytes = trimmed.as_bytes();
        let first = bytes[0];
        let last = bytes[bytes.len() - 1];
        if (first == b'"' && last == b'"') || (first == b'\'' && last == b'\'') {
            return trimmed[1..trimmed.len() - 1].trim();
        }
    }
    trimmed
}

fn dir_candidates_for(dir: &Path, tool: &str) -> Vec<PathBuf> {
    match tool {
        "streamlink" => vec![
            dir.join(r"bin\streamlink.exe"),
            dir.join("streamlink.exe"),
        ],
        "mpv" => vec![dir.join("mpv.exe"), dir.join(r"bin\mpv.exe")],
        "vlc" => vec![dir.join("vlc.exe"), dir.join(r"bin\vlc.exe")],
        "ffmpeg" => vec![dir.join(r"bin\ffmpeg.exe"), dir.join("ffmpeg.exe")],
        "chatterino" => vec![dir.join("chatterino.exe")],
        _ => vec![dir.join(format!("{tool}.exe")), dir.join(tool)],
    }
}

pub fn resolve_tool(configured: &str, fallback: &str, hint: &str) -> Result<PathBuf> {
    let configured = strip_matching_quotes(configured);
    if !configured.is_empty() {
        let path = PathBuf::from(configured);
        if path.is_absolute() {
            if path.is_file() {
                return Ok(fix_vlc_wrapper(path));
            }
            if path.is_dir() {
                if let Some(found) = dir_candidates_for(&path, fallback)
                    .into_iter()
                    .find(|p| p.is_file())
                {
                    return Ok(fix_vlc_wrapper(found));
                }
                bail!(
                    "no se encontró el ejecutable de '{fallback}' dentro de '{}': {hint}",
                    path.display()
                );
            }
            bail!("no existe '{}': {hint}", path.display());
        }
    }
    let fallback_exe = format!("{fallback}.exe");
    let is_default_name = configured.is_empty()
        || configured.eq_ignore_ascii_case(fallback)
        || configured.eq_ignore_ascii_case(&fallback_exe);
    // Prefer bundled tools shipped next to `streamhub.exe` (or workspace `deps/`) when using the default tool name.
    if is_default_name {
        if let Some(found) = bundled_location(fallback) {
            return Ok(fix_vlc_wrapper(found));
        }
    }
    if !configured.is_empty() {
        if let Ok(found) = which::which(configured) {
            return Ok(fix_vlc_wrapper(found));
        }
    }
    if let Ok(found) = which::which(fallback) {
        return Ok(fix_vlc_wrapper(found));
    }
    if let Some(found) = common_location(fallback) {
        return Ok(fix_vlc_wrapper(found));
    }
    #[cfg(windows)]
    if let Some(found) = registry_path_location(fallback) {
        return Ok(fix_vlc_wrapper(found));
    }
    bail!("no se encontró '{fallback}': {hint}")
}

fn bundled_location(tool: &str) -> Option<PathBuf> {
    let exe_dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    if let Some(found) = bundled_candidates_in(&exe_dir, tool)
        .into_iter()
        .find(|p| p.is_file())
    {
        return Some(found);
    }
    // Walk up to 3 parent directories so `target/{debug,release}/streamhub.exe` finds workspace `deps/`.
    let mut dir = exe_dir.as_path();
    for _ in 0..3 {
        let Some(parent) = dir.parent() else {
            break;
        };
        if let Some(found) = deps_candidates_in(parent, tool)
            .into_iter()
            .find(|p| p.is_file())
        {
            return Some(found);
        }
        dir = parent;
    }
    None
}

fn bundled_candidates_in(base_dir: &Path, tool: &str) -> Vec<PathBuf> {
    match tool {
        "streamlink" => vec![
            base_dir.join(r"tools\streamlink\bin\streamlink.exe"),
            base_dir.join(r"tools\streamlink\streamlink.exe"),
            base_dir.join(r"streamlink\bin\streamlink.exe"),
            base_dir.join("streamlink.exe"),
        ],
        "mpv" => vec![
            base_dir.join(r"tools\mpv\mpv.exe"),
            base_dir.join(r"mpv\mpv.exe"),
            base_dir.join("mpv.exe"),
        ],
        "ffmpeg" => vec![
            base_dir.join(r"tools\ffmpeg\bin\ffmpeg.exe"),
            base_dir.join(r"tools\ffmpeg\ffmpeg.exe"),
            base_dir.join(r"tools\streamlink\ffmpeg\ffmpeg.exe"),
            base_dir.join("ffmpeg.exe"),
        ],
        _ => Vec::new(),
    }
}

fn deps_candidates_in(base_dir: &Path, tool: &str) -> Vec<PathBuf> {
    match tool {
        "streamlink" => vec![
            base_dir.join(r"deps\streamlink\bin\streamlink.exe"),
            base_dir.join(r"deps\streamlink\streamlink.exe"),
        ],
        "mpv" => vec![
            base_dir.join(r"deps\mpv\mpv.exe"),
            base_dir.join(r"deps\mpv\bin\mpv.exe"),
        ],
        "ffmpeg" => vec![
            base_dir.join(r"deps\streamlink\ffmpeg\ffmpeg.exe"),
            base_dir.join(r"deps\ffmpeg\bin\ffmpeg.exe"),
            base_dir.join(r"deps\ffmpeg\ffmpeg.exe"),
        ],
        _ => Vec::new(),
    }
}

fn fix_vlc_wrapper(path: PathBuf) -> PathBuf {
    if path
        .file_name()
        .and_then(|s| s.to_str())
        .map(|s| s.eq_ignore_ascii_case("vlc.com"))
        .unwrap_or(false)
    {
        let exe = path.with_file_name("vlc.exe");
        if exe.exists() {
            return exe;
        }
    }
    path
}

fn push_python_script_candidates(root: &Path, exe_name: &str, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if name_str.to_ascii_lowercase().starts_with("python") {
            out.push(entry.path().join("Scripts").join(exe_name));
        }
    }
}

fn common_location(tool: &str) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    let cwd = std::env::current_dir().ok();
    let local = std::env::var("LOCALAPPDATA").ok().or_else(|| {
        std::env::var("USERPROFILE")
            .ok()
            .map(|u| format!(r"{u}\AppData\Local"))
    });
    let appdata = std::env::var("APPDATA").ok();
    let userprofile = std::env::var("USERPROFILE").ok();

    if let Some(cwd) = &cwd {
        candidates.extend(deps_candidates_in(cwd, tool));
        if let Some(parent) = cwd.parent() {
            candidates.extend(deps_candidates_in(parent, tool));
        }
    }

    match tool {
        "vlc" => {
            candidates.push(PathBuf::from(r"C:\Program Files\VideoLAN\VLC\vlc.exe"));
            candidates.push(PathBuf::from(r"C:\Program Files (x86)\VideoLAN\VLC\vlc.exe"));
        }
        "mpv" => {
            candidates.push(PathBuf::from(r"C:\Program Files\mpv\mpv.exe"));
            candidates.push(PathBuf::from(r"C:\Program Files (x86)\mpv\mpv.exe"));
            if let Some(local) = &local {
                candidates.push(PathBuf::from(local).join(r"Programs\mpv\mpv.exe"));
                candidates.push(PathBuf::from(local).join(r"Programs\StreamHub\tools\mpv\mpv.exe"));
                candidates.push(PathBuf::from(local).join(r"Microsoft\WinGet\Links\mpv.exe"));
            }
            if let Some(up) = &userprofile {
                candidates.push(PathBuf::from(up).join(r"scoop\shims\mpv.exe"));
            }
        }
        "streamlink" => {
            if let Some(cwd) = &cwd {
                candidates.push(cwd.join(r".venv\Scripts\streamlink.exe"));
                if let Some(parent) = cwd.parent() {
                    candidates.push(parent.join(r".venv\Scripts\streamlink.exe"));
                }
            }
            candidates.push(PathBuf::from(r"C:\Program Files\Streamlink\bin\streamlink.exe"));
            candidates.push(PathBuf::from(r"C:\Program Files (x86)\Streamlink\bin\streamlink.exe"));
            candidates.push(PathBuf::from(r"C:\ProgramData\chocolatey\bin\streamlink.exe"));
            if let Some(local) = &local {
                candidates.push(PathBuf::from(local).join(r"Programs\Streamlink\bin\streamlink.exe"));
                candidates.push(PathBuf::from(local).join(r"Programs\Streamlink\streamlink.exe"));
                candidates.push(
                    PathBuf::from(local).join(r"Programs\StreamHub\tools\streamlink\bin\streamlink.exe"),
                );
                candidates.push(PathBuf::from(local).join(r"Microsoft\WinGet\Links\streamlink.exe"));
                candidates.push(PathBuf::from(local).join(r"Python\bin\streamlink.exe"));
                push_python_script_candidates(
                    &PathBuf::from(local).join(r"Programs\Python"),
                    "streamlink.exe",
                    &mut candidates,
                );
            }
            if let Some(appdata) = &appdata {
                push_python_script_candidates(
                    &PathBuf::from(appdata).join("Python"),
                    "streamlink.exe",
                    &mut candidates,
                );
            }
            if let Some(up) = &userprofile {
                candidates.push(PathBuf::from(up).join(r"scoop\shims\streamlink.exe"));
            }
        }
        "ffmpeg" => {
            if let Some(local) = &local {
                candidates.push(PathBuf::from(local).join(r"Microsoft\WinGet\Links\ffmpeg.exe"));
                candidates.push(PathBuf::from(local).join(r"Programs\Streamlink\ffmpeg\ffmpeg.exe"));
                candidates.push(
                    PathBuf::from(local).join(r"Programs\StreamHub\tools\streamlink\ffmpeg\ffmpeg.exe"),
                );
            }
            if let Some(up) = &userprofile {
                candidates.push(PathBuf::from(up).join(r"scoop\shims\ffmpeg.exe"));
            }
        }
        "chatterino" => {
            candidates.push(PathBuf::from(r"C:\Program Files\Chatterino\chatterino.exe"));
            if let Some(local) = &local {
                candidates.push(PathBuf::from(local).join(r"Programs\Chatterino\chatterino.exe"));
            }
        }
        _ => {}
    }

    candidates.into_iter().find(|p| p.is_file())
}

#[cfg(windows)]
fn read_registry_path(root: windows_sys::Win32::System::Registry::HKEY, subkey: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, KEY_READ, REG_EXPAND_SZ, REG_SZ,
    };

    let subkey_w: Vec<u16> = subkey.encode_utf16().chain(std::iter::once(0)).collect();
    let value_w: Vec<u16> = "Path".encode_utf16().chain(std::iter::once(0)).collect();
    let mut hkey: HKEY = std::ptr::null_mut();
    unsafe {
        if RegOpenKeyExW(root, subkey_w.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
            return None;
        }
        let mut reg_type: u32 = 0;
        let mut size: u32 = 0;
        let query_res = RegQueryValueExW(
            hkey,
            value_w.as_ptr(),
            std::ptr::null(),
            &mut reg_type,
            std::ptr::null_mut(),
            &mut size,
        );
        if query_res != 0 || size == 0 || (reg_type != REG_SZ && reg_type != REG_EXPAND_SZ) {
            RegCloseKey(hkey);
            return None;
        }
        let mut buf: Vec<u16> = vec![0u16; (size as usize).div_ceil(2)];
        let query_res = RegQueryValueExW(
            hkey,
            value_w.as_ptr(),
            std::ptr::null(),
            &mut reg_type,
            buf.as_mut_ptr() as *mut u8,
            &mut size,
        );
        RegCloseKey(hkey);
        if query_res != 0 {
            return None;
        }
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..end]))
    }
}

#[cfg(windows)]
fn expand_env_vars(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '%' {
            let mut name = String::new();
            let mut closed = false;
            for next in chars.by_ref() {
                if next == '%' {
                    closed = true;
                    break;
                }
                name.push(next);
            }
            if closed && !name.is_empty() {
                if let Ok(val) = std::env::var(&name) {
                    out.push_str(&val);
                } else {
                    out.push('%');
                    out.push_str(&name);
                    out.push('%');
                }
            } else {
                out.push('%');
                out.push_str(&name);
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(windows)]
fn registry_path_location(tool: &str) -> Option<PathBuf> {
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

    let sources = [
        read_registry_path(HKEY_CURRENT_USER, "Environment"),
        read_registry_path(
            HKEY_LOCAL_MACHINE,
            r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment",
        ),
    ];

    let exe_name = format!("{tool}.exe");
    let cmd_name = format!("{tool}.cmd");
    let bat_name = format!("{tool}.bat");
    let mut fallback_script: Option<PathBuf> = None;

    for raw in sources.into_iter().flatten() {
        for segment in raw.split(';') {
            let expanded = expand_env_vars(segment);
            let dir_str = strip_matching_quotes(&expanded);
            if dir_str.is_empty() {
                continue;
            }
            let dir = Path::new(dir_str);
            let exe = dir.join(&exe_name);
            if exe.is_file() {
                return Some(exe);
            }
            if fallback_script.is_none() {
                let cmd = dir.join(&cmd_name);
                if cmd.is_file() {
                    fallback_script = Some(cmd);
                } else {
                    let bat = dir.join(&bat_name);
                    if bat.is_file() {
                        fallback_script = Some(bat);
                    }
                }
            }
        }
    }
    fallback_script
}

pub fn read_tail(path: &Path, lines: usize) -> String {
    use std::io::{Read, Seek, SeekFrom};

    let Ok(mut file) = File::open(path) else {
        return String::new();
    };
    let len = file.metadata().map(|m| m.len()).unwrap_or(0);
    // No cargar un log enorme en memoria: leer como máximo los últimos 256 KB.
    let start = len.saturating_sub(256 * 1024);
    if file.seek(SeekFrom::Start(start)).is_err() {
        return String::new();
    }
    let mut buf = Vec::new();
    if file.read_to_end(&mut buf).is_err() {
        return String::new();
    }
    let text = String::from_utf8_lossy(&buf);
    let all: Vec<&str> = text.lines().collect();
    let start = all.len().saturating_sub(lines);
    all[start..].join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_streamlink_auth_normalizes_prefixes() {
        assert_eq!(format_streamlink_auth("abc123"), Some("OAuth abc123".into()));
        assert_eq!(
            format_streamlink_auth("oauth:abc123"),
            Some("OAuth abc123".into())
        );
        assert_eq!(
            format_streamlink_auth("OAuth abc123\r\n"),
            Some("OAuth abc123".into())
        );
        assert_eq!(
            format_streamlink_auth("Bearer abc123"),
            Some("OAuth abc123".into())
        );
        assert_eq!(format_streamlink_auth("   "), None);
    }

    #[test]
    fn bundled_candidates_include_tools_dir() {
        let base = Path::new(r"C:\Apps\StreamHub");
        let sl = bundled_candidates_in(base, "streamlink");
        assert!(sl.contains(&base.join(r"tools\streamlink\bin\streamlink.exe")));
        let mpv = bundled_candidates_in(base, "mpv");
        assert!(mpv.contains(&base.join(r"tools\mpv\mpv.exe")));
    }

    #[test]
    fn resolve_tool_strips_quotes_and_handles_directory() {
        let dir = std::env::temp_dir().join(format!(
            "streamhub-resolve-test-{}",
            std::process::id()
        ));
        let bin = dir.join("bin");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&bin).unwrap();
        let exe = bin.join("streamlink.exe");
        std::fs::write(&exe, b"stub").unwrap();

        let quoted_dir = format!("\"{}\"", dir.display());
        let resolved_dir = resolve_tool(&quoted_dir, "streamlink", "hint").unwrap();
        assert_eq!(resolved_dir, exe);

        let quoted_file = format!("'{}'", exe.display());
        let resolved_file = resolve_tool(&quoted_file, "streamlink", "hint").unwrap();
        assert_eq!(resolved_file, exe);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn resolve_tool_accepts_default_exe_name() {
        let resolved = resolve_tool("streamlink.exe", "streamlink", "hint");
        if deps_candidates_in(Path::new("."), "streamlink")
            .iter()
            .any(|p| p.is_file())
            || deps_candidates_in(Path::new(".."), "streamlink")
                .iter()
                .any(|p| p.is_file())
        {
            assert!(resolved.is_ok(), "expected bundled streamlink to resolve: {resolved:?}");
        }
    }

    #[test]
    fn streamlink_hls_args_uses_headless_and_optional_config() {
        let to_strings = |args: Vec<std::ffi::OsString>| -> Vec<String> {
            args.into_iter()
                .map(|s| s.to_string_lossy().into_owned())
                .collect()
        };

        let anon = to_strings(streamlink_hls_args(None, "twitch.tv/demo", "best,worst"));
        assert_eq!(
            anon,
            vec![
                "--stream-url",
                "--webbrowser-headless=true",
                "twitch.tv/demo",
                "best,worst",
            ]
        );

        let authed = to_strings(streamlink_hls_args(
            Some(Path::new("auth.cfg")),
            "twitch.tv/demo",
            "720p,worst",
        ));
        assert_eq!(
            authed,
            vec![
                "--stream-url",
                "--webbrowser-headless=true",
                "--config",
                "auth.cfg",
                "twitch.tv/demo",
                "720p,worst",
            ]
        );
    }

    #[test]
    fn should_retry_with_auth_distinguishes_offline_from_restricted() {
        assert!(!should_retry_with_auth("error: No playable streams found on this URL"));
        assert!(!should_retry_with_auth("Channel is not currently live"));
        assert!(!should_retry_with_auth("Stream is offline"));
        assert!(!should_retry_with_auth("404 Not Found"));
        assert!(!should_retry_with_auth("404 unauthorized"));

        assert!(should_retry_with_auth("error: Unauthorized"));
        assert!(should_retry_with_auth("Authorization required"));
        assert!(should_retry_with_auth("403 Forbidden"));
        assert!(should_retry_with_auth("HTTP 401"));
        assert!(should_retry_with_auth("This VOD is subscriber-only"));
        assert!(should_retry_with_auth("Stream is restricted"));
        assert!(should_retry_with_auth("Private video"));
    }
}
