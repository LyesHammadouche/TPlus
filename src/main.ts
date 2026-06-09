import { mount } from 'svelte'
import './app.css'
import App from './App.svelte'
import { settings, promptTabs } from './stores'
import { emit, listen } from '@tauri-apps/api/event'
import { get } from 'svelte/store'

const app = mount(App, {
  target: document.getElementById('app')!,
})

// =====================================================
// CROSS-WEBVIEW SYNC: Main window → Overlay
// =====================================================
// In Tauri v2, each webview has its own isolated localStorage.
// The main window is the single source of truth for settings and
// prompt tabs. We broadcast every change to all other webviews
// (the overlay) via Tauri events.
//
// This covers ALL scenarios:
//  - User switches provider (DeepSeek → z.AI → Custom → local LLM)
//  - User changes API key, URL, model name
//  - User edits/adds/deletes/reorders prompts or tabs
//  - User changes theme, language, hotkey, etc.
// =====================================================

let settingsDebounce: ReturnType<typeof setTimeout> | null = null
let tabsDebounce: ReturnType<typeof setTimeout> | null = null

// Broadcast settings on every change (debounced 80ms to batch rapid updates)
settings.subscribe((value) => {
  if (settingsDebounce) clearTimeout(settingsDebounce)
  settingsDebounce = setTimeout(() => {
    emit('settings-sync', value).catch(() => {})
  }, 80)
})

// Broadcast prompt tabs on every change
promptTabs.subscribe((value) => {
  if (tabsDebounce) clearTimeout(tabsDebounce)
  tabsDebounce = setTimeout(() => {
    emit('tabs-sync', value).catch(() => {})
  }, 80)
})

// Respond to explicit sync requests from overlay (e.g. on overlay startup)
listen('request-sync', () => {
  emit('settings-sync', get(settings)).catch(() => {})
  emit('tabs-sync', get(promptTabs)).catch(() => {})
})

// Auto-start the integrated local LLM on launch if the user opted in.
// Fire-and-forget: a failure here must never block app startup.
{
  const s = get(settings)
  if (s.localAutoStart && (window as any).__TAURI_INTERNALS__) {
    import('./lib/local-llm')
      .then(({ startLocalLlm }) => startLocalLlm(s.providers.Local.model))
      .catch((e) => console.warn('Local LLM auto-start failed:', e))
  }
}

export default app
