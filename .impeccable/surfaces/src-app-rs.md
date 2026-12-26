---
version: 1
slug: "src-app-rs"
primary_target: "src/app.rs"
related_targets: ["src/theme.rs","src/icons.rs","src/app/chat_ui.rs","src/app/channel_ui.rs"]
---

# Surface Brief: StreamHub Main Desktop Shell

- **Scope**: `src/app.rs`, `src/theme.rs`, `src/icons.rs`, `src/app/chat_ui.rs`, `src/app/channel_ui.rs`
- **Mode**: Operate
- **Audience**: Desktop Twitch multistream viewers running StreamHub on Windows (low-RAM native client)
- **Job**: Monitor live channels, switch embedded `libmpv` playback with synced chat in one click, launch external `mpv`/`VLC` multistream grids, browse Followed/Explore/Channel VODs & Clips, and track channel-points mining
- **Constraints**: Rust + egui 0.37 / eframe (`glow` OpenGL required for embedded `libmpv`), backward-compatible `config.json` serde deserialization, Spanish UI strings preserved, zero drop shadows, 1px hairline structure, Segoe UI + Cascadia Mono tabular numerals

## Direction contract

- **THESIS:** StreamHub owns a Japanese late-night broadcast timetable desk (committed cobalt-slate program rail + architectural 1px hairlines + tabular live tally) and refuses generic dark-purple/pastel floating-pill streaming dashboards.
- **OWN-WORLD:** Deep cobalt-slate navigation rail (`#101B2E` dark / `#142038` light) anchored beside quiet slate-ink (`#0C1018`) or warm archival paper (`#F4F2EC`), electric cobalt selection (`#3B82F6` / `#1D4ED8`), signal vermilion (`#E8452C` / `#C8321C`) reserved strictly for LIVE tally, zero drop shadows, 1px hairline structure, Segoe UI + Cascadia Mono tabular numerals.
- **STORY:** Users see live channels ordered by audience density in the left rail immediately, switch embedded streams in one click, manage multistream queues/grids, browse Followed/Explore/Channel VODs & Clips, and monitor channel-points mining without losing playback or chat.
- **FIRST VIEWPORT:** Full-height committed cobalt-slate left rail (`218px`, collapsible to `56px`) with primary nav and "En antena" live program tally + proportional audience density micro-bars; slim `44px` contextual top bar (`Ctrl+K`, theme toggle, chat toggle); flush central stage and flush resizable right chat pane.
- **FORM:** Broadcast Timetable, ordered-list position #1 (Pick), `seed:55f11124d68301ad`.
- **FINISH:** "unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance"
