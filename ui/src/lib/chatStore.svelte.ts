// Reactive chat store with per-channel ring buffers (max 300 messages).

import { ipc } from './ipc';
import { emoteAssetUrl, normalizeLogin } from './format';
import type { ChatEventDto, EmoteEntryDto } from './types';

export type ChatPaneTab = 'chat' | 'events' | 'stats';

export interface ChannelChatStats {
  totalMessages: number;
  totalEvents: number;
  totalBits: number;
  uniqueUsers: Record<string, number>;
  startedAtMs: number;
}

const MAX_MESSAGES_PER_CHANNEL = 300;
const MAX_EVENTS_PER_CHANNEL = 150;
const MAX_SENT_HISTORY = 40;
const MAX_UNIQUE_USERS = 500;

function createStats(): ChannelChatStats {
  return {
    totalMessages: 0,
    totalEvents: 0,
    totalBits: 0,
    uniqueUsers: {},
    startedAtMs: Date.now(),
  };
}

class ChatStore {
  channels = $state<string[]>([]);
  activeChannel = $state<string | null>(null);
  messagesByChannel = $state<Record<string, ChatEventDto[]>>({});
  eventsByChannel = $state<Record<string, ChatEventDto[]>>({});
  statsByChannel = $state<Record<string, ChannelChatStats>>({});
  unreadByChannel = $state<Record<string, number>>({});
  emotesByChannel = $state<Record<string, EmoteEntryDto[]>>({});
  filterQuery = $state('');
  activeTab = $state<ChatPaneTab>('chat');
  replyTo = $state<ChatEventDto | null>(null);
  connected = $state(false);
  channelStatus = $state<Record<string, boolean>>({});
  sentHistory = $state<string[]>([]);
  loadingHistory = $state<Record<string, boolean>>({});

  // Cached lookup maps for fast message token rendering
  private emoteLookupCache = new Map<string, { ref: EmoteEntryDto[]; map: Map<string, EmoteEntryDto> }>();
  private historyLoaded = new Set<string>();

  activeMessages = $derived.by<ChatEventDto[]>(() => {
    const ch = this.activeChannel;
    return ch ? this.messagesByChannel[ch] ?? [] : [];
  });

  filteredActiveMessages = $derived.by<ChatEventDto[]>(() => {
    const q = this.filterQuery.trim().toLowerCase();
    const list = this.activeMessages;
    if (!q) return list;
    return list.filter(
      (m) =>
        m.text.toLowerCase().includes(q) ||
        m.display.toLowerCase().includes(q) ||
        m.login.toLowerCase().includes(q)
    );
  });

  activeEvents = $derived.by<ChatEventDto[]>(() => {
    const ch = this.activeChannel;
    return ch ? this.eventsByChannel[ch] ?? [] : [];
  });

  activeStats = $derived.by<ChannelChatStats | null>(() => {
    const ch = this.activeChannel;
    return ch ? this.statsByChannel[ch] ?? null : null;
  });

  activeEmotes = $derived.by<EmoteEntryDto[]>(() => {
    const ch = this.activeChannel;
    return ch ? this.emotesByChannel[ch] ?? [] : [];
  });

  totalUnread = $derived.by(() => {
    let sum = 0;
    for (const count of Object.values(this.unreadByChannel)) {
      sum += count;
    }
    return sum;
  });

  hydrateInitial(channels: string[], connected: boolean): void {
    const normalized = Array.from(new Set(channels.map(normalizeLogin).filter(Boolean)));
    this.channels = normalized;
    this.connected = connected;
    if (!this.activeChannel && normalized.length > 0) {
      this.activeChannel = normalized[0];
    }
    for (const ch of normalized) {
      this.ensureBuckets(ch);
      void this.loadEmotes(ch);
    }
  }

  private ensureBuckets(channel: string): void {
    if (!this.messagesByChannel[channel]) this.messagesByChannel[channel] = [];
    if (!this.eventsByChannel[channel]) this.eventsByChannel[channel] = [];
    if (!this.statsByChannel[channel]) this.statsByChannel[channel] = createStats();
    if (this.unreadByChannel[channel] === undefined) this.unreadByChannel[channel] = 0;
  }

  setActiveChannel(channel: string | null): void {
    const ch = channel ? normalizeLogin(channel) : null;
    this.activeChannel = ch;
    this.replyTo = null;
    if (ch) {
      this.ensureBuckets(ch);
      if (this.unreadByChannel[ch]) {
        this.unreadByChannel[ch] = 0;
      }
      if (!this.historyLoaded.has(ch)) {
        void this.loadHistory(ch);
      }
      if (!this.emotesByChannel[ch]) {
        void this.loadEmotes(ch);
      }
    }
  }

  setActiveTab(tab: ChatPaneTab): void {
    this.activeTab = tab;
  }

  setFilterQuery(q: string): void {
    this.filterQuery = q;
  }

  setReplyTo(ev: ChatEventDto | null): void {
    this.replyTo = ev;
  }

  clearReply(): void {
    this.replyTo = null;
  }

  async joinChannel(raw: string): Promise<void> {
    const ch = normalizeLogin(raw);
    if (!ch) return;
    const alreadyOpen = this.channels.includes(ch);
    if (!alreadyOpen) {
      this.channels = [...this.channels, ch];
    }
    this.ensureBuckets(ch);
    this.activeChannel = ch;
    this.unreadByChannel[ch] = 0;
    this.replyTo = null;

    try {
      await ipc.chatJoin(ch);
      if (!this.historyLoaded.has(ch)) {
        void this.loadHistory(ch);
      }
      void this.loadEmotes(ch);
    } catch {
      // Backend emits status/toast on join errors
    }
  }

  async partChannel(raw: string): Promise<void> {
    const ch = normalizeLogin(raw);
    if (!ch) return;
    this.channels = this.channels.filter((c) => c !== ch);
    delete this.unreadByChannel[ch];
    delete this.messagesByChannel[ch];
    delete this.eventsByChannel[ch];
    delete this.statsByChannel[ch];
    delete this.emotesByChannel[ch];
    delete this.channelStatus[ch];
    delete this.loadingHistory[ch];
    this.emoteLookupCache.delete(ch);
    this.historyLoaded.delete(ch);
    if (this.activeChannel === ch) {
      this.activeChannel = this.channels[0] ?? null;
      this.replyTo = null;
    }
    try {
      await ipc.chatPart(ch);
    } catch {
      // Soft fail
    }
  }

  async sendMessage(channel: string, rawMessage: string, replyParentId?: string | null): Promise<boolean> {
    const ch = normalizeLogin(channel);
    const message = rawMessage.trim();
    if (!ch || !message) return false;
    try {
      await ipc.chatSend(ch, message, replyParentId ?? this.replyTo?.id ?? null);
      this.pushSentHistory(message);
      this.replyTo = null;
      return true;
    } catch {
      return false;
    }
  }

  pushSentHistory(message: string): void {
    const trimmed = message.trim();
    if (!trimmed) return;
    const next = this.sentHistory.filter((item) => item !== trimmed);
    next.push(trimmed);
    if (next.length > MAX_SENT_HISTORY) next.shift();
    this.sentHistory = next;
  }

  async loadHistory(raw: string): Promise<void> {
    const ch = normalizeLogin(raw);
    if (!ch || this.loadingHistory[ch]) return;
    this.historyLoaded.add(ch);
    this.loadingHistory[ch] = true;
    try {
      const rows = await ipc.chatLoadHistory(ch);
      if (!Array.isArray(rows) || rows.length === 0) return;
      this.ensureBuckets(ch);
      const existingIds = new Set(
        (this.messagesByChannel[ch] ?? []).map((m) => m.id).filter(Boolean)
      );
      const merged = [...rows.filter((r) => !r.id || !existingIds.has(r.id)), ...(this.messagesByChannel[ch] ?? [])];
      this.messagesByChannel[ch] =
        merged.length > MAX_MESSAGES_PER_CHANNEL
          ? merged.slice(merged.length - MAX_MESSAGES_PER_CHANNEL)
          : merged;
    } catch {
      this.historyLoaded.delete(ch);
    } finally {
      this.loadingHistory[ch] = false;
    }
  }

  async loadEmotes(raw: string): Promise<void> {
    const ch = normalizeLogin(raw);
    if (!ch) return;
    try {
      const entries = await ipc.chatGetEmotes(ch);
      this.emotesByChannel[ch] = entries ?? [];
      this.emoteLookupCache.delete(ch);
    } catch {
      // Soft fail
    }
  }

  handleStatus(payload: { connected: boolean; channel?: string }): void {
    this.connected = payload.connected;
    if (payload.channel) {
      const ch = normalizeLogin(payload.channel);
      if (ch) {
        this.channelStatus[ch] = payload.connected;
      }
    }
  }

  handleEmotesUpdated(payload: { channel: string }): void {
    if (payload.channel === '*') {
      const targets = new Set<string>(this.channels);
      if (this.activeChannel) targets.add(this.activeChannel);
      for (const ch of targets) {
        void this.loadEmotes(ch);
      }
      return;
    }
    const ch = normalizeLogin(payload.channel);
    if (ch) {
      void this.loadEmotes(ch);
    }
  }

  handleEvent(ev: ChatEventDto): void {
    const ch = normalizeLogin(ev.channel);
    if (!ch) return;
    this.ensureBuckets(ch);

    if (ev.kind === 'status') {
      if (ev.connected !== null) {
        this.channelStatus[ch] = ev.connected;
        this.connected = ev.connected;
      }
      return;
    }

    if (ev.kind === 'emoteSets') {
      void this.loadEmotes(ch);
      return;
    }

    if (ev.kind === 'clear') {
      this.messagesByChannel[ch] = [];
      this.pushEvent(ch, ev);
      return;
    }

    if (ev.kind === 'delete') {
      if (ev.id) {
        this.messagesByChannel[ch] = (this.messagesByChannel[ch] ?? []).filter(
          (m) => m.id !== ev.id
        );
      }
      return;
    }

    if (ev.kind === 'notice' || ev.kind === 'system') {
      this.pushEvent(ch, ev);
      this.pushMessage(ch, ev);
      return;
    }

    this.pushMessage(ch, ev);
    if (ev.bits > 0) {
      this.pushEvent(ch, ev);
    }

    // Stats update
    const stats = this.statsByChannel[ch] ?? createStats();
    stats.totalMessages += 1;
    if (ev.bits > 0) stats.totalBits += ev.bits;
    if (ev.login) {
      if (Object.prototype.hasOwnProperty.call(stats.uniqueUsers, ev.login)) {
        stats.uniqueUsers[ev.login] += 1;
      } else if (Object.keys(stats.uniqueUsers).length < MAX_UNIQUE_USERS) {
        stats.uniqueUsers[ev.login] = 1;
      }
    }
    this.statsByChannel[ch] = stats;

    // Unread counter when viewing another channel
    if (this.activeChannel !== ch && (ev.kind === 'message' || ev.kind === 'action' || ev.kind === 'whisper')) {
      this.unreadByChannel[ch] = (this.unreadByChannel[ch] ?? 0) + 1;
    }
  }

  private pushMessage(ch: string, ev: ChatEventDto): void {
    const current = this.messagesByChannel[ch] ?? [];
    const next = current.length >= MAX_MESSAGES_PER_CHANNEL
      ? [...current.slice(current.length - MAX_MESSAGES_PER_CHANNEL + 1), ev]
      : [...current, ev];
    this.messagesByChannel[ch] = next;
  }

  private pushEvent(ch: string, ev: ChatEventDto): void {
    const current = this.eventsByChannel[ch] ?? [];
    const next = current.length >= MAX_EVENTS_PER_CHANNEL
      ? [...current.slice(current.length - MAX_EVENTS_PER_CHANNEL + 1), ev]
      : [...current, ev];
    this.eventsByChannel[ch] = next;
    const stats = this.statsByChannel[ch] ?? createStats();
    stats.totalEvents += 1;
    this.statsByChannel[ch] = stats;
  }

  getEmoteMap(channel: string): Map<string, EmoteEntryDto> {
    const ch = normalizeLogin(channel);
    const list = this.emotesByChannel[ch] ?? [];
    const cached = this.emoteLookupCache.get(ch);
    if (cached && cached.ref === list) return cached.map;
    const map = new Map<string, EmoteEntryDto>();
    for (const entry of list) {
      map.set(entry.name, entry);
    }
    this.emoteLookupCache.set(ch, { ref: list, map });
    return map;
  }

  emoteUrl(channel: string, url: string): string {
    return emoteAssetUrl(channel, url);
  }

  clearChannel(raw: string): void {
    const ch = normalizeLogin(raw);
    if (!ch) return;
    this.messagesByChannel[ch] = [];
    this.eventsByChannel[ch] = [];
  }
}

export const chatStore = new ChatStore();
