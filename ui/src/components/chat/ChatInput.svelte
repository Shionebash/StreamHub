<script lang="ts">
  import { Icon } from '../icons';
  import { appStore } from '../../lib/store.svelte';
  import { chatStore } from '../../lib/chatStore.svelte';
  import { ipc } from '../../lib/ipc';
  import EmotePicker from './EmotePicker.svelte';
  import ChatSettingsPopup from './ChatSettingsPopup.svelte';

  interface Props {
    onOpenChatterino?: () => void;
  }

  let { onOpenChatterino }: Props = $props();

  let draft = $state('');
  let sending = $state(false);
  let inputEl = $state<HTMLInputElement | null>(null);
  let showEmotes = $state(false);
  let showSettings = $state(false);

  // Sent history navigation
  let historyIdx = $state(-1);
  let savedDraft = '';

  // Tab autocomplete state
  let tabMatches = $state<string[]>([]);
  let tabIndex = $state(0);
  let tabPrefixStart = 0;
  let tabPrefixEnd = 0;

  let activeChannel = $derived(chatStore.activeChannel);
  let replyTo = $derived(chatStore.replyTo);
  let hasCreds = $derived(appStore.hasCreds);

  const COMMAND_HINTS = [
    { cmd: '/w', usage: '/w <usuario> <mensaje>', desc: 'Enviar susurro' },
    { cmd: '/me', usage: '/me <acción>', desc: 'Mensaje de acción' },
    { cmd: '/clear', usage: '/clear', desc: 'Limpiar chat local' },
    { cmd: '/help', usage: '/help', desc: 'Mostrar comandos' },
  ];

  let showCommandHints = $derived(draft.startsWith('/'));
  let matchingHints = $derived.by(() => {
    if (!showCommandHints) return [];
    const first = draft.split(/\s+/)[0].toLowerCase();
    const hits = COMMAND_HINTS.filter((h) => h.cmd.startsWith(first));
    return hits.length > 0 ? hits : COMMAND_HINTS;
  });

  function resetAutocomplete() {
    if (tabMatches.length > 0) {
      tabMatches = [];
      tabIndex = 0;
    }
  }

  function handleEmoteSelect(code: string, keepOpen: boolean) {
    const needsLead = draft.length > 0 && !/\s$/.test(draft);
    draft = `${draft}${needsLead ? ' ' : ''}${code} `;
    resetAutocomplete();
    if (!keepOpen) {
      showEmotes = false;
    }
    requestAnimationFrame(() => inputEl?.focus());
  }

  function applyHint(cmd: string) {
    draft = cmd === '/clear' || cmd === '/help' ? cmd : `${cmd} `;
    inputEl?.focus();
  }

  async function submit() {
    const raw = draft.trim();
    if (!raw || !activeChannel || sending) return;

    // Local / slash commands
    if (raw.startsWith('/')) {
      const lower = raw.toLowerCase();
      if (lower === '/clear') {
        chatStore.clearChannel(activeChannel);
        chatStore.pushSentHistory(raw);
        draft = '';
        historyIdx = -1;
        resetAutocomplete();
        return;
      }
      if (lower === '/help') {
        appStore.showToast('Comandos: /w <usuario> <msg>, /me <acción>, /clear', 'info', 4500);
        draft = '';
        historyIdx = -1;
        resetAutocomplete();
        return;
      }
      if (lower.startsWith('/w ')) {
        const rest = raw.slice(3).trim();
        const sp = rest.indexOf(' ');
        if (sp === -1) {
          appStore.showToast('Uso: /w <usuario> <mensaje>', 'info');
          return;
        }
        const target = rest.slice(0, sp).replace(/^@/, '');
        const message = rest.slice(sp + 1).trim();
        if (!target || !message) return;
        sending = true;
        try {
          await ipc.chatWhisper(target, message);
          chatStore.pushSentHistory(raw);
          draft = '';
          historyIdx = -1;
          resetAutocomplete();
          appStore.showToast(`Susurro enviado a @${target}`, 'success', 2400);
        } catch (err) {
          appStore.showToast(
            err instanceof Error ? err.message : 'No se pudo enviar el susurro',
            'error'
          );
        } finally {
          sending = false;
        }
        return;
      }
    }

    if (!hasCreds) {
      appStore.showToast('Configura tu token de Twitch en Ajustes para escribir', 'info');
      return;
    }

    sending = true;
    try {
      const ok = await chatStore.sendMessage(activeChannel, raw, replyTo?.id ?? null);
      if (ok) {
        draft = '';
        historyIdx = -1;
        savedDraft = '';
        resetAutocomplete();
      } else {
        appStore.showToast('No se pudo enviar el mensaje', 'error');
      }
    } finally {
      sending = false;
      inputEl?.focus();
    }
  }

  function handleTab(reverse: boolean) {
    if (!inputEl) return;

    if (tabMatches.length > 0) {
      tabIndex = (tabIndex + (reverse ? -1 : 1) + tabMatches.length) % tabMatches.length;
      const chosen = tabMatches[tabIndex];
      const before = draft.slice(0, tabPrefixStart);
      const after = draft.slice(tabPrefixEnd);
      draft = `${before}${chosen}${after}`;
      tabPrefixEnd = tabPrefixStart + chosen.length;
      requestAnimationFrame(() => {
        inputEl?.setSelectionRange(tabPrefixEnd, tabPrefixEnd);
      });
      return;
    }

    const caret = inputEl.selectionStart ?? draft.length;
    let start = caret;
    while (start > 0 && !/\s/.test(draft[start - 1])) {
      start--;
    }
    const token = draft.slice(start, caret);
    if (!token) return;

    const wantsUser = token.startsWith('@');
    const needle = (wantsUser ? token.slice(1) : token).toLowerCase();
    if (!needle) return;

    const candidates: string[] = [];
    const seen = new Set<string>();

    // Collect recent chatters (newest first)
    const msgs = chatStore.activeMessages;
    for (let i = msgs.length - 1; i >= 0; i--) {
      const m = msgs[i];
      const label = m.display || m.login;
      if (!label) continue;
      const lower = label.toLowerCase();
      if (lower.startsWith(needle) && !seen.has(lower)) {
        seen.add(lower);
        candidates.push(wantsUser ? `@${label}` : label);
      }
      if (candidates.length >= 24) break;
    }

    // Collect emote names when not explicitly completing @user
    if (!wantsUser) {
      for (const e of chatStore.activeEmotes) {
        const lower = e.name.toLowerCase();
        if (lower.startsWith(needle) && !seen.has(lower)) {
          seen.add(lower);
          candidates.push(e.name);
        }
        if (candidates.length >= 60) break;
      }
    }

    if (candidates.length === 0) return;
    tabMatches = candidates;
    tabIndex = 0;
    tabPrefixStart = start;
    const chosen = candidates[0];
    const before = draft.slice(0, start);
    const after = draft.slice(caret);
    draft = `${before}${chosen}${after}`;
    tabPrefixEnd = start + chosen.length;
    requestAnimationFrame(() => {
      inputEl?.setSelectionRange(tabPrefixEnd, tabPrefixEnd);
    });
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Tab') {
      e.preventDefault();
      handleTab(e.shiftKey);
      return;
    }

    if (e.key === 'Escape') {
      if (showEmotes || showSettings) {
        showEmotes = false;
        showSettings = false;
        return;
      }
      if (replyTo) {
        chatStore.clearReply();
        return;
      }
    }

    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      void submit();
      return;
    }

    if (e.key === 'ArrowUp' && chatStore.sentHistory.length > 0) {
      e.preventDefault();
      if (historyIdx === -1) {
        savedDraft = draft;
        historyIdx = chatStore.sentHistory.length - 1;
      } else if (historyIdx > 0) {
        historyIdx--;
      }
      draft = chatStore.sentHistory[historyIdx] ?? '';
      resetAutocomplete();
      return;
    }

    if (e.key === 'ArrowDown' && historyIdx !== -1) {
      e.preventDefault();
      if (historyIdx < chatStore.sentHistory.length - 1) {
        historyIdx++;
        draft = chatStore.sentHistory[historyIdx] ?? '';
      } else {
        historyIdx = -1;
        draft = savedDraft;
      }
      resetAutocomplete();
    }
  }

  function handleInput() {
    resetAutocomplete();
    if (historyIdx !== -1) {
      historyIdx = -1;
    }
  }

  function toggleEmotes() {
    showSettings = false;
    showEmotes = !showEmotes;
    if (showEmotes) appStore.pointsPopupOpen = false;
  }

  function toggleSettings() {
    showEmotes = false;
    showSettings = !showSettings;
    if (showSettings) appStore.pointsPopupOpen = false;
  }
</script>

<div class="chat-input-shell">
  {#if showEmotes && activeChannel}
    <EmotePicker
      channel={activeChannel}
      onSelect={handleEmoteSelect}
      onClose={() => (showEmotes = false)}
    />
  {/if}

  {#if showSettings}
    <ChatSettingsPopup
      channel={activeChannel}
      onClose={() => (showSettings = false)}
      {onOpenChatterino}
    />
  {/if}

  {#if showCommandHints}
    <div class="cmd-strip" role="listbox" aria-label="Comandos disponibles">
      {#each matchingHints as hint (hint.cmd)}
        <button
          type="button"
          class="cmd-item"
          onclick={() => applyHint(hint.cmd)}
        >
          <span class="cmd-usage mono">{hint.usage}</span>
          <span class="cmd-desc">{hint.desc}</span>
        </button>
      {/each}
    </div>
  {/if}

  {#if replyTo}
    <div class="reply-banner">
      <Icon name="Reply" size={12} strokeWidth={1.75} class="reply-icon" />
      <span class="reply-text truncate">
        Respondiendo a <strong>@{replyTo.display || replyTo.login}</strong>: {replyTo.text}
      </span>
      <button
        type="button"
        class="reply-cancel"
        title="Cancelar respuesta"
        aria-label="Cancelar respuesta"
        onclick={() => chatStore.clearReply()}
      >
        <Icon name="X" size={12} strokeWidth={1.75} />
      </button>
    </div>
  {/if}

  {#if !hasCreds}
    <div class="readonly-banner">
      <Icon name="KeyRound" size={12} strokeWidth={1.75} />
      <span>Chat en solo lectura.</span>
      <button
        type="button"
        class="readonly-link"
        onclick={() => appStore.setTab('settings')}
      >
        Configurar en Ajustes
      </button>
    </div>
  {/if}

  <form
    class="composer-row"
    onsubmit={(e) => {
      e.preventDefault();
      void submit();
    }}
  >
    <input
      bind:this={inputEl}
      bind:value={draft}
      oninput={handleInput}
      onkeydown={handleKeydown}
      type="text"
      class="sh-input composer-input"
      placeholder={activeChannel ? (hasCreds ? `Enviar mensaje en #${activeChannel}` : 'Solo lectura (/clear, /help)') : 'Abre un canal primero'}
      disabled={!activeChannel}
      autocomplete="off"
      spellcheck="true"
      aria-label="Escribir mensaje en el chat"
    />

    <button
      type="button"
      class="composer-icon-btn {showEmotes ? 'is-active' : ''}"
      title="Emotes"
      aria-label="Emotes"
      disabled={!activeChannel}
      onclick={toggleEmotes}
    >
      <Icon name="Smile" size={15} strokeWidth={1.75} />
    </button>

    <button
      type="button"
      class="composer-icon-btn {showSettings ? 'is-active' : ''}"
      title="Ajustes del chat"
      aria-label="Ajustes del chat"
      onclick={toggleSettings}
    >
      <Icon name="Settings2" size={15} strokeWidth={1.75} />
    </button>

    <button
      type="submit"
      class="composer-send-btn"
      title="Enviar mensaje"
      aria-label="Enviar mensaje"
      disabled={!activeChannel || !draft.trim() || sending}
    >
      <Icon name="SendHorizontal" size={14} strokeWidth={1.9} />
    </button>
  </form>
</div>

<style>
  .chat-input-shell {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 10px 6px;
    border-top: 1px solid var(--border);
    background-color: var(--surface);
    flex-shrink: 0;
  }

  .cmd-strip {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 4px;
    border-radius: var(--radius-control);
    background-color: var(--surface-2);
    border: 1px solid var(--border);
  }

  .cmd-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 4px 7px;
    border-radius: 5px;
    font-size: 11.5px;
    text-align: left;
  }

  .cmd-item:hover {
    background-color: var(--surface-3);
  }

  .cmd-usage {
    color: var(--accent);
    font-weight: 600;
    font-size: 11px;
  }

  .cmd-desc {
    color: var(--dim);
    font-size: 11px;
    white-space: nowrap;
  }

  .reply-banner {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 8px;
    border-radius: var(--radius-chip);
    background-color: var(--surface-2);
    border-left: 2px solid var(--accent);
    font-size: 11.5px;
    color: var(--muted);
  }

  .reply-banner :global(.reply-icon) {
    color: var(--accent);
    flex-shrink: 0;
  }

  .reply-text {
    flex: 1;
    min-width: 0;
  }

  .reply-text strong {
    color: var(--text);
  }

  .reply-cancel {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 18px;
    height: 18px;
    border-radius: 4px;
    color: var(--dim);
    flex-shrink: 0;
  }

  .reply-cancel:hover {
    color: var(--text);
    background-color: var(--surface-3);
  }

  .readonly-banner {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 8px;
    border-radius: var(--radius-chip);
    background-color: var(--surface-2);
    border: 1px solid var(--border);
    font-size: 11px;
    color: var(--muted);
  }

  .readonly-link {
    margin-left: auto;
    color: var(--accent);
    font-weight: 600;
  }

  .readonly-link:hover {
    text-decoration: underline;
  }

  .composer-row {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .composer-input {
    flex: 1;
    min-width: 0;
    height: 32px;
    padding: 0 10px;
    font-size: 12.5px;
  }

  .composer-icon-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 30px;
    height: 30px;
    border-radius: var(--radius-control);
    color: var(--muted);
    flex-shrink: 0;
    transition: background-color var(--dur-fast) var(--ease-ui), color var(--dur-fast) var(--ease-ui);
  }

  .composer-icon-btn:hover:not(:disabled) {
    background-color: var(--surface-2);
    color: var(--text);
  }

  .composer-icon-btn.is-active {
    background-color: var(--accent-weak);
    color: var(--accent);
  }

  .composer-icon-btn:disabled {
    opacity: 0.4;
  }

  .composer-send-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 30px;
    height: 30px;
    border-radius: var(--radius-control);
    background-color: var(--accent);
    color: var(--on-accent);
    flex-shrink: 0;
    transition: filter var(--dur-fast) var(--ease-ui), opacity var(--dur-fast) var(--ease-ui);
  }

  .composer-send-btn:hover:not(:disabled) {
    filter: brightness(1.08);
  }

  .composer-send-btn:disabled {
    opacity: 0.4;
  }
</style>
