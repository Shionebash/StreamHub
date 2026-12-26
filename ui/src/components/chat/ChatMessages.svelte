<script lang="ts">
  import { untrack } from 'svelte';
  import { Icon } from '../icons';
  import { appStore } from '../../lib/store.svelte';
  import { chatStore } from '../../lib/chatStore.svelte';
  import { formatClock, nameColorFor } from '../../lib/format';
  import { ipc } from '../../lib/ipc';
  import type { ChatEventDto, EmoteEntryDto } from '../../lib/types';

  type Segment =
    | { kind: 'text'; value: string }
    | { kind: 'emote'; name: string; url: string; origin: string }
    | { kind: 'link'; url: string; label: string };

  const BADGE_META: Record<string, { label: string; cls: string }> = {
    broadcaster: { label: 'BCAST', cls: 'b-bcast' },
    moderator: { label: 'MOD', cls: 'b-mod' },
    vip: { label: 'VIP', cls: 'b-vip' },
    subscriber: { label: 'SUB', cls: 'b-sub' },
    founder: { label: 'FUND', cls: 'b-sub' },
    prime: { label: 'PRIME', cls: 'b-prime' },
    turbo: { label: 'TURBO', cls: 'b-prime' },
    staff: { label: 'STAFF', cls: 'b-staff' },
    admin: { label: 'ADMIN', cls: 'b-staff' },
    partner: { label: 'PART', cls: 'b-sub' },
    bits: { label: 'BITS', cls: 'b-bits' },
    'sub-gifter': { label: 'GIFT', cls: 'b-sub' },
    'artist-badge': { label: 'ART', cls: 'b-vip' },
    'hype-train': { label: 'HYPE', cls: 'b-bits' },
    predictions: { label: 'PRED', cls: 'b-neutral' },
  };

  let scroller = $state<HTMLDivElement | null>(null);
  let stickToBottom = $state(true);
  let hasNewBelow = $state(false);
  let unseenCount = $state(0);
  let lastChannel = '';
  let lastMsgCount = 0;
  let lastTailId = '';
  let scrollRaf: number | null = null;
  let failedEmotes = $state<Record<string, true>>({});

  let activeChannel = $derived(chatStore.activeChannel ?? '');
  let messages = $derived(chatStore.filteredActiveMessages);
  let emoteMap = $derived(activeChannel ? chatStore.getEmoteMap(activeChannel) : new Map<string, EmoteEntryDto>());
  let textOnly = $derived(appStore.config.text_only);
  let showBadges = $derived(appStore.config.chat_badges);
  let showTime = $derived(appStore.config.chat_time);
  let altRows = $derived(appStore.config.chat_alt);
  let fontSize = $derived(Math.max(11, Math.min(18, appStore.config.chat_font || 13)));
  let isDark = $derived(appStore.isDark);
  let twitchEmoteTheme = $derived(isDark ? 'dark' : 'light');

  // Scroll management: pin to bottom when already near bottom; show pill if scrolled up.
  $effect(() => {
    const ch = activeChannel;
    const list = messages;
    const count = list.length;
    const tail = count > 0 ? list[count - 1] : null;
    const tailKey = tail ? `${tail.id}:${tail.atMs}:${tail.text.length}` : '';

    untrack(() => {
      if (ch !== lastChannel) {
        lastChannel = ch;
        lastMsgCount = count;
        lastTailId = tailKey;
        stickToBottom = true;
        hasNewBelow = false;
        unseenCount = 0;
        scheduleScrollBottom();
        return;
      }

      if (tailKey !== lastTailId || count !== lastMsgCount) {
        const delta = Math.max(1, count - lastMsgCount);
        lastMsgCount = count;
        lastTailId = tailKey;
        if (stickToBottom) {
          scheduleScrollBottom();
        } else if (count > 0) {
          hasNewBelow = true;
          unseenCount = Math.min(999, unseenCount + delta);
        }
      }
    });
  });

  function scheduleScrollBottom() {
    if (scrollRaf !== null) return;
    scrollRaf = requestAnimationFrame(() => {
      scrollRaf = null;
      if (scroller) {
        scroller.scrollTop = scroller.scrollHeight;
      }
    });
  }

  function handleScroll() {
    if (!scroller) return;
    const dist = scroller.scrollHeight - scroller.scrollTop - scroller.clientHeight;
    if (dist < 64) {
      stickToBottom = true;
      if (hasNewBelow) {
        hasNewBelow = false;
        unseenCount = 0;
      }
    } else {
      stickToBottom = false;
    }
  }

  function jumpToBottom() {
    stickToBottom = true;
    hasNewBelow = false;
    unseenCount = 0;
    if (scroller) {
      scroller.scrollTop = scroller.scrollHeight;
    }
  }

  // Convert UTF-8 byte offsets from Twitch IRCv3 tags to JS UTF-16 string indices.
  function utf8ByteOffsetsToUtf16(text: string): Map<number, number> {
    const map = new Map<number, number>();
    let bytePos = 0;
    let utf16Pos = 0;
    map.set(0, 0);
    while (utf16Pos < text.length) {
      const cp = text.codePointAt(utf16Pos)!;
      const utf16Len = cp > 0xffff ? 2 : 1;
      const utf8Len = cp <= 0x7f ? 1 : cp <= 0x7ff ? 2 : cp <= 0xffff ? 3 : 4;
      bytePos += utf8Len;
      utf16Pos += utf16Len;
      map.set(bytePos, utf16Pos);
    }
    return map;
  }

  const URL_RE = /(https?:\/\/[^\s<>"']+)/g;
  const TRAILING_PUNCT_RE = /[.,;:!?)\]]+$/;

  function tokenizePlainChunk(
    chunk: string,
    emMap: Map<string, EmoteEntryDto>,
    skipEmotes: boolean,
    out: Segment[]
  ) {
    if (!chunk) return;
    // Preserve whitespace delimiters so spacing stays exact.
    const parts = chunk.split(/(\s+)/);
    for (const part of parts) {
      if (!part) continue;
      if (/^\s+$/.test(part)) {
        pushText(out, part);
        continue;
      }

      // Check 7TV / BTTV / FFZ / custom Twitch emote lookup by exact token
      if (!skipEmotes && emMap.size > 0) {
        const entry = emMap.get(part);
        if (entry) {
          out.push({
            kind: 'emote',
            name: entry.name,
            url: entry.url,
            origin: entry.origin,
          });
          continue;
        }
      }

      // Linkify https:// and http:// URLs safely without {@html}
      if (part.includes('http://') || part.includes('https://')) {
        let lastIdx = 0;
        URL_RE.lastIndex = 0;
        let match: RegExpExecArray | null;
        while ((match = URL_RE.exec(part)) !== null) {
          if (match.index > lastIdx) {
            pushText(out, part.slice(lastIdx, match.index));
          }
          const rawUrl = match[0];
          const trimmed = rawUrl.replace(TRAILING_PUNCT_RE, '');
          const trailing = rawUrl.slice(trimmed.length);
          if (trimmed.length > 8) {
            const label = trimmed.length > 48 ? `${trimmed.slice(0, 45)}…` : trimmed;
            out.push({ kind: 'link', url: trimmed, label });
          } else {
            pushText(out, trimmed);
          }
          if (trailing) pushText(out, trailing);
          lastIdx = match.index + rawUrl.length;
        }
        if (lastIdx < part.length) {
          pushText(out, part.slice(lastIdx));
        }
        continue;
      }

      pushText(out, part);
    }
  }

  function pushText(out: Segment[], value: string) {
    if (!value) return;
    const prev = out[out.length - 1];
    if (prev && prev.kind === 'text') {
      prev.value += value;
    } else {
      out.push({ kind: 'text', value });
    }
  }

  function tokenizeMessage(msg: ChatEventDto): Segment[] {
    const text = msg.text;
    if (!text) return [];
    const out: Segment[] = [];
    const skipEmotes = textOnly;

    if (!skipEmotes && msg.emotes && msg.emotes.length > 0) {
      const byteToUtf16 = utf8ByteOffsetsToUtf16(text);
      const sorted = [...msg.emotes].sort((a, b) => a.start - b.start);
      let cursor = 0;

      for (const span of sorted) {
        const start16 = byteToUtf16.get(span.start);
        const end16 = byteToUtf16.get(span.end);
        if (start16 === undefined || end16 === undefined || end16 <= start16) continue;
        if (start16 < cursor) continue;

        if (start16 > cursor) {
          tokenizePlainChunk(text.slice(cursor, start16), emoteMap, skipEmotes, out);
        }

        const code = text.slice(start16, end16);
        const url = `https://static-cdn.jtvnw.net/emoticons/v2/${encodeURIComponent(span.id)}/default/${twitchEmoteTheme}/2.0`;
        out.push({
          kind: 'emote',
          name: code,
          url,
          origin: 'Twitch',
        });
        cursor = end16;
      }

      if (cursor < text.length) {
        tokenizePlainChunk(text.slice(cursor), emoteMap, skipEmotes, out);
      }
      return out;
    }

    tokenizePlainChunk(text, emoteMap, skipEmotes, out);
    return out;
  }

  function parseBadge(raw: string): { label: string; cls: string } {
    const key = raw.split('/')[0].trim().toLowerCase();
    const hit = BADGE_META[key];
    if (hit) return hit;
    const short = key.replace(/[^a-z0-9]/g, '').slice(0, 4).toUpperCase() || 'BADG';
    return { label: short, cls: 'b-neutral' };
  }

  // Contrast-safe adjustment so bright colors stay legible on light themes and dark colors on dark themes.
  function readableUserColor(login: string, rawColor: string | null): string {
    const base = nameColorFor(login, rawColor);
    const m = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i.exec(base.trim());
    if (!m) return base;
    let hex = m[1];
    if (hex.length === 3) {
      hex = hex[0] + hex[0] + hex[1] + hex[1] + hex[2] + hex[2];
    }
    const v = parseInt(hex, 16);
    let r = (v >> 16) & 255;
    let g = (v >> 8) & 255;
    let b = v & 255;

    const lum = (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255;
    if (isDark && lum < 0.24) {
      const t = Math.min(0.65, (0.34 - lum) * 2.1);
      r = Math.round(r + (241 - r) * t);
      g = Math.round(g + (245 - g) * t);
      b = Math.round(b + (249 - b) * t);
    } else if (!isDark && lum > 0.52) {
      const t = Math.min(0.6, (lum - 0.36) * 1.45);
      r = Math.round(r * (1 - t));
      g = Math.round(g * (1 - t));
      b = Math.round(b * (1 - t));
    }
    return `rgb(${r}, ${g}, ${b})`;
  }

  function msgKey(msg: ChatEventDto, idx: number): string {
    return msg.id ? `${msg.id}-${idx}` : `${msg.atMs}-${msg.login}-${idx}`;
  }

  let msgItems = $derived.by(() =>
    messages.map((msg, idx) => ({
      msg,
      idx,
      key: msgKey(msg, idx),
      isSystem: msg.kind === 'system' || msg.kind === 'notice',
      segments: msg.kind === 'system' || msg.kind === 'notice' ? [] : tokenizeMessage(msg),
      userColor: readableUserColor(msg.login, msg.color),
      badges:
        showBadges && msg.badges
          ? msg.badges.slice(0, 3).map((raw) => ({ raw, ...parseBadge(raw) }))
          : [],
    }))
  );

  function openLink(url: string) {
    void ipc.openExternal(url).catch(() => {
      appStore.showToast('No se pudo abrir el enlace', 'error');
    });
  }

  function handleReply(msg: ChatEventDto) {
    chatStore.setReplyTo(msg);
  }

  function markEmoteFailed(src: string) {
    if (!failedEmotes[src]) {
      failedEmotes = { ...failedEmotes, [src]: true };
    }
  }
</script>

<div class="chat-messages-wrap">
  <div
    class="chat-scroll"
    bind:this={scroller}
    onscroll={handleScroll}
    style:--chat-font-size="{fontSize}px"
    role="log"
    aria-live="polite"
    aria-label="Mensajes del chat"
  >
    {#if messages.length === 0}
      <div class="chat-empty-log">
        {#if chatStore.filterQuery.trim()}
          <p class="empty-title">Sin coincidencias</p>
          <p class="empty-sub">Ningún mensaje coincide con «{chatStore.filterQuery.trim()}».</p>
        {:else if activeChannel && chatStore.loadingHistory[activeChannel]}
          <p class="empty-title">Cargando historial...</p>
          <p class="empty-sub">Recuperando mensajes recientes de #{activeChannel}.</p>
        {:else}
          <p class="empty-title">Esperando mensajes</p>
          <p class="empty-sub">Los mensajes de #{activeChannel} aparecerán aquí en tiempo real.</p>
        {/if}
      </div>
    {:else}
      {#each msgItems as item (item.key)}
        {#if item.isSystem}
          <div class="msg-row is-system {altRows && item.idx % 2 === 1 ? 'is-alt' : ''}">
            <span class="sys-icon" aria-hidden="true">
              {#if item.msg.kind === 'notice'}
                <Icon name="ShieldAlert" size={12} strokeWidth={1.75} />
              {:else}
                <Icon name="Info" size={12} strokeWidth={1.75} />
              {/if}
            </span>
            <span class="sys-body">
              {#if showTime}
                <span class="msg-time mono">{formatClock(item.msg.atMs)}</span>
              {/if}
              <span class="sys-text selectable">{item.msg.text}</span>
            </span>
          </div>
        {:else}
          <div
            class="msg-row {altRows && item.idx % 2 === 1 ? 'is-alt' : ''} {item.msg.kind === 'whisper' ? 'is-whisper' : ''} {item.msg.kind === 'action' ? 'is-action' : ''} {item.msg.bits > 0 ? 'is-bits' : ''}"
          >
            {#if item.msg.reply}
              <div class="msg-reply-ref">
                <Icon name="Reply" size={10} strokeWidth={1.75} />
                <span class="reply-target">@{item.msg.reply[0]}:</span>
                <span class="reply-snippet truncate">{item.msg.reply[1]}</span>
              </div>
            {/if}

            <div class="msg-line selectable">
              {#if showTime}
                <span class="msg-time mono">{formatClock(item.msg.atMs)}</span>
              {/if}

              {#if item.msg.kind === 'whisper'}
                <span class="whisper-pill" title="Susurro">
                  <Icon name="Lock" size={9} strokeWidth={2} />
                  <span>SUSURRO</span>
                </span>
              {/if}

              {#if item.badges.length > 0}
                <span class="msg-badges">
                  {#each item.badges as bm (bm.raw)}
                    <span class="badge-chip {bm.cls}" title={bm.raw}>{bm.label}</span>
                  {/each}
                </span>
              {/if}

              <span class="msg-author" style:color={item.userColor}>{item.msg.display || item.msg.login}</span><span class="msg-sep">{item.msg.kind === 'action' ? ' ' : ': '}</span>

              {#if item.msg.bits > 0}
                <span class="bits-chip mono" title="{item.msg.bits} Bits">
                  <Icon name="Sparkles" size={9} strokeWidth={2} />
                  {item.msg.bits}
                </span>
              {/if}

              <span class="msg-content" style:color={item.msg.kind === 'action' ? item.userColor : undefined}>
                {#each item.segments as seg, sIdx (sIdx)}
                  {#if seg.kind === 'text'}
                    {seg.value}
                  {:else if seg.kind === 'emote'}
                    {#if failedEmotes[seg.url]}
                      {seg.name}
                    {:else}
                      <img
                        class="chat-emote"
                        src={chatStore.emoteUrl(activeChannel, seg.url)}
                        alt={seg.name}
                        title="{seg.name} ({seg.origin})"
                        loading="lazy"
                        decoding="async"
                        onerror={() => markEmoteFailed(seg.url)}
                      />
                    {/if}
                  {:else}
                    <button
                      type="button"
                      class="chat-link"
                      title={seg.url}
                      onclick={() => openLink(seg.url)}
                    >{seg.label}</button>
                  {/if}
                {/each}
              </span>
            </div>

            {#if item.msg.kind === 'message' || item.msg.kind === 'action'}
              <button
                type="button"
                class="msg-reply-btn"
                title="Responder a {item.msg.display || item.msg.login}"
                aria-label="Responder a {item.msg.display || item.msg.login}"
                onclick={() => handleReply(item.msg)}
              >
                <Icon name="Reply" size={12} strokeWidth={1.75} />
              </button>
            {/if}
          </div>
        {/if}
      {/each}
    {/if}
  </div>

  {#if hasNewBelow}
    <button type="button" class="scroll-pill" onclick={jumpToBottom}>
      <Icon name="ArrowDown" size={13} strokeWidth={2} />
      <span>Nuevos mensajes</span>
      {#if unseenCount > 0}
        <span class="scroll-pill-count mono">{unseenCount > 99 ? '99+' : unseenCount}</span>
      {/if}
    </button>
  {/if}
</div>

<style>
  .chat-messages-wrap {
    position: relative;
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
    overflow: hidden;
  }

  .chat-scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
    padding: 4px 0 8px;
    font-size: var(--chat-font-size, 13px);
    line-height: 1.48;
  }

  .chat-empty-log {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
    height: 100%;
    min-height: 180px;
    padding: 20px;
    text-align: center;
  }

  .empty-title {
    font-size: 12.5px;
    font-weight: 600;
    color: var(--muted);
  }

  .empty-sub {
    font-size: 11.5px;
    color: var(--dim);
    max-width: 240px;
  }

  .msg-row {
    position: relative;
    padding: 3px 10px;
    overflow-wrap: anywhere;
    content-visibility: auto;
    contain-intrinsic-size: auto 28px;
    transition: background-color var(--dur-fast) var(--ease-ui);
  }

  .msg-row.is-alt {
    background-color: rgba(128, 148, 180, 0.045);
  }

  .msg-row:hover {
    background-color: var(--surface-2);
  }

  .msg-row.is-system {
    display: flex;
    align-items: flex-start;
    gap: 6px;
    padding-top: 4px;
    padding-bottom: 4px;
    border-left: 2px solid var(--border-2);
    color: var(--muted);
    font-size: calc(var(--chat-font-size, 13px) - 1px);
  }

  .sys-icon {
    color: var(--dim);
    margin-top: 3px;
    flex-shrink: 0;
  }

  .sys-body {
    min-width: 0;
  }

  .sys-text {
    color: var(--muted);
  }

  .msg-row.is-whisper {
    border-left: 2px solid var(--accent);
    background-color: var(--accent-weak);
  }

  .msg-row.is-bits {
    border-left: 2px solid var(--gold);
    background-color: var(--gold-weak);
  }

  .msg-row.is-action .msg-content {
    font-style: italic;
  }

  .msg-reply-ref {
    display: flex;
    align-items: center;
    gap: 4px;
    margin-bottom: 1px;
    padding-left: 2px;
    font-size: 11px;
    color: var(--dim);
    line-height: 1.25;
  }

  .reply-target {
    font-weight: 600;
    color: var(--muted);
    flex-shrink: 0;
  }

  .reply-snippet {
    min-width: 0;
  }

  .msg-line {
    padding-right: 18px;
  }

  .msg-time {
    font-size: 10.5px;
    color: var(--dim);
    margin-right: 5px;
    vertical-align: baseline;
  }

  .whisper-pill {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    padding: 0 4px;
    margin-right: 5px;
    border-radius: 3px;
    background-color: var(--accent-mid);
    color: var(--accent);
    font-family: var(--font-mono);
    font-size: 9px;
    font-weight: 700;
    letter-spacing: 0.03em;
    vertical-align: middle;
  }

  .msg-badges {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    margin-right: 5px;
    vertical-align: middle;
  }

  .badge-chip {
    display: inline-flex;
    align-items: center;
    padding: 0 4px;
    height: 14px;
    border-radius: 3px;
    font-family: var(--font-mono);
    font-size: 8.5px;
    font-weight: 700;
    letter-spacing: 0.03em;
    line-height: 1;
    border: 1px solid transparent;
  }

  .b-bcast {
    background-color: var(--red);
    color: #ffffff;
  }

  .b-mod {
    background-color: var(--green-weak);
    color: var(--green);
    border-color: rgba(52, 211, 153, 0.35);
  }

  .b-vip {
    background-color: rgba(236, 72, 153, 0.16);
    color: #ec4899;
    border-color: rgba(236, 72, 153, 0.32);
  }

  .b-sub {
    background-color: var(--accent-weak);
    color: var(--accent);
    border-color: var(--accent-mid);
  }

  .b-prime {
    background-color: rgba(96, 165, 250, 0.14);
    color: var(--blue);
    border-color: rgba(96, 165, 250, 0.3);
  }

  .b-staff {
    background-color: var(--gold-weak);
    color: var(--gold);
    border-color: rgba(251, 191, 36, 0.35);
  }

  .b-bits {
    background-color: var(--gold-weak);
    color: var(--gold);
    border-color: rgba(251, 191, 36, 0.35);
  }

  .b-neutral {
    background-color: var(--surface-3);
    color: var(--muted);
    border-color: var(--border);
  }

  .msg-author {
    font-weight: 700;
    vertical-align: baseline;
  }

  .msg-sep {
    color: var(--dim);
  }

  .bits-chip {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    padding: 0 5px;
    margin-right: 4px;
    height: 16px;
    border-radius: 4px;
    background-color: var(--gold-weak);
    color: var(--gold);
    border: 1px solid rgba(251, 191, 36, 0.35);
    font-size: 10px;
    font-weight: 700;
    vertical-align: middle;
  }

  .msg-content {
    color: var(--text);
  }

  .chat-emote {
    display: inline-block;
    height: 1.55em;
    max-height: 28px;
    width: auto;
    vertical-align: middle;
    margin: -2px 2px 0;
    object-fit: contain;
  }

  .chat-link {
    display: inline;
    color: var(--blue);
    text-decoration: underline;
    text-underline-offset: 2px;
    text-decoration-color: rgba(96, 165, 250, 0.45);
    cursor: pointer;
    overflow-wrap: anywhere;
  }

  .chat-link:hover {
    color: var(--accent);
    text-decoration-color: var(--accent);
  }

  .msg-reply-btn {
    position: absolute;
    top: 3px;
    right: 6px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 22px;
    height: 22px;
    border-radius: 5px;
    background-color: var(--surface);
    border: 1px solid var(--border);
    color: var(--muted);
    opacity: 0;
    pointer-events: none;
    transition:
      opacity var(--dur-fast) var(--ease-ui),
      color var(--dur-fast) var(--ease-ui),
      border-color var(--dur-fast) var(--ease-ui);
  }

  .msg-row:hover .msg-reply-btn,
  .msg-reply-btn:focus-visible {
    opacity: 1;
    pointer-events: auto;
  }

  .msg-reply-btn:hover {
    color: var(--text);
    border-color: var(--accent);
  }

  .scroll-pill {
    position: absolute;
    bottom: 10px;
    left: 50%;
    transform: translateX(-50%);
    z-index: 10;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    padding: 0 12px;
    border-radius: 999px;
    background-color: var(--accent);
    color: var(--on-accent);
    font-size: 11.5px;
    font-weight: 600;
    border: 1px solid rgba(255, 255, 255, 0.14);
    box-shadow: 0 6px 18px rgba(0, 0, 0, 0.35);
    transition: transform var(--dur-fast) var(--ease-ui), filter var(--dur-fast) var(--ease-ui);
  }

  .scroll-pill:hover {
    filter: brightness(1.08);
    transform: translateX(-50%) translateY(-1px);
  }

  .scroll-pill-count {
    padding: 0 5px;
    border-radius: 999px;
    background-color: rgba(255, 255, 255, 0.22);
    font-size: 10px;
    font-weight: 700;
  }
</style>
