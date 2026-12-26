//! Native embedded stream player for Windows using a Win32 child `HWND` and `libmpv2`.
//!
//! Creates a hidden `WS_CHILD | WS_CLIPSIBLINGS` window parented to Tauri's main window
//! and attaches `libmpv` directly via `wid` (D3D11 GPU output with `hwdec=auto-safe`).
//! Only one embedded player should be active at a time to keep memory usage low.

use crate::{config::Config, player};
use libmpv2::{events::Event, mpv_end_file_reason, Mpv};
use serde::Serialize;
use std::sync::{Arc, Mutex};
#[cfg(windows)]
use std::sync::mpsc;
#[cfg(windows)]
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};

/// Quality options supported by the embedded player (first entry is Auto).
pub const QUALITIES: [&str; 7] = [
    "best", "1080p60", "720p60", "720p", "480p", "360p", "worst",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Idle,
    Resolving,
    Loading,
    Playing,
    Buffering,
    Paused,
    Ended,
    Error,
}

impl Phase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Idle => "Inactivo",
            Self::Resolving => "Resolviendo stream...",
            Self::Loading => "Cargando vídeo...",
            Self::Playing => "En directo",
            Self::Buffering => "Almacenando en búfer...",
            Self::Paused => "En pausa",
            Self::Ended => "El canal está sin emisión",
            Self::Error => "Error de reproducción",
        }
    }

    pub fn is_active(self) -> bool {
        matches!(self, Self::Playing | Self::Buffering)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerSnapshot {
    pub active: bool,
    pub channel: String,
    pub title: Option<String>,
    pub is_vod: bool,
    pub phase: Phase,
    pub phase_label: String,
    pub quality: String,
    pub audio_only: bool,
    pub volume: i64,
    pub muted: bool,
    pub paused: bool,
    pub time_pos: f64,
    pub duration: f64,
    pub started_at_ms: Option<u64>,
    pub error: Option<String>,
}

impl PlayerSnapshot {
    pub fn idle(volume: i64, muted: bool, quality: &str) -> Self {
        Self {
            active: false,
            channel: String::new(),
            title: None,
            is_vod: false,
            phase: Phase::Idle,
            phase_label: Phase::Idle.label().to_string(),
            quality: quality.to_string(),
            audio_only: false,
            volume: volume.clamp(0, 100),
            muted,
            paused: false,
            time_pos: 0.0,
            duration: 0.0,
            started_at_ms: None,
            error: None,
        }
    }
}

#[cfg(windows)]
enum Resolved {
    Url { gen: u64, url: String },
    Offline { gen: u64 },
    Err { gen: u64, msg: String },
}

#[cfg_attr(not(windows), allow(dead_code))]
struct Inner {
    app: AppHandle,
    mpv: Option<Mpv>,
    child_hwnd: isize,
    closed: bool,
    channel: String,
    source: String,
    title: Option<String>,
    is_vod: bool,
    phase: Phase,
    error: Option<String>,
    quality: String,
    token: String,
    streamlink: String,
    audio_only: bool,
    volume: i64,
    muted: bool,
    paused: bool,
    time_pos: f64,
    duration: f64,
    started_at_ms: Option<u64>,
    #[cfg(windows)]
    rx: Option<mpsc::Receiver<Resolved>>,
    resolve_gen: u64,
    last_bounds: Option<(i32, i32, i32, i32, bool)>,
}

impl Inner {
    fn snapshot(&self) -> PlayerSnapshot {
        let phase_label = if self.phase == Phase::Error {
            self.error
                .clone()
                .unwrap_or_else(|| Phase::Error.label().to_string())
        } else {
            self.phase.label().to_string()
        };

        PlayerSnapshot {
            active: !self.closed && self.phase != Phase::Idle,
            channel: self.channel.clone(),
            title: self.title.clone(),
            is_vod: self.is_vod,
            phase: self.phase,
            phase_label,
            quality: self.quality.clone(),
            audio_only: self.audio_only,
            volume: self.volume,
            muted: self.muted,
            paused: self.paused,
            time_pos: self.time_pos,
            duration: self.duration,
            started_at_ms: self.started_at_ms,
            error: if self.phase == Phase::Error {
                self.error.clone()
            } else {
                None
            },
        }
    }
}

#[derive(Clone)]
pub struct EmbeddedWinPlayer(Arc<Mutex<Inner>>);

impl EmbeddedWinPlayer {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        app: &AppHandle,
        cfg: &Config,
        token: &str,
        channel: &str,
        source: &str,
        title: Option<String>,
        is_vod: bool,
        audio_only: bool,
    ) -> Result<Self, String> {
        #[cfg(not(windows))]
        {
            let _ = (app, cfg, token, channel, source, title, is_vod, audio_only);
            return Err("El reproductor integrado nativo solo está disponible en Windows".to_string());
        }

        #[cfg(windows)]
        {
            let child_hwnd = win32::create_child_hwnd(app)?;
            let initial_volume = cfg.embedded_volume.clamp(0, 100);
            let initial_muted = cfg.embedded_muted;

            let initial_hwdec = if cfg.hwaccel { "auto-safe" } else { "no" };

            let mpv_res = Mpv::with_initializer(|init| {
                init.set_property("wid", child_hwnd as i64)?;
                init.set_property("vo", "gpu,direct3d")?;
                // Auto lets mpv try D3D11 first and fall back to OpenGL/ANGLE if a driver fails.
                if let Err(err) = init.set_property("gpu-api", "auto") {
                    eprintln!("[embedded_win] gpu-api=auto no disponible, usando default: {err}");
                }
                init.set_property("hwdec", initial_hwdec)?;
                init.set_property("osc", false)?;
                init.set_property("input-default-bindings", false)?;
                init.set_property("input-vo-keyboard", false)?;
                init.set_property("osd-level", 0)?;
                init.set_property("ytdl", false)?;
                init.set_property("audio-display", "no")?;
                init.set_property("keep-open", "no")?;
                init.set_property("user-agent", player::BROWSER_USER_AGENT)?;
                init.set_property("referrer", "https://www.twitch.tv/")?;
                init.set_property("http-header-fields", "Origin: https://www.twitch.tv")?;
                init.set_property("demuxer-max-bytes", "32MiB")?;
                init.set_property("demuxer-max-back-bytes", "8MiB")?;
                init.set_property("cache-secs", 10.0)?;
                init.set_property("volume", initial_volume)?;
                init.set_property("mute", initial_muted)?;
                init.set_property("pause", false)?;
                Ok(())
            });

            let mpv = match mpv_res {
                Ok(mpv) => mpv,
                Err(err) => {
                    win32::destroy_child_hwnd(app, child_hwnd);
                    return Err(format!("no se pudo crear libmpv: {err}"));
                }
            };

            if audio_only {
                let _ = mpv.set_property("vid", "no");
            }

            let inner = Inner {
                app: app.clone(),
                mpv: Some(mpv),
                child_hwnd,
                closed: false,
                channel: channel.to_string(),
                source: source.to_string(),
                title,
                is_vod,
                phase: Phase::Resolving,
                error: None,
                quality: cfg.quality.clone(),
                token: token.to_string(),
                streamlink: cfg.streamlink.clone(),
                audio_only,
                volume: initial_volume,
                muted: initial_muted,
                paused: false,
                time_pos: 0.0,
                duration: 0.0,
                started_at_ms: None,
                rx: None,
                resolve_gen: 0,
                last_bounds: None,
            };

            let player = Self(Arc::new(Mutex::new(inner)));
            player.resolve();
            spawn_monitor(Arc::clone(&player.0), app.clone());
            Ok(player)
        }
    }

    pub fn snapshot(&self) -> PlayerSnapshot {
        self.lock_inner().snapshot()
    }

    pub fn set_bounds(&self, app: &AppHandle, x: i32, y: i32, w: i32, h: i32, visible: bool) {
        let effective_visible = visible && w > 0 && h > 0;
        let hwnd = {
            let mut inner = self.lock_inner();
            if inner.closed || inner.child_hwnd == 0 {
                return;
            }
            let next = (x, y, w, h, effective_visible);
            if inner.last_bounds == Some(next) {
                return;
            }
            inner.last_bounds = Some(next);
            inner.child_hwnd
        };

        #[cfg(windows)]
        {
            let shared = Arc::clone(&self.0);
            let _ = app.run_on_main_thread(move || {
                let latest = {
                    let inner = lock_mutex(&shared);
                    if inner.closed || inner.child_hwnd != hwnd || hwnd == 0 {
                        return;
                    }
                    inner.last_bounds
                };
                if let Some((lx, ly, lw, lh, lv)) = latest {
                    win32::apply_bounds(hwnd, lx, ly, lw, lh, lv);
                }
            });
        }
        #[cfg(not(windows))]
        {
            let _ = (app, hwnd);
        }
    }

    pub fn toggle_pause(&self) {
        let (app, snap) = {
            let mut inner = self.lock_inner();
            if inner.closed {
                return;
            }
            inner.paused = !inner.paused;
            let paused = inner.paused;
            if let Some(mpv) = inner.mpv.as_ref() {
                let _ = mpv.set_property("pause", paused);
            }
            if paused && matches!(inner.phase, Phase::Playing | Phase::Buffering) {
                inner.phase = Phase::Paused;
            } else if !paused && inner.phase == Phase::Paused {
                inner.phase = Phase::Playing;
            }
            (inner.app.clone(), inner.snapshot())
        };
        emit_snapshot(&app, snap);
    }

    pub fn set_paused(&self, paused: bool) {
        let (app, snap) = {
            let mut inner = self.lock_inner();
            if inner.closed {
                return;
            }
            inner.paused = paused;
            if let Some(mpv) = inner.mpv.as_ref() {
                let _ = mpv.set_property("pause", paused);
            }
            if paused && matches!(inner.phase, Phase::Playing | Phase::Buffering) {
                inner.phase = Phase::Paused;
            } else if !paused && inner.phase == Phase::Paused {
                inner.phase = Phase::Playing;
            }
            (inner.app.clone(), inner.snapshot())
        };
        emit_snapshot(&app, snap);
    }

    pub fn toggle_mute(&self) {
        let (app, snap) = {
            let mut inner = self.lock_inner();
            if inner.closed {
                return;
            }
            inner.muted = !inner.muted;
            let muted = inner.muted;
            if let Some(mpv) = inner.mpv.as_ref() {
                let _ = mpv.set_property("mute", muted);
            }
            (inner.app.clone(), inner.snapshot())
        };
        emit_snapshot(&app, snap);
    }

    pub fn set_volume(&self, volume: i64) {
        let (app, snap) = {
            let mut inner = self.lock_inner();
            if inner.closed {
                return;
            }
            let clamped = volume.clamp(0, 100);
            inner.volume = clamped;
            inner.muted = false;
            if let Some(mpv) = inner.mpv.as_ref() {
                let _ = mpv.set_property("volume", clamped);
                let _ = mpv.set_property("mute", false);
            }
            (inner.app.clone(), inner.snapshot())
        };
        emit_snapshot(&app, snap);
    }

    pub fn set_quality(&self, quality: &str) {
        let changed = {
            let mut inner = self.lock_inner();
            if inner.closed || inner.quality == quality {
                return;
            }
            inner.quality = quality.to_string();
            true
        };
        if changed {
            self.resolve();
        }
    }

    pub fn set_audio_only(&self, audio_only: bool) {
        let changed = {
            let mut inner = self.lock_inner();
            if inner.closed || inner.audio_only == audio_only {
                return;
            }
            inner.audio_only = audio_only;
            if let Some(mpv) = inner.mpv.as_ref() {
                let _ = mpv.set_property("vid", if audio_only { "no" } else { "auto" });
            }
            true
        };
        if changed {
            self.resolve();
        }
    }

    pub fn seek(&self, seconds: f64) {
        if !seconds.is_finite() {
            return;
        }
        let clamped = seconds.max(0.0);
        let (app, snap) = {
            let mut inner = self.lock_inner();
            if inner.closed {
                return;
            }
            inner.time_pos = clamped;
            let target = format!("{clamped:.1}");
            if let Some(mpv) = inner.mpv.as_ref() {
                let _ = mpv.command("seek", &[&target, "absolute"]);
            }
            (inner.app.clone(), inner.snapshot())
        };
        emit_snapshot(&app, snap);
    }

    pub fn channel(&self) -> String {
        self.lock_inner().channel.clone()
    }

    pub fn is_vod(&self) -> bool {
        self.lock_inner().is_vod
    }

    pub fn source(&self) -> String {
        self.lock_inner().source.clone()
    }

    pub fn quality(&self) -> String {
        self.lock_inner().quality.clone()
    }

    pub fn audio_only(&self) -> bool {
        self.lock_inner().audio_only
    }

    pub fn shutdown(&self, app: &AppHandle) {
        let (mpv, hwnd) = {
            let mut inner = self.lock_inner();
            if inner.closed {
                return;
            }
            inner.closed = true;
            #[cfg(windows)]
            {
                inner.rx = None;
            }
            let hwnd = inner.child_hwnd;
            inner.child_hwnd = 0;
            (inner.mpv.take(), hwnd)
        };

        // Drop libmpv first so the D3D11 swapchain releases the child HWND before destruction.
        drop(mpv);

        #[cfg(windows)]
        if hwnd != 0 {
            win32::destroy_child_hwnd(app, hwnd);
        }
        #[cfg(not(windows))]
        let _ = (app, hwnd);
    }

    fn resolve(&self) {
        #[cfg(not(windows))]
        {
            let _ = self;
        }
        #[cfg(windows)]
        {
            let (app, snap) = {
                let mut inner = self.lock_inner();
                if inner.closed {
                    return;
                }
                inner.resolve_gen = inner.resolve_gen.wrapping_add(1);
                let gen = inner.resolve_gen;
                inner.phase = Phase::Resolving;
                inner.error = None;
                inner.started_at_ms = None;
                if inner.is_vod {
                    inner.time_pos = 0.0;
                    inner.duration = 0.0;
                }
                let token = inner.token.clone();
                let streamlink = inner.streamlink.clone();
                let source = inner.source.clone();
                let quality = inner.quality.clone();
                let audio_only = inner.audio_only;
                inner.rx = Some(spawn_resolver(
                    gen, token, streamlink, source, quality, audio_only,
                ));
                (inner.app.clone(), inner.snapshot())
            };
            emit_snapshot(&app, snap);
        }
    }

    fn lock_inner(&self) -> std::sync::MutexGuard<'_, Inner> {
        lock_mutex(&self.0)
    }
}

fn lock_mutex<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(windows)]
fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn emit_snapshot(app: &AppHandle, snap: PlayerSnapshot) {
    let _ = app.emit("player://snapshot", snap);
}

#[cfg(windows)]
fn state_changed(prev: &PlayerSnapshot, next: &PlayerSnapshot) -> bool {
    prev.active != next.active
        || prev.channel != next.channel
        || prev.title != next.title
        || prev.is_vod != next.is_vod
        || prev.phase != next.phase
        || prev.phase_label != next.phase_label
        || prev.quality != next.quality
        || prev.audio_only != next.audio_only
        || prev.volume != next.volume
        || prev.muted != next.muted
        || prev.paused != next.paused
        || prev.duration != next.duration
        || prev.started_at_ms != next.started_at_ms
        || prev.error != next.error
        || (!next.is_vod && prev.time_pos != next.time_pos)
}

#[cfg(windows)]
fn spawn_resolver(
    gen: u64,
    token: String,
    streamlink: String,
    source: String,
    quality: String,
    audio_only: bool,
) -> mpsc::Receiver<Resolved> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let result = (|| {
            let streamlink = match player::resolve_tool(
                &streamlink,
                "streamlink",
                "instala Streamlink o configura su ruta",
            ) {
                Ok(path) => path,
                Err(err) => {
                    return Resolved::Err {
                        gen,
                        msg: format!("{err:#}"),
                    };
                }
            };
            let qualities: Vec<String> = if audio_only {
                vec!["audio_only".to_string(), "worst".to_string()]
            } else {
                let mut list = vec![quality.clone()];
                for fallback in QUALITIES {
                    if !list.iter().any(|value| value == fallback) {
                        list.push(fallback.to_string());
                    }
                }
                list
            };
            let refs: Vec<&str> = qualities.iter().map(|value| value.as_str()).collect();
            match player::get_hls_url(&streamlink, &token, &source, &refs) {
                Ok((url, _)) => Resolved::Url { gen, url },
                Err(err) => {
                    let text = format!("{err:#}");
                    let lower = text.to_lowercase();
                    if lower.contains("offline")
                        || lower.contains("no playable streams")
                        || lower.contains("not currently live")
                        || lower.contains("404")
                    {
                        Resolved::Offline { gen }
                    } else {
                        Resolved::Err { gen, msg: text }
                    }
                }
            }
        })();
        let _ = tx.send(result);
    });
    rx
}

#[cfg(windows)]
fn spawn_monitor(shared: Arc<Mutex<Inner>>, app: AppHandle) {
    std::thread::spawn(move || {
        let mut last_emitted: Option<PlayerSnapshot> = None;
        let mut last_vod_emit = Instant::now();

        loop {
            let snap = {
                let mut inner = lock_mutex(&shared);
                if inner.closed {
                    break;
                }

                // Check resolver channel result.
                if let Some(rx) = inner.rx.as_ref() {
                    if let Ok(result) = rx.try_recv() {
                        inner.rx = None;
                        match result {
                            Resolved::Url { gen, url } if gen == inner.resolve_gen => {
                                inner.phase = Phase::Loading;
                                inner.error = None;
                                inner.paused = false;
                                if let Some(mpv) = inner.mpv.as_ref() {
                                    let _ = mpv.set_property("pause", false);
                                    let _ = mpv.command("loadfile", &[&url, "replace"]);
                                }
                            }
                            Resolved::Offline { gen } if gen == inner.resolve_gen => {
                                inner.phase = Phase::Ended;
                                inner.error = None;
                            }
                            Resolved::Err { gen, msg } if gen == inner.resolve_gen => {
                                inner.phase = Phase::Error;
                                inner.error = Some(msg);
                            }
                            _ => {}
                        }
                    }
                }

                // Drain pending libmpv events.
                if let Some(mpv) = inner.mpv.take() {
                    let mut next_phase = inner.phase;
                    let mut next_error = inner.error.clone();
                    let mut next_started = inner.started_at_ms;
                    let paused_flag = inner.paused;

                    while let Some(event) = mpv.wait_event(0.0) {
                        match event {
                            Ok(Event::FileLoaded) => {
                                next_phase = if paused_flag {
                                    Phase::Paused
                                } else {
                                    Phase::Playing
                                };
                                next_error = None;
                                if next_started.is_none() {
                                    next_started = Some(now_ms());
                                }
                            }
                            Ok(Event::PlaybackRestart) => {
                                if !matches!(next_phase, Phase::Error | Phase::Ended) {
                                    next_phase = if paused_flag {
                                        Phase::Paused
                                    } else {
                                        Phase::Playing
                                    };
                                    next_error = None;
                                    if next_started.is_none() {
                                        next_started = Some(now_ms());
                                    }
                                }
                            }
                            Ok(Event::EndFile(reason)) => {
                                if matches!(
                                    next_phase,
                                    Phase::Loading
                                        | Phase::Playing
                                        | Phase::Buffering
                                        | Phase::Paused
                                ) {
                                    if reason == mpv_end_file_reason::Eof {
                                        next_phase = Phase::Ended;
                                        next_error = None;
                                    } else {
                                        next_phase = Phase::Error;
                                        next_error = Some("El stream terminó o se cortó".to_string());
                                    }
                                }
                            }
                            Ok(Event::Shutdown) => {
                                next_phase = Phase::Error;
                                next_error = Some("libmpv se cerró".to_string());
                            }
                            Ok(_) => {}
                            Err(err) => {
                                next_phase = Phase::Error;
                                next_error = Some(format!("Error de libmpv: {err}"));
                            }
                        }
                    }

                    // Sync live playback properties.
                    if matches!(next_phase, Phase::Playing | Phase::Buffering | Phase::Paused) {
                        if let Ok(paused) = mpv.get_property::<bool>("pause") {
                            inner.paused = paused;
                        }
                        if let Ok(muted) = mpv.get_property::<bool>("mute") {
                            inner.muted = muted;
                        }
                        if inner.paused {
                            next_phase = Phase::Paused;
                        } else {
                            let buffering: bool =
                                mpv.get_property("paused-for-cache").unwrap_or(false);
                            next_phase = if buffering {
                                Phase::Buffering
                            } else {
                                Phase::Playing
                            };
                        }
                        if inner.is_vod {
                            if let Ok(pos) = mpv.get_property::<f64>("time-pos") {
                                inner.time_pos = pos.max(0.0);
                            }
                            if let Ok(dur) = mpv.get_property::<f64>("duration") {
                                inner.duration = dur.max(0.0);
                            }
                        }
                    }

                    inner.phase = next_phase;
                    inner.error = next_error;
                    inner.started_at_ms = next_started;
                    inner.mpv = Some(mpv);
                }

                inner.snapshot()
            };

            let changed = last_emitted
                .as_ref()
                .map(|prev| state_changed(prev, &snap))
                .unwrap_or(true);
            let vod_tick = snap.is_vod
                && snap.phase == Phase::Playing
                && last_vod_emit.elapsed() >= Duration::from_millis(250);

            if changed || vod_tick {
                emit_snapshot(&app, snap.clone());
                last_emitted = Some(snap);
                last_vod_emit = Instant::now();
            }

            std::thread::sleep(Duration::from_millis(120));
        }
    });
}

#[cfg(windows)]
mod win32 {
    use std::sync::{mpsc, Once};
    use std::time::Duration;
    use tauri::{AppHandle, Manager};
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{GetStockObject, BLACK_BRUSH};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, SetWindowPos, ShowWindow,
        CS_OWNDC, HWND_TOP, SWP_HIDEWINDOW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
        SWP_SHOWWINDOW, SW_HIDE, WNDCLASSW, WS_CHILD, WS_CLIPSIBLINGS,
    };

    static REGISTER_CLASS: Once = Once::new();

    fn class_name_wide() -> Vec<u16> {
        "StreamHubMpvHost\0".encode_utf16().collect()
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    pub fn create_child_hwnd(app: &AppHandle) -> Result<isize, String> {
        let parent_window = app
            .get_webview_window("main")
            .ok_or_else(|| "no se encontró la ventana principal".to_string())?;
        let parent_hwnd = parent_window
            .hwnd()
            .map_err(|err| format!("no se pudo obtener el HWND principal: {err}"))?
            .0 as isize;

        let (tx, rx) = mpsc::channel();
        app.run_on_main_thread(move || {
            let class = class_name_wide();
            let result = unsafe {
                let hinstance = GetModuleHandleW(std::ptr::null());
                REGISTER_CLASS.call_once(|| {
                    let wc = WNDCLASSW {
                        style: CS_OWNDC,
                        lpfnWndProc: Some(wnd_proc),
                        cbClsExtra: 0,
                        cbWndExtra: 0,
                        hInstance: hinstance,
                        hIcon: std::ptr::null_mut(),
                        hCursor: std::ptr::null_mut(),
                        hbrBackground: GetStockObject(BLACK_BRUSH) as _,
                        lpszMenuName: std::ptr::null(),
                        lpszClassName: class.as_ptr(),
                    };
                    let _ = RegisterClassW(&wc);
                });

                let hwnd = CreateWindowExW(
                    0,
                    class.as_ptr(),
                    std::ptr::null(),
                    WS_CHILD | WS_CLIPSIBLINGS,
                    0,
                    0,
                    1,
                    1,
                    parent_hwnd as HWND,
                    std::ptr::null_mut(),
                    hinstance,
                    std::ptr::null(),
                );
                if hwnd.is_null() {
                    Err("CreateWindowExW devolvió NULL para el contenedor de libmpv".to_string())
                } else {
                    ShowWindow(hwnd, SW_HIDE);
                    Ok(hwnd as isize)
                }
            };
            let _ = tx.send(result);
        })
        .map_err(|err| format!("no se pudo ejecutar en el hilo principal: {err}"))?;

        rx.recv_timeout(Duration::from_secs(5))
            .map_err(|err| format!("timeout creando la ventana nativa de vídeo: {err}"))?
    }

    pub fn apply_bounds(hwnd: isize, x: i32, y: i32, w: i32, h: i32, visible: bool) {
        if hwnd == 0 {
            return;
        }
        unsafe {
            let hwnd = hwnd as HWND;
            if visible {
                SetWindowPos(
                    hwnd,
                    HWND_TOP,
                    x,
                    y,
                    w.max(1),
                    h.max(1),
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            } else {
                SetWindowPos(
                    hwnd,
                    std::ptr::null_mut(),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOACTIVATE | SWP_HIDEWINDOW | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
                );
            }
        }
    }

    pub fn destroy_child_hwnd(app: &AppHandle, hwnd: isize) {
        if hwnd == 0 {
            return;
        }
        let _ = app.run_on_main_thread(move || unsafe {
            let _ = DestroyWindow(hwnd as HWND);
        });
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn libmpv_accepts_fallback_vo_and_hwdec_options() {
        for hwdec in ["auto-safe", "no"] {
            let mpv = Mpv::with_initializer(|init| {
                init.set_property("vo", "gpu,direct3d")?;
                init.set_property("gpu-api", "auto")?;
                init.set_property("hwdec", hwdec)?;
                init.set_property("osc", false)?;
                init.set_property("ytdl", false)?;
                Ok(())
            })
            .expect("libmpv should initialize with fallback vo/gpu-api/hwdec options");

            let vo: String = mpv.get_property("vo").expect("vo property readable");
            assert!(
                vo.contains("gpu") && vo.contains("direct3d"),
                "unexpected vo list: {vo}"
            );
            let actual_hwdec: String = mpv.get_property("hwdec").expect("hwdec property readable");
            assert_eq!(actual_hwdec, hwdec);
        }
    }
}
