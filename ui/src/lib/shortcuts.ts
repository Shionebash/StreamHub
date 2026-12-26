// Global keyboard shortcut handler for StreamHub desktop shell.

import { ipc } from './ipc';
import { appStore } from './store.svelte';

function isTypingTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  const tag = target.tagName;
  if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return true;
  if (target.isContentEditable) return true;
  return false;
}

export function attachShortcuts(): () => void {
  const onKeyDown = (e: KeyboardEvent) => {
    const key = e.key;
    const mod = e.ctrlKey || e.metaKey;

    // Ctrl+K / Cmd+K always toggles Quick Search
    if (mod && key.toLowerCase() === 'k') {
      e.preventDefault();
      if (appStore.quickSearchOpen) {
        appStore.closeQuickSearch();
      } else {
        appStore.openQuickSearch();
      }
      return;
    }

    // Escape closes active overlays or exits player fullscreen
    if (key === 'Escape') {
      if (appStore.quickSearchOpen) {
        e.preventDefault();
        appStore.closeQuickSearch();
        return;
      }
      if (appStore.logsOpen) {
        e.preventDefault();
        appStore.closeLogs();
        return;
      }
      if (appStore.pointsPopupOpen) {
        e.preventDefault();
        appStore.pointsPopupOpen = false;
        return;
      }
      if (appStore.isFullscreen) {
        e.preventDefault();
        appStore.setFullscreen(false);
        return;
      }
      return;
    }

    // Do not intercept media keys when typing or inside modal dialogs
    if (isTypingTarget(e.target) || appStore.anyModalOpen || mod || e.altKey) {
      return;
    }

    const activeOnPlayer = appStore.activeTab === 'player' && appStore.player.active;
    if (!activeOnPlayer) return;

    switch (key) {
      case ' ': {
        e.preventDefault();
        void ipc.embeddedTogglePause();
        break;
      }
      case 'm':
      case 'M': {
        e.preventDefault();
        void ipc.embeddedToggleMute();
        break;
      }
      case 'f':
      case 'F': {
        e.preventDefault();
        appStore.toggleFullscreen();
        break;
      }
      case 'ArrowUp': {
        e.preventDefault();
        const nextVol = Math.min(100, Math.round(appStore.player.volume + 5));
        appStore.updateConfig({ embedded_volume: nextVol });
        void ipc.embeddedSetVolume(nextVol);
        break;
      }
      case 'ArrowDown': {
        e.preventDefault();
        const nextVol = Math.max(0, Math.round(appStore.player.volume - 5));
        appStore.updateConfig({ embedded_volume: nextVol });
        void ipc.embeddedSetVolume(nextVol);
        break;
      }
    }
  };

  window.addEventListener('keydown', onKeyDown);
  return () => window.removeEventListener('keydown', onKeyDown);
}
