import { mount } from 'svelte'
import './app.css'
import Overlay from './Overlay.svelte'
import { syncSettings, syncPromptTabs } from './stores'
import { emit, listen } from '@tauri-apps/api/event'
import type { AppSettings, PromptTab } from './types'

const app = mount(Overlay, {
  target: document.getElementById('app')!,
})

// =====================================================
// CROSS-WEBVIEW SYNC: Overlay ← Main window
// =====================================================
// Listen for settings and tabs updates broadcast by the main window.
// This ensures the overlay always has fresh data regardless of
// how/when the user changes settings (provider switch, API key,
// custom local LLM URL, prompt edits, theme changes, etc.).
// =====================================================

listen<AppSettings>('settings-sync', (event) => {
  syncSettings(event.payload)
})

listen<PromptTab[]>('tabs-sync', (event) => {
  syncPromptTabs(event.payload)
})

// Request fresh data from the main window on startup.
// This handles the case where the overlay's localStorage is stale
// from a previous session (e.g. user changed provider last time
// but overlay wasn't shown to receive the event).
emit('request-sync').catch(() => {})

export default app
