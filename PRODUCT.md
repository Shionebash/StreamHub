# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users
Windows PC viewers, gamers, and multistream power users who keep Twitch streams open for hours alongside games or work and refuse browser/Electron RAM overhead. They watch live streams, monitor multiple channels at once, chat with 7TV/BTTV/FFZ emotes, browse followed/explore categories and VODs/clips, and collect channel points passively.

## Product Purpose
Provide a single, lightweight native Windows Twitch client that gives equal first-class weight to four core workflows:
1. Watching an embedded `libmpv` stream alongside live multi-channel IRCv3 chat.
2. Launching and managing multi-window external `mpv`/`VLC` streams and grid layouts from a queue.
3. Browsing `Seguidos`, `Explorar` (paginated categories and live streams), and `Canal` (profile, VODs, Clips, Downloads).
4. Automatically mining channel points and drops in the background.

## Positioning
Zero-browser, zero-WebView, zero-Python native Rust + egui + libmpv Windows client that unifies embedded playback, external multistream grids, native IRCv3 chat with 7TV/BTTV/FFZ emotes and per-channel disk cache, channel points mining, and VOD/Clip downloading in a single local executable.

## Operating Context
- Single-monitor or dual-monitor Windows desktop usage (default viewport 1100x720, minimum 820x520, plus fullscreen video mode).
- Frequent, rapid channel switching via `Ctrl+K` quick search, `Cola rápida`, and global media shortcuts (`Space`, `M`, `ArrowUp`, `ArrowDown`, `F`, `Esc`).
- Long unattended sessions with channel-points mining, external players, and collapsible live chat open side-by-side.

## Capabilities and Constraints
- **Actual runtime**: Native Windows desktop executable built with **Tauri v2 + WebView2 + Svelte 5 + Rust + native Win32 child `HWND` `libmpv2` (D3D11/auto)**, `lucide-svelte` crisp SVG icons, Windows Credential Manager for OAuth tokens, and custom `sh-emote://` disk-cached emote protocol.
- **Core surfaces**:
  - `Reproductor`: embedded `libmpv` 16:9 stage, play/pause, mute/volume, quality switcher, audio-only mode, VOD seek bar, stream info strip, `Cola rápida`, fullscreen mode.
  - `Cola`: `Reproducir cola`, `Cuadrícula` multistream launch, channel points mining status box, List/Grid view toggle, audio-only and play/stop per channel.
  - `Seguidos`: filterable list (`Todos`, `En vivo`, `★ Favoritos`, `Sin emisión`).
  - `Explorar`: top categories grid and paginated live streams (`1 2 3 ...` Helix cursor pagination).
  - `Canal`: streamer profile header, sub-tabs for `VODs`, `Clips`, and `Descargas` with progress tracking.
  - `Ajustes`: Twitch API credentials, player/renderer backend (`libmpv glow`, `mpv`, `VLC`, `wgpu`), themes & `CustomColors` overrides, emote cache management, and GitHub Releases auto-updater.
  - Collapsible right `Chat` panel: multi-channel tabs, `Chat` / `Eventos` / `Stats` views, badges, 7TV/BTTV/FFZ emote picker, autocomplete, command hints, and channel points/rewards popup.
  - Overlays: `Ctrl+K` quick search palette, `Logs` window, toast notifications.
- **Redesign freedom (user-confirmed)**: Complete freedom over navigation model and layout structure (left rail, dock, top bar, split panes, etc.) and complete freedom to replace or redesign the legacy visual world and presets while keeping all functional workflows intact.
- **Technical UI constraints (egui)**: Every proposed component must be buildable natively in `egui` using `Painter` primitives (rects, strokes, corner radii, meshes), Windows system or bundled TrueType fonts (`C:\Windows\Fonts\`), `iconflow` Lucide icons, and `ctx.animate_*` transitions. Avoid CSS `backdrop-filter` glassmorphism, heavy blurs, or shader effects that conflict with `glow`/`libmpv` performance.

## Brand Commitments
- Name: `StreamHub`.
- Existing UI copy is in Spanish (`Reproductor`, `Cola`, `Seguidos`, `Explorar`, `Canal`, `Ajustes`, `Chat en vivo`).
- Existing logo asset at `assets/logo.png` and `assets/logo.ico` is available, though its framing and integration may be reconsidered during the redesign.

## Evidence on Hand
- Verified Rust source in `src/` (`src/app.rs`, `src/app/chat_ui.rs`, `src/app/channel_ui.rs`, `src/theme.rs`, `src/icons.rs`, `src/anim.rs`, `src/config.rs`).
- Project metadata and documentation in `Cargo.toml` and `README.md`.
- Brand icon assets in `assets/logo.png` and `assets/logo.ico`.
- No fabricated user counts, RAM benchmark claims, testimonials, or commercial pricing exist; preview data must be clearly labeled synthetic.

## Product Principles
1. Immediate command over live state: what is live, what is playing, where audio is routed, and what is mining should be legible within one second.
2. Native speed and low visual noise: every pixel earns its place with zero web-bloat chrome.
3. All four core workflows (embedded player, external multistream/grid, live chat + points, and browse/VODs) are first-class citizens, never buried.
4. Rapid keyboard and switching fluency (`Ctrl+K`, media keys, instant queue switching).
