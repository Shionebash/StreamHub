// Formatting helpers for broadcast telemetry (viewers, uptime, sizes, timestamps).

import { convertFileSrc } from '@tauri-apps/api/core';

export function formatViewers(count: number | null | undefined): string {
  const n = Math.max(0, Math.floor(count ?? 0));
  if (n >= 1_000_000) {
    return `${(n / 1_000_000).toFixed(1).replace(/\.0$/, '')}M`;
  }
  if (n >= 10_000) {
    return `${Math.round(n / 1_000)}K`;
  }
  if (n >= 1_000) {
    return `${(n / 1_000).toFixed(1).replace(/\.0$/, '')}K`;
  }
  return String(n);
}

export function formatNumber(n: number | null | undefined): string {
  return Math.max(0, Math.floor(n ?? 0)).toLocaleString('es-ES');
}

export function formatPoints(points: number | null | undefined): string {
  const n = Math.max(0, Math.floor(points ?? 0));
  if (n >= 1_000_000) {
    return `${(n / 1_000_000).toFixed(2).replace(/\.00$/, '')}M`;
  }
  if (n >= 100_000) {
    return `${Math.round(n / 1_000)}K`;
  }
  if (n >= 10_000) {
    return `${(n / 1_000).toFixed(1).replace(/\.0$/, '')}K`;
  }
  return n.toLocaleString('es-ES');
}

export function formatDuration(totalSeconds: number | null | undefined): string {
  const s = Math.max(0, Math.floor(totalSeconds ?? 0));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const sec = s % 60;
  const pad = (v: number) => String(v).padStart(2, '0');
  if (h > 0) return `${h}:${pad(m)}:${pad(sec)}`;
  return `${m}:${pad(sec)}`;
}

export function formatUptime(startedAtMs: number | null | undefined, nowMs = Date.now()): string {
  if (!startedAtMs) return '';
  const elapsed = Math.max(0, Math.floor((nowMs - startedAtMs) / 1000));
  return formatDuration(elapsed);
}

export function formatBytes(bytes: number | null | undefined): string {
  const b = Math.max(0, bytes ?? 0);
  if (b < 1024) return `${b} B`;
  const kb = b / 1024;
  if (kb < 1024) return `${kb.toFixed(1)} KB`;
  const mb = kb / 1024;
  if (mb < 1024) return `${mb.toFixed(1)} MB`;
  const gb = mb / 1024;
  return `${gb.toFixed(2)} GB`;
}

export function formatClock(atMs: number): string {
  const d = new Date(atMs);
  const hh = String(d.getHours()).padStart(2, '0');
  const mm = String(d.getMinutes()).padStart(2, '0');
  return `${hh}:${mm}`;
}

export function formatRelativeDate(iso: string | null | undefined): string {
  if (!iso) return '';
  const ms = Date.parse(iso);
  if (Number.isNaN(ms)) return iso;
  const diffSec = Math.max(0, Math.floor((Date.now() - ms) / 1000));
  if (diffSec < 60) return 'ahora';
  const diffMin = Math.floor(diffSec / 60);
  if (diffMin < 60) return `hace ${diffMin}m`;
  const diffHr = Math.floor(diffMin / 60);
  if (diffHr < 24) return `hace ${diffHr}h`;
  const diffDay = Math.floor(diffHr / 24);
  if (diffDay < 30) return `hace ${diffDay}d`;
  const diffMo = Math.floor(diffDay / 30);
  if (diffMo < 12) return `hace ${diffMo} mes${diffMo === 1 ? '' : 'es'}`;
  const diffYr = Math.floor(diffMo / 12);
  return `hace ${diffYr}a`;
}

/** Replace Twitch thumbnail template `{width}` / `{height}` placeholders. */
export function resolveThumb(url: string | null | undefined, width: number, height: number): string {
  if (!url) return '';
  return url
    .replace('{width}', String(width))
    .replace('{height}', String(height))
    .replace('%{width}', String(width))
    .replace('%{height}', String(height));
}

/** Normalize a Twitch login string (lowercase, strip leading @ or URL prefix). */
export function normalizeLogin(raw: string): string {
  let s = raw.trim().toLowerCase();
  if (!s) return '';
  s = s.replace(/^https?:\/\/(www\.)?twitch\.tv\//, '');
  s = s.replace(/^@/, '');
  const slash = s.indexOf('/');
  if (slash !== -1) s = s.slice(0, slash);
  const q = s.indexOf('?');
  if (q !== -1) s = s.slice(0, q);
  return s.replace(/[^a-z0-9_]/g, '');
}

let cachedEmoteBase: string | null = null;

function getEmoteProtocolBase(): string | null {
  if (typeof window === 'undefined' || !('__TAURI_INTERNALS__' in window)) {
    return null;
  }
  if (!cachedEmoteBase) {
    cachedEmoteBase = convertFileSrc('', 'sh-emote').replace(/\/+$/, '');
  }
  return cachedEmoteBase;
}

/** Build a custom-protocol emote URL cached by the Rust backend. */
export function emoteAssetUrl(channel: string, url: string): string {
  const base = getEmoteProtocolBase();
  if (!base) return url;
  const ch = encodeURIComponent(channel.trim().toLowerCase() || '_global');
  const src = encodeURIComponent(url);
  return `${base}/img?channel=${ch}&url=${src}`;
}

/** Pick deterministic readable accent color for chat usernames lacking a color. */
const FALLBACK_NAME_COLORS = [
  '#60a5fa',
  '#34d399',
  '#fbbf24',
  '#f472b6',
  '#a78bfa',
  '#fb923c',
  '#38bdf8',
  '#4ade80',
];

export function nameColorFor(login: string, explicit?: string | null): string {
  if (explicit && /^#[0-9a-f]{3,8}$/i.test(explicit)) return explicit;
  let hash = 0;
  for (let i = 0; i < login.length; i++) {
    hash = (hash * 31 + login.charCodeAt(i)) | 0;
  }
  return FALLBACK_NAME_COLORS[Math.abs(hash) % FALLBACK_NAME_COLORS.length];
}
