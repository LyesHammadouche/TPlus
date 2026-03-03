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
  } from "../stores";
  import { t, LANGUAGE_LABELS, LANGUAGE_CODES } from "../i18n";
  import { PROVIDER_NAMES, type ProviderName, type Language } from "../types";
  import { callAI } from "../ai-client";
  import { getCurrentWindow } from "@tauri-apps/api/window";

  let activeProvider: ProviderName = $settings.provider;
  let apiKey = $settings.providers[activeProvider].apiKey;
  let apiUrl = $settings.providers[activeProvider].apiUrl;
  let model = $settings.providers[activeProvider].model;
  let hotkey = $settings.hotkey;
  let startWithWindows = $settings.startWithWindows;
  let startHidden = $settings.startHidden ?? true;
  let closeOnClickOutside = $settings.closeOnClickOutside ?? true;
  let isDark = $settings.theme === "dark";
  let lang: Language = $settings.language;
  let testStatus = "";

  function onProviderChange() {
    apiKey = $settings.providers[activeProvider].apiKey;
    apiUrl = $settings.providers[activeProvider].apiUrl;
    model = $settings.providers[activeProvider].model;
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
      startWithWindows,
      startHidden,
      closeOnClickOutside,
    }));
    setTheme(isDark ? "dark" : "light");
    setLanguage(lang);
    showToast(t($currentLanguage, "saved"));
    // Hide the main window after saving
    await getCurrentWindow().hide();
  }
</script>

<div class="page">
  <!-- Nav Tabs -->
  <div class="nav-bar">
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

      <label>{t($currentLanguage, "apiKey")}</label>
      <input type="password" bind:value={apiKey} placeholder="sk-..." />

      <label>{t($currentLanguage, "apiUrl")}</label>
      <input type="text" bind:value={apiUrl} />

      <label>{t($currentLanguage, "modelName")}</label>
      <input type="text" bind:value={model} />
    </div>

    <div class="separator"></div>

    <!-- General Section -->
    <div class="section">
      <div class="section-label">{t($currentLanguage, "generalSettings")}</div>

      <label>{t($currentLanguage, "shortcutKey")}</label>
      <input type="text" bind:value={hotkey} placeholder="Ctrl+Shift+Alt+K" />

      <label>{t($currentLanguage, "language")}</label>
      <select bind:value={lang} on:change={() => setLanguage(lang)}>
        {#each LANGUAGE_CODES as l}
          <option value={l}>{LANGUAGE_LABELS[l]}</option>
        {/each}
      </select>

      <div class="toggle-row">
        <span>{t($currentLanguage, "startWithWindows")}</span>
        <input type="checkbox" class="toggle" bind:checked={startWithWindows} />
      </div>

      <div class="toggle-row">
        <span>Start Hidden</span>
        <input type="checkbox" class="toggle" bind:checked={startHidden} />
      </div>

      <div class="toggle-row">
        <span>Close on Click Outside</span>
        <input
          type="checkbox"
          class="toggle"
          bind:checked={closeOnClickOutside}
        />
      </div>

      <div class="toggle-row">
        <span>{t($currentLanguage, "darkMode")}</span>
        <input
          type="checkbox"
          class="toggle"
          bind:checked={isDark}
          on:change={() => setTheme(isDark ? "dark" : "light")}
        />
      </div>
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
</style>
