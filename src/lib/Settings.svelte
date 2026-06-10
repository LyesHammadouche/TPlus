<script lang="ts">
  import {
    settings,
    updateProvider,
    updateProviderConfig,
    setTheme,
    setLanguage,
    currentLanguage,
    showToast,
    currentView,
    setHistoryRetention,
    clearHistory,
  } from "../stores";
  import { t, LANGUAGE_LABELS, LANGUAGE_CODES } from "../i18n";
  import {
    PROVIDER_NAMES,
    PROVIDER_MODELS,
    type ProviderName,
    type Language,
    type HistoryRetention,
  } from "../types";
  import { callAI } from "../ai-client";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { enable as enableAutostart, disable as disableAutostart, isEnabled as isAutostartEnabled } from "@tauri-apps/plugin-autostart";
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import {
    getLocalLlmStatus,
    downloadLocalModel,
    startLocalLlm,
    stopLocalLlm,
  } from "./local-llm";
  import type { LocalLlmStatus, LocalLlmProgress } from "../types";

  let activeProvider: ProviderName = $settings.provider;
  let apiKey = $settings.providers[activeProvider].apiKey;
  let apiUrl = $settings.providers[activeProvider].apiUrl;
  let model = $settings.providers[activeProvider].model;
  let useCustomModel = !PROVIDER_MODELS[activeProvider]?.some((m: {id: string}) => m.id === model);
  let customModelId = useCustomModel ? model : "";
  let hotkey = $settings.hotkey;
  let mouseHotkey = $settings.mouseHotkey ?? "";
  let startWithWindows = $settings.startWithWindows;
  let startHidden = $settings.startHidden ?? true;
  let closeOnClickOutside = $settings.closeOnClickOutside ?? true;
  let isDark = $settings.theme === "dark";
  let lang: Language = $settings.language;
  let historyRetention: HistoryRetention =
    $settings.historyRetention ?? "never";
  let testStatus = "";

  // === Local LLM State ===
  let localAutoStart = $settings.localAutoStart ?? false;
  let localStatus: LocalLlmStatus = {
    status: "stopped",
    progress: 0,
    model: "",
    error: "",
    downloaded: false,
  };
  let localBusy = false;
  let localDownload: LocalLlmProgress | null = null;

  $: localStatusLabel =
    localStatus.status === "running" ? "🟢 Running"
    : localStatus.status === "starting" ? "⏳ Starting…"
    : localStatus.status === "downloading" ? "⬇ Downloading…"
    : localStatus.status === "error" ? "⚠ Error"
    : "⬤ Stopped";

  // Refresh status whenever the Local provider / selected model changes
  $: if (activeProvider === "Local" && model) refreshLocalStatus();

  async function refreshLocalStatus() {
    if (activeProvider !== "Local") return;
    try {
      localStatus = await getLocalLlmStatus(model);
    } catch {}
  }

  async function handleDownloadModel() {
    localBusy = true;
    localDownload = { phase: "model", downloaded: 0, total: 0, percent: 0 };
    try {
      await downloadLocalModel(model);
      showToast("Model downloaded");
    } catch (e) {
      showToast(`Download failed: ${String(e).substring(0, 60)}`, 4000);
    }
    localBusy = false;
    localDownload = null;
    await refreshLocalStatus();
  }

  async function toggleLocalLlm() {
    localBusy = true;
    try {
      if (localStatus.status === "running") {
        await stopLocalLlm();
      } else {
        localStatus = { ...localStatus, status: "starting" };
        await startLocalLlm(model);
      }
    } catch (e) {
      showToast(String(e).substring(0, 80), 4000);
    }
    localBusy = false;
    localDownload = null;
    await refreshLocalStatus();
  }

  onMount(() => {
    refreshLocalStatus();
    const statusPoll = setInterval(refreshLocalStatus, 3000);
    const unlisten = listen<LocalLlmProgress>("local-llm-progress", (e) => {
      localDownload = e.payload;
    });
    return () => {
      clearInterval(statusPoll);
      unlisten.then((f) => f());
    };
  });

  // === Shortcut Recorder State ===
  let isRecording = false;
  let recorderEl: HTMLButtonElement;

  /** Mapping of e.key values to Tauri shortcut tokens */
  const MODIFIER_KEYS = new Set([
    "Control", "Shift", "Alt", "Meta",
  ]);

  /** Convert a KeyboardEvent to a Tauri-compatible shortcut string */
  function keyEventToShortcut(e: KeyboardEvent): string | null {
    // Ignore lone modifier presses
    if (MODIFIER_KEYS.has(e.key)) return null;

    const parts: string[] = [];
    if (e.ctrlKey) parts.push("Ctrl");
    if (e.shiftKey) parts.push("Shift");
    if (e.altKey) parts.push("Alt");
    if (e.metaKey) parts.push("Super");

    // Require at least one modifier for safety
    if (parts.length === 0) return null;

    // Normalize key name to Tauri format
    let key = e.key;
    if (key === " ") key = "Space";
    else if (key.length === 1) key = key.toUpperCase();
    // Function keys, arrows, etc. are already capitalized (F1, ArrowUp, etc.)

    parts.push(key);
    return parts.join("+");
  }

  function handleRecorderKeydown(e: KeyboardEvent) {
    if (!isRecording) return;
    e.preventDefault();
    e.stopPropagation();

    const shortcut = keyEventToShortcut(e);
    if (shortcut) {
      hotkey = shortcut;
      isRecording = false;
      invoke("register_hotkey", { hotkey: shortcut }).catch((err) =>
        console.error("Failed to register hotkey:", err)
      );
    }
  }

  function toggleRecording() {
    isRecording = !isRecording;
    if (isRecording) {
      // Focus the recorder so it receives key events
      requestAnimationFrame(() => recorderEl?.focus());
    }
  }

  function handleRecorderBlur() {
    // Exit recording if the user clicks away
    isRecording = false;
  }

  // === Mouse Shortcut Recorder State ===
  let isMouseRecording = false;

  const MOUSE_BTN_LABELS: Record<string, string> = {
    MiddleClick: "Middle Click",
    XButton1: "Back",
    XButton2: "Forward",
  };

  function handleWindowMousedown(e: MouseEvent) {
    if (!isMouseRecording) return;

    let button: string | null = null;
    if (e.button === 1) button = "MiddleClick";
    else if (e.button === 3) button = "XButton1";
    else if (e.button === 4) button = "XButton2";
    else return;

    e.preventDefault();
    e.stopPropagation();

    const parts: string[] = [];
    if (e.ctrlKey) parts.push("Ctrl");
    if (e.shiftKey) parts.push("Shift");
    if (e.altKey) parts.push("Alt");
    parts.push(button);

    mouseHotkey = parts.join("+");
    isMouseRecording = false;
    invoke("register_mouse_hotkey", { hotkey: mouseHotkey }).catch((err) =>
      console.error("Failed to register mouse hotkey:", err)
    );
  }

  function toggleMouseRecording() {
    isMouseRecording = !isMouseRecording;
  }

  function clearMouseHotkey() {
    mouseHotkey = "";
    isMouseRecording = false;
    invoke("register_mouse_hotkey", { hotkey: "" }).catch((err) =>
      console.error("Failed to clear mouse hotkey:", err)
    );
  }

  $: mouseHotkeyParts = mouseHotkey ? mouseHotkey.split("+") : [];

  /** Parse current hotkey string into displayable parts */
  $: hotkeyParts = hotkey ? hotkey.split("+") : [];

  // Sync toggle state from the actual OS autostart registry on mount
  onMount(async () => {
    try {
      startWithWindows = await isAutostartEnabled();
      // Keep the store in sync with the real state
      settings.update(s => ({ ...s, startWithWindows }));
    } catch (e) {
      console.warn("Could not read autostart state:", e);
    }
  });

  function onProviderChange() {
    apiKey = $settings.providers[activeProvider].apiKey;
    apiUrl = $settings.providers[activeProvider].apiUrl;
    model = $settings.providers[activeProvider].model;
    useCustomModel = !PROVIDER_MODELS[activeProvider]?.some((m: {id: string}) => m.id === model);
    customModelId = useCustomModel ? model : "";
  }

  async function testConnection() {
    testStatus = t($currentLanguage, "testing");
    try {
      await callAI({
        provider: activeProvider,
        apiUrl,
        apiKey,
        model,
        systemPrompt: "test",
        userText: "Hi",
      });
      testStatus = t($currentLanguage, "connected");
    } catch (e: any) {
      testStatus = `${t($currentLanguage, "error")} ${e.message?.substring(0, 30) || ""}`;
    }
    setTimeout(() => (testStatus = ""), 3000);
  }

  async function save() {
    updateProvider(activeProvider);
    updateProviderConfig(activeProvider, "apiKey", apiKey);
    updateProviderConfig(activeProvider, "apiUrl", apiUrl);
    updateProviderConfig(activeProvider, "model", model);
    settings.update((s) => ({
      ...s,
      hotkey,
      mouseHotkey,
      startWithWindows,
      startHidden,
      closeOnClickOutside,
      localAutoStart,
    }));
    setTheme(isDark ? "dark" : "light");
    setLanguage(lang);

    // Actually enable/disable OS-level autostart
    try {
      if (startWithWindows) {
        await enableAutostart();
      } else {
        await disableAutostart();
      }
    } catch (e) {
      console.error("Failed to set autostart:", e);
      showToast("Autostart error — check permissions");
    }

    showToast(t($currentLanguage, "saved"));

    // Settings sync to overlay is handled automatically by main.ts
    // (it subscribes to all store changes and broadcasts via Tauri events)

    // Hide the main window after saving
    await getCurrentWindow().hide();
  }
</script>

<svelte:window on:mousedown={handleWindowMousedown} />

<div class="page">
  <!-- Nav Tabs -->
  <div class="nav-bar">
    <svg
      class="app-logo"
      viewBox="0 0 512 512"
      xmlns="http://www.w3.org/2000/svg"
    >
      <path
        fill="currentColor"
        d="M314.78,432h-41.12c-6.63,0-12-5.37-12-12v-30.92c0-19.64,11.03-37.46,28.36-46.7,32.44-17.29,54.52-51.45,54.52-90.77s-22-73.36-54.35-90.68c-17.42-9.33-28.54-27.23-28.54-46.99v-21.94c0-6.63,5.37-12,12-12h41.12c12,0,24-6,24-20s-12-20-24-20h-156c-12,0-24,6-24,20s12,20,24,20h52c6.63,0,12,5.37,12,12v18c0,21.54-11.89,41.18-30.74,51.61-31.66,17.52-53.09,51.25-53.09,90s22.3,73.82,55,91.02c17.58,9.25,28.83,27.23,28.83,47.09v30.27c0,6.63-5.37,12-12,12h-52c-12,0-24,6-24,20s12,20,24,20h156c12,0,24-6,24-20s-12-20-24-20ZM260.17,320.29c0,11.57-9.59,20.91-21.26,20.5-11.11-.4-19.76-9.87-19.76-20.99v-36.11c0-6.22-5.04-11.26-11.26-11.26h-36.6c-11.57,0-20.91-9.59-20.5-21.26s9.87-19.76,20.99-19.76h36.11c6.22,0,11.26-5.04,11.26-11.26v-36.6c0-11.57,9.59-20.91,21.26-20.5s19.76,9.87,19.76,20.99v36.11c0,6.22,5.04,11.26,11.26,11.26h36.11c11.12,0,20.59,8.65,20.99,19.76.41,11.67-8.92,21.26-20.5,21.26h-36.6c-6.22,0-11.26,5.04-11.26,11.26v36.6Z"
      />
    </svg>
    <button class="nav-tab active">Settings</button>
    <button class="nav-tab" on:click={() => currentView.set("builder")}
      >Prompts</button
    >
  </div>

  <div class="content">
    <!-- Provider Section -->
    <div class="section">
      <div class="section-label">{t($currentLanguage, "providerSettings")}</div>
      <div class="accent-bar"></div>

      <label>{t($currentLanguage, "activeProvider")}</label>
      <select bind:value={activeProvider} on:change={onProviderChange}>
        {#each PROVIDER_NAMES as p}
          <option value={p}>{p}</option>
        {/each}
      </select>

      {#if activeProvider !== "Local"}
        <label>{t($currentLanguage, "apiKey")}</label>
        <input type="password" bind:value={apiKey} placeholder="sk-..." />

        <label>{t($currentLanguage, "apiUrl")}</label>
        <input type="text" bind:value={apiUrl} />
      {/if}

      <label>{t($currentLanguage, "modelName")}</label>
      {#if PROVIDER_MODELS[activeProvider]?.length > 0}
        <select
          value={useCustomModel ? "__custom__" : model}
          on:change={(e) => {
            const v = e.currentTarget.value;
            if (v === "__custom__") {
              useCustomModel = true;
              customModelId = "";
              model = "";
            } else {
              useCustomModel = false;
              model = v;
            }
          }}
        >
          {#each PROVIDER_MODELS[activeProvider] as m}
            <option value={m.id}>{m.label}</option>
          {/each}
          <option value="__custom__">✏️ Custom model...</option>
        </select>
        {#if useCustomModel}
          <input
            type="text"
            bind:value={customModelId}
            on:input={() => { model = customModelId; }}
            placeholder="Enter custom model ID..."
            style="margin-top: 4px;"
          />
        {/if}
      {:else}
        <input type="text" bind:value={model} placeholder="Enter model ID..." />
      {/if}

      {#if activeProvider === "Local"}
        <div class="local-panel">
          <div class="local-status-row">
            <span class="local-status">{localStatusLabel}</span>
            {#if localStatus.downloaded}
              <button
                class="btn btn-secondary btn-sm"
                disabled={localBusy || localStatus.status === "downloading"}
                on:click={toggleLocalLlm}
              >
                {localStatus.status === "running" ? "Stop" : localBusy ? "Working…" : "Start"}
              </button>
            {/if}
          </div>

          {#if !localStatus.downloaded && localStatus.status !== "downloading"}
            <button class="btn btn-accent btn-sm" disabled={localBusy} on:click={handleDownloadModel}>
              Download Model
            </button>
            <span class="hint">Runs fully offline on this machine — no API key needed.</span>
          {/if}

          {#if localDownload && (localBusy || localStatus.status === "downloading")}
            <div class="progress-track">
              <div class="progress-fill" style="width: {localDownload.percent}%"></div>
            </div>
            <span class="hint">
              {localDownload.phase === "binary"
                ? "Downloading llama.cpp runtime"
                : "Downloading model"} — {localDownload.percent}%
            </span>
          {/if}

          {#if localStatus.status === "error" && localStatus.error}
            <span class="hint local-error">{localStatus.error}</span>
          {/if}

          <label class="toggle-row">
            <span>Start local model when TPlus launches</span>
            <input type="checkbox" class="toggle" bind:checked={localAutoStart} />
          </label>
        </div>
      {/if}
    </div>

    <div class="separator"></div>

    <!-- General Section -->
    <div class="section">
      <div class="section-label">{t($currentLanguage, "generalSettings")}</div>

      <label>{t($currentLanguage, "shortcutKey")}</label>
      <!-- Keypress Shortcut Recorder -->
      <button
        class="shortcut-recorder"
        class:recording={isRecording}
        bind:this={recorderEl}
        on:click={toggleRecording}
        on:keydown={handleRecorderKeydown}
        on:blur={handleRecorderBlur}
        type="button"
      >
        {#if isRecording}
          <span class="recorder-dot recording-dot"></span>
          <span class="recorder-label">Press your shortcut…</span>
        {:else}
          <span class="recorder-dot"></span>
          <span class="recorder-keys">
            {#each hotkeyParts as part, i}
              <span class="key-pill">{part}</span>
              {#if i < hotkeyParts.length - 1}
                <span class="key-plus">+</span>
              {/if}
            {/each}
          </span>
        {/if}
      </button>

      <label>Mouse Shortcut</label>
      <div class="mouse-recorder-row">
        <button
          class="shortcut-recorder"
          class:recording={isMouseRecording}
          on:click={toggleMouseRecording}
          type="button"
        >
          {#if isMouseRecording}
            <span class="recorder-dot recording-dot"></span>
            <span class="recorder-label">Click a mouse button…</span>
          {:else if mouseHotkey}
            <span class="recorder-dot" style="background: var(--accent);"></span>
            <span class="recorder-keys">
              {#each mouseHotkeyParts as part, i}
                <span class="key-pill">{MOUSE_BTN_LABELS[part] || part}</span>
                {#if i < mouseHotkeyParts.length - 1}
                  <span class="key-plus">+</span>
                {/if}
              {/each}
            </span>
          {:else}
            <span class="recorder-dot" style="opacity: 0.3;"></span>
            <span class="recorder-label" style="font-style: normal; color: var(--text-muted);">None</span>
          {/if}
        </button>
        {#if mouseHotkey && !isMouseRecording}
          <button class="btn btn-secondary btn-sm" on:click={clearMouseHotkey} title="Clear">
            ✕
          </button>
        {/if}
      </div>
      <span class="hint">Middle click, side buttons (Back / Forward), with optional Ctrl/Shift/Alt</span>

      <label>{t($currentLanguage, "language")}</label>
      <select bind:value={lang} on:change={() => setLanguage(lang)}>
        {#each LANGUAGE_CODES as l}
          <option value={l}>{LANGUAGE_LABELS[l]}</option>
        {/each}
      </select>

      <label class="toggle-row">
        <span>{t($currentLanguage, "startWithWindows")}</span>
        <input type="checkbox" class="toggle" bind:checked={startWithWindows} />
      </label>

      <label class="toggle-row">
        <span>{t($currentLanguage, "startHidden")}</span>
        <input type="checkbox" class="toggle" bind:checked={startHidden} />
      </label>

      <label class="toggle-row">
        <span>{t($currentLanguage, "closeOnClickOutside")}</span>
        <input
          type="checkbox"
          class="toggle"
          bind:checked={closeOnClickOutside}
        />
      </label>

      <label class="toggle-row">
        <span>{t($currentLanguage, "darkMode")}</span>
        <input
          type="checkbox"
          class="toggle"
          checked={$settings.theme === "dark"}
          on:change={(e) => {
            const checked = e.currentTarget.checked;
            isDark = checked;
            setTheme(checked ? "dark" : "light");
          }}
        />
      </label>

      <label>{t($currentLanguage, "historyRetention")}</label>
      <select
        bind:value={historyRetention}
        on:change={() => setHistoryRetention(historyRetention)}
      >
        <option value="1h">{t($currentLanguage, "retention1h")}</option>
        <option value="1d">{t($currentLanguage, "retention1d")}</option>
        <option value="never">{t($currentLanguage, "retentionNever")}</option>
      </select>

      <button
        class="btn btn-secondary btn-sm"
        style="margin-top: 4px;"
        on:click={() => {
          clearHistory();
          showToast(t($currentLanguage, "historyCleared"));
        }}
      >
        {t($currentLanguage, "clearHistory")}
      </button>
    </div>

    <!-- Actions -->
    <div class="actions">
      <button class="btn btn-accent full-width" on:click={save}>
        {t($currentLanguage, "saveReload")}
      </button>
      <button class="btn btn-secondary full-width" on:click={testConnection}>
        {testStatus || t($currentLanguage, "testConnection")}
      </button>
    </div>

    <!-- Version footer -->
    <div class="version-footer">
      TPlus v0.2.0
    </div>
  </div>
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    height: 100%;
    width: 100%;
  }

  .nav-bar {
    display: flex;
    gap: 2px;
    padding: 12px 16px 0;
    flex-shrink: 0;
  }

  .nav-tab {
    font-family: "Inter", sans-serif;
    font-size: 12px;
    font-weight: 500;
    color: var(--text-secondary);
    background: none;
    border: none;
    padding: 8px 16px;
    border-radius: var(--radius-xs) var(--radius-xs) 0 0;
    cursor: pointer;
    transition:
      background 100ms ease,
      color 100ms ease;
  }

  .nav-tab:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .nav-tab.active {
    background: var(--accent);
    color: var(--accent-text);
    font-weight: 600;
  }

  .content {
    flex: 1;
    padding: 16px 20px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    overflow-y: auto;
  }

  .section {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 0;
    position: relative;
  }

  .section-label {
    font-size: 10px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--accent);
    margin-bottom: 4px;
  }

  .accent-bar {
    position: absolute;
    left: -20px;
    top: 8px;
    bottom: 8px;
    width: 3px;
    background: var(--accent);
    border-radius: 2px;
  }

  label {
    margin-top: 4px;
    font-size: 11px;
    color: var(--text-secondary);
  }

  input,
  select {
    font-size: 12px;
    padding: 7px 10px;
  }

  .toggle-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 6px 0;
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
  }

  .separator {
    margin: 6px 0;
  }

  .actions {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-top: 8px;
  }

  .full-width {
    width: 100%;
  }

  /* === Shortcut Recorder Widget === */
  .shortcut-recorder {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 9px 14px;
    background: var(--bg-input);
    border: 2px solid transparent;
    border-radius: var(--radius-sm);
    cursor: pointer;
    font-family: "Inter", sans-serif;
    font-size: 13px;
    color: var(--text-primary);
    transition: border-color 200ms ease, background 150ms ease, box-shadow 200ms ease;
    outline: none;
    min-height: 40px;
  }

  .shortcut-recorder:hover {
    background: var(--bg-hover);
  }

  .shortcut-recorder:focus {
    border-color: var(--accent);
  }

  .shortcut-recorder.recording {
    border-color: var(--accent);
    background: var(--bg-secondary);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 25%, transparent);
    animation: recorderPulse 1.5s ease-in-out infinite;
  }

  @keyframes recorderPulse {
    0%, 100% { box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 20%, transparent); }
    50% { box-shadow: 0 0 0 6px color-mix(in srgb, var(--accent) 10%, transparent); }
  }

  .recorder-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--accent);
    flex-shrink: 0;
    opacity: 0.7;
  }

  .recording-dot {
    opacity: 1;
    animation: dotBlink 0.8s ease-in-out infinite alternate;
  }

  @keyframes dotBlink {
    from { opacity: 1; transform: scale(1); }
    to { opacity: 0.4; transform: scale(0.7); }
  }

  .recorder-label {
    font-size: 12px;
    font-weight: 500;
    color: var(--text-secondary);
    font-style: italic;
  }

  .recorder-keys {
    display: flex;
    align-items: center;
    gap: 4px;
    flex-wrap: wrap;
  }

  .key-pill {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    padding: 2px 8px;
    font-size: 11px;
    font-weight: 600;
    color: var(--text-primary);
    background: var(--bg-secondary);
    border: 1px solid var(--separator);
    border-radius: 5px;
    min-width: 24px;
    line-height: 1.4;
    letter-spacing: 0.02em;
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.06);
  }

  .key-plus {
    font-size: 10px;
    font-weight: 600;
    color: var(--text-muted);
  }

  .mouse-recorder-row {
    display: flex;
    gap: 6px;
    align-items: center;
  }

  .mouse-recorder-row .shortcut-recorder {
    flex: 1;
  }

  .hint {
    font-size: 10px;
    color: var(--text-muted);
    line-height: 1.4;
  }

  /* === Local LLM Panel === */
  .local-panel {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-top: 6px;
    padding: 10px 12px;
    background: var(--bg-input);
    border-radius: var(--radius-sm);
  }

  .local-status-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .local-status {
    font-size: 12px;
    font-weight: 500;
  }

  .local-error {
    color: #e5534b;
  }

  .progress-track {
    width: 100%;
    height: 6px;
    background: var(--bg-secondary);
    border-radius: 3px;
    overflow: hidden;
  }

  .progress-fill {
    height: 100%;
    background: var(--accent);
    border-radius: 3px;
    transition: width 200ms ease;
  }

  .version-footer {
    text-align: center;
    font-family: var(--font-mono);
    font-size: 10px;
    color: var(--text-muted);
    padding: 12px 0 4px;
    letter-spacing: 0.03em;
  }
</style>
