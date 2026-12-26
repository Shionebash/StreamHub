---
name: StreamHub
description: Late-night broadcast timetable desktop client for low-RAM Twitch multistreaming
colors:
  cobalt-rail: "#101b2e"
  cobalt-rail-light-mode: "#142038"
  cobalt-rail-surface: "#182742"
  cobalt-rail-border: "#1e2f4c"
  cobalt-rail-text: "#f1f5f9"
  cobalt-rail-muted: "#9fb3ce"
  slate-ink: "#0c1018"
  slate-surface: "#141b26"
  slate-surface-raised: "#1c2535"
  slate-surface-hover: "#253147"
  slate-border: "#253248"
  slate-border-strong: "#374966"
  archival-paper: "#f4f2ec"
  paper-surface: "#ffffff"
  paper-surface-raised: "#eae6dd"
  paper-surface-hover: "#ddd8cc"
  paper-border: "#d4cec1"
  paper-border-strong: "#bdb6a6"
  ink-primary-dark: "#f1f5f9"
  ink-muted-dark: "#a3b3c9"
  ink-dim-dark: "#7587a1"
  ink-primary-light: "#141923"
  ink-muted-light: "#4e5666"
  ink-dim-light: "#6b7280"
  electric-cobalt: "#3b82f6"
  electric-cobalt-light: "#1d4ed8"
  signal-vermilion: "#e8452c"
  signal-vermilion-light: "#c8321c"
  mint-status: "#34d399"
  teal-status-light: "#0f766e"
  amber-points: "#fbbf24"
  amber-points-light: "#b45309"
typography:
  heading:
    fontFamily: "Segoe UI Variable, Segoe UI, Yu Gothic, Microsoft YaHei, Malgun Gothic, sans-serif"
    fontSize: "19px"
    fontWeight: 700
    lineHeight: 1.25
  body:
    fontFamily: "Segoe UI Variable, Segoe UI, Yu Gothic, Microsoft YaHei, Malgun Gothic, sans-serif"
    fontSize: "13px"
    fontWeight: 400
    lineHeight: 1.4
  button:
    fontFamily: "Segoe UI Variable, Segoe UI, Yu Gothic, Microsoft YaHei, Malgun Gothic, sans-serif"
    fontSize: "12px"
    fontWeight: 600
    lineHeight: 1.2
  label:
    fontFamily: "Segoe UI Variable, Segoe UI, Yu Gothic, Microsoft YaHei, Malgun Gothic, sans-serif"
    fontSize: "11px"
    fontWeight: 600
    lineHeight: 1.2
  mono:
    fontFamily: "Cascadia Mono, Consolas, Yu Gothic, Microsoft YaHei, Malgun Gothic, monospace"
    fontSize: "11px"
    fontWeight: 400
    lineHeight: 1.25
rounded:
  tag: "5px"
  chip: "6px"
  control: "8px"
  card: "10px"
  window: "12px"
spacing:
  xs: "4px"
  sm: "6px"
  md: "8px"
  lg: "12px"
  xl: "16px"
components:
  button-primary:
    backgroundColor: "{colors.electric-cobalt}"
    textColor: "{colors.ink-primary-dark}"
    rounded: "{rounded.control}"
    padding: "6px 12px"
    height: "30px"
  button-secondary:
    backgroundColor: "{colors.slate-surface-raised}"
    textColor: "{colors.ink-primary-dark}"
    rounded: "{rounded.control}"
    padding: "6px 12px"
    height: "30px"
  icon-button:
    backgroundColor: "{colors.slate-surface-raised}"
    textColor: "{colors.ink-muted-dark}"
    rounded: "{rounded.control}"
    size: "28px"
  live-tag:
    backgroundColor: "{colors.signal-vermilion}"
    textColor: "{colors.ink-primary-dark}"
    rounded: "{rounded.tag}"
    padding: "2px 6px"
  rail-item-active:
    backgroundColor: "{colors.cobalt-rail-surface}"
    textColor: "{colors.cobalt-rail-text}"
    rounded: "{rounded.control}"
    height: "30px"
  card-default:
    backgroundColor: "{colors.slate-surface}"
    textColor: "{colors.ink-primary-dark}"
    rounded: "{rounded.card}"
    padding: "10px"
---

# Design System: StreamHub

## Overview
**Creative North Star: "Late-Night Broadcast Timetable"**

StreamHub is a native Windows desktop Twitch multistream client built in **Tauri v2 + Svelte 5 + Rust + native Win32 `libmpv`**. Its visual world draws from a Japanese late-night television program timetable: a permanent, deep cobalt-slate navigation rail anchoring a quiet slate-ink (dark) or warm archival-paper (light) broadcast desk.

The interface rejects generic dark-purple or pastel floating-pill streaming dashboards, decorative background gradients, blurry drop shadows, bouncy hover animations, and one-sided accent bars on rounded boxes. Every surface is separated cleanly by 1px architectural hairlines and deliberate tonal stepping, with monospace tabular numbers reserved for live telemetry (viewer counts, uptimes, channel points, and download progress).

**Key Characteristics:**
- Committed deep cobalt-slate left rail in **both** dark and light themes.
- Live **"En antena" (On Air)** program tally in the rail with proportional audience-density micro-bars and 1-click stream switching.
- Strict semantic separation: **Signal Vermilion** solely for live status/tally, **Electric Cobalt** for active selection/VOD/audio.
- Flat architectural hierarchy: 1px hairlines and tonal surface shifts, zero drop shadows.
- Native Windows typography (`Segoe UI Variable` + `Cascadia Mono`) with single-font CJK fallback.

## Colors
Two flagship palettes ship as defaults (`BroadcastDark` and `BroadcastLight`), while preserving the 7 legacy themes (`CozyDark`, `CozyLight`, `Postknight`, `Night`, `Forest`, `Ocean`, `Sakura`) and `CustomColors` overrides for backward compatibility with existing `config.json` files.

### Primary & Semantic Roles
- **Electric Cobalt** (`#3B82F6` dark / `#1D4ED8` light): Active navigation borders, primary action buttons, VOD/audio tags, and default audience micro-bars.
- **Signal Vermilion** (`#E8452C` dark / `#C8321C` light): Strictly reserved for `LIVE` tags, live channel dots, avatar live rings, active-broadcast rail border, and danger-hover states.
- **Mint / Teal Status** (`#34D399` dark / `#0F766E` light): Connected IRC/mining health indicators and completed downloads.
- **Amber Points** (`#FBBF24` dark / `#B45309` light): Channel-points balance and claimable bonus chests.

### Committed Rail & Neutral Surfaces
- **Cobalt Rail** (`#101B2E` dark / `#142038` light): Full-height left navigation and live-tally rail; never flips to white in Light mode.
- **Rail Surface & Border** (`#182742` / `#1E2F4C` dark; `#1E2F50` / `#243452` light): Active row fill and 1px dividers inside the rail.
- **Slate Ink Workspace (Dark)** (`#0C1018` bg, `#141B26` surface, `#1C2535` surface2, `#253147` surface3, `#253248` border, `#374966` border2).
- **Archival Paper Workspace (Light)** (`#F4F2EC` bg, `#FFFFFF` surface, `#EAE6DD` surface2, `#DDD8CC` surface3, `#D4CEC1` border, `#BDB6A6` border2).
- **Ink Tokens**: `#F1F5F9` / `#A3B3C9` / `#7587A1` (dark) and `#141923` / `#4E5666` / `#6B7280` (light).

### Named Rules
**The Committed Rail Rule.** Switching between `BroadcastDark` and `BroadcastLight` flips the main broadcast desk between Slate Ink and Archival Paper, while the left Cobalt Rail stays dark cobalt (`#101B2E` / `#142038`) with high-contrast light ink.

**The Single-Meaning Vermilion Rule.** Signal Vermilion (`#E8452C` / `#C8321C`) means LIVE broadcast or destructive action confirmation—never decorative accents, headings, or generic button fills.

**The Flat Ground Rule.** `paint_background()` fills the viewport with solid `p.bg`. No vertical lavender/accent wash sits behind panels.

## Typography
**UI Face:** `C:/Windows/Fonts/SegUIVar.ttf` (fallback `segoeui.ttf`), loaded first in `FontFamily::Proportional`.
**Tabular Mono Face:** `C:/Windows/Fonts/CascadiaMono.ttf` (fallback `consola.ttf`), loaded first in `FontFamily::Monospace`.
**CJK Fallback:** First available of `YuGothR.ttc`, `msyh.ttc`, or `malgun.ttf`, appended to both families.
`theme::install_fonts()` always executes before `iconflow` Lucide font registration so icon glyphs remain resolved.

### Hierarchy
- **Heading** (`19px` / `18.5px` content header, bold, proportional): View titles (`Cola de reproducción`, `Seguidos`, `Explorar`, `Ajustes`).
- **Title** (`13.5px–15px`, bold, proportional): Brand wordmark (`StreamHub`), active top-bar broadcast name, player stream title.
- **Body** (`13px`, regular, proportional): Stream metadata, descriptions, chat messages, form controls.
- **Button** (`12px`, semibold, proportional): Primary/secondary wide actions and nav items (`12.5px`).
- **Label** (`11px`, proportional): Secondary metadata, captions, filter chips (`11.5px`).
- **Mono** (`9.5px–11px`, monospace): Viewer counts, uptimes, queue/followed counts, `LIVE`/`VOD` badges, `Ctrl+K` hint, channel points, download status/sizes, VOD durations.

## Layout
Full-height desktop split shell built with `egui::Panel`:
1. **Left Cobalt Rail (`Panel::left("broadcast_rail")`)**: Default `218px` expanded (resizable `192–280px` via drag handle), `56px` collapsed icon rail. Hidden in fullscreen Player mode.
2. **Contextual Top Bar (`Panel::top("top_bar")`)**: `44px` height, `16px × 7px` inner margin, 1px bottom hairline. Hidden in fullscreen Player mode.
3. **Bottom External-Player Bar (`Panel::bottom("bottom_bar")`)**: Shown only when external `mpv`/`VLC` processes are active (or when on non-Player tabs with embedded playback).
4. **Right Flush Chat Pane (`Panel::right("chat_panel")`)**: Resizable (`300px` up to `52%` viewport), flush edge-to-edge with 1px left hairline seam.
5. **Central Stage (`CentralPanel`)**: `16px × 12px` inner margin, crisp `140ms` opacity fade on tab switch (no vertical slide).

## Elevation & Depth
Elevation is declared **once**: crisp **1px architectural hairlines** (`p.border` default, `p.border2` hover/focus, `p.accent` active, `p.red` live current) paired with tonal surface steps (`bg` -> `surface` -> `surface2` -> `surface3`).
- **No drop shadows** on cards, icon buttons, wide buttons, segmented thumbs, search modal, or toast notifications.
- **No hover vertical lift/bounce** (`BackOut` overshoot removed from controls and toasts).
- **Floating player controls** sit over dark video using translucent Broadcast Slate (`rgba(16, 27, 46, 0.89)`) and a 1px `rail_border` stroke.

## Shapes
- **Tags (`LIVE`, `VOD`, duration/view badges)**: `5px` (`4px` inside tight thumbnails).
- **Filter chips & mini buttons**: `6px`.
- **Controls (icon buttons, wide buttons, inputs, rail nav items, chat tabs, thumbnails, toast)**: `8px`.
- **Cards & modals (player frame, channel/followed/stream/game/VOD/clip/download cards, quick search)**: `10px` (`8px` in compact mode).
- **Settings/window frames**: `12px`.

## Components
- **Broadcast Rail & "En antena" Tally (`src/app.rs`)**: Houses brand header + collapse toggle, 6 primary nav links with tabular monospace counts, scrollable live channels sorted by viewers with proportional `3px` audience density micro-bars (`p.red` when currently playing, `p.accent` otherwise), and bottom mining status tally. Collapsed mode shows centered avatars with vermilion live rings and tooltips.
- **Contextual Top Bar (`src/app.rs`)**: Displays active broadcast `LIVE`/`VOD` tag + channel + category/title + viewer count (or current view title + live/queue summary). Right cluster holds `Ctrl+K` quick-search trigger, Dark/Light theme toggle (`BroadcastDark` <-> `BroadcastLight`), Chat panel toggle, and auto-update button.
- **Buttons (`src/icons.rs`)**: `28×28` icon buttons and `30px`-tall wide buttons, `8px` radius, `120ms` color-only hover transition, crisp 1px border. Primary uses solid `accent`; active icon uses `accent_weak` + 1px `accent` border; danger hover tints `red` at 14% alpha.
- **Stream/Channel/VOD/Clip Cards (`src/app.rs`, `src/app/channel_ui.rs`)**: `10px` radius, 1px hairline border, subtle `surface` -> `surface2` hover shift, no shadows, no one-sided accent bars. Running channel cards use a full `1.5px` `accent` border plus an `EN REPRODUCCIÓN` tag.
- **Embedded Player Stage (`src/app.rs`)**: 16:9 letterboxed stage inside a single `10px` frame, top-left vermilion `LIVE` / cobalt `VOD` tag, translucent slate transport/seek bars (`10px` radius), vermilion live avatar ring, monospace viewers/uptime, horizontal quick queue strip.
- **Flush Right Chat (`src/app/chat_ui.rs`)**: Flush `surface` pane with 1px left seam, `7px` channel tabs with static vermilion live dots, `8px` hairline segmented control (`Chat`/`Eventos`/`Stats`) with `6px` thumb (no shadow).
- **Settings (`src/app.rs`)**: Title-case `13px` bold collapsing section headers (no all-caps eyebrow kickers), wrapped theme swatches showing left cobalt rail strip + right canvas/surface/accent/live dot preview, Broadcast Timetable quick-accent chips, and 6-slot `CustomColors` editor.

## Do's and Don'ts
### Do:
- **Do** keep Signal Vermilion (`#E8452C` / `#C8321C`) exclusively for live indicators, active-live rail highlight, and destructive-hover feedback.
- **Do** format numeric telemetry (viewers, uptimes, queue counts, points, download sizes, durations, `Ctrl+K`) in `FontFamily::Monospace`.
- **Do** keep the left Cobalt Rail dark (`#101B2E` / `#142038`) in both `BroadcastDark` and `BroadcastLight`.
- **Do** render `Panel::left("broadcast_rail")` before `Panel::top("top_bar")` so the rail spans full window height.
- **Do** call `theme::install_fonts()` before registering `iconflow` fonts.
- **Do** preserve all legacy `Theme` enum variants and serde aliases (`light`, `dark`) for backward-compatible `config.json` loading.

### Don't:
- **Don't** add drop shadows (`anim::shadow`), vertical hover lifts, or `BackOut` bounce overshoot to cards, buttons, segmented thumbs, modals, or toasts.
- **Don't** draw one-sided colored accent bars on rounded cards or navigation rows; use a full 1px/1.5px border highlight or leading dot.
- **Don't** reintroduce decorative vertical background gradients in `paint_background()`.
- **Don't** use tiny all-caps monospace eyebrow/kicker labels above section headings.
- **Don't** flip the left rail light in `BroadcastLight` or place low-contrast muted text on it.
