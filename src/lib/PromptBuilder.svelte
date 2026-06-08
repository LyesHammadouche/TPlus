<script lang="ts">
  import { get } from "svelte/store";
  import {
    prompts,
    promptTabs,
    activeTabId,
    setActiveTab,
    addTab,
    renameTab,
    deleteTab,
    addPrompt,
    duplicatePrompt,
    deletePrompt,
    updatePrompt,
    movePrompt,
    currentView,
    currentLanguage,
    showToast,
  } from "../stores";
  import { t } from "../i18n";

  let selectedIndex = $prompts.length > 0 ? 0 : -1;
  let editTitle = selectedIndex >= 0 ? $prompts[selectedIndex].title : "";
  let editPrompt = selectedIndex >= 0 ? $prompts[selectedIndex].prompt : "";
  let statusMessage = "";
  let editingTabId: string | null = null;
  let editTabName = "";

  let _lastTabId = $activeTabId;
  $: if ($activeTabId !== _lastTabId) {
    _lastTabId = $activeTabId;
    const p = get(prompts);
    selectedIndex = p.length > 0 ? 0 : -1;
    if (p[selectedIndex]) {
      editTitle = p[selectedIndex].title;
      editPrompt = p[selectedIndex].prompt;
    } else {
      editTitle = "";
      editPrompt = "";
    }
  }

  function selectItem(index: number) {
    commitEdits();
    selectedIndex = index;
    if ($prompts[index]) {
      editTitle = $prompts[index].title;
      editPrompt = $prompts[index].prompt;
    }
    statusMessage = "";
  }

  function commitEdits() {
    if (selectedIndex >= 0 && selectedIndex < $prompts.length) {
      updatePrompt(selectedIndex, editTitle, editPrompt);
    }
  }

  function doAdd() {
    commitEdits();
    addPrompt("New Prompt", "");
    editTitle = "New Prompt";
    editPrompt = "";
    setTimeout(() => {
      selectedIndex = $prompts.length - 1;
      editTitle = $prompts[selectedIndex]?.title || "";
      editPrompt = $prompts[selectedIndex]?.prompt || "";
    }, 0);
  }

  function doDuplicate() {
    if (selectedIndex < 0) return;
    commitEdits();
    duplicatePrompt(selectedIndex);
    setTimeout(() => {
      selectedIndex = selectedIndex + 1;
      editTitle = $prompts[selectedIndex]?.title || "";
      editPrompt = $prompts[selectedIndex]?.prompt || "";
      showStatus(t($currentLanguage, "duplicated"));
    }, 0);
  }

  function doDelete() {
    if (selectedIndex < 0) return;
    deletePrompt(selectedIndex);
    setTimeout(() => {
      if ($prompts.length > 0) {
        selectedIndex = Math.min(selectedIndex, $prompts.length - 1);
        editTitle = $prompts[selectedIndex]?.title || "";
        editPrompt = $prompts[selectedIndex]?.prompt || "";
      } else {
        selectedIndex = -1;
        editTitle = "";
        editPrompt = "";
      }
      showStatus(t($currentLanguage, "deleted"));
    }, 0);
  }

  function doMoveUp() {
    if (selectedIndex <= 0) return;
    commitEdits();
    movePrompt(selectedIndex, selectedIndex - 1);
    selectedIndex--;
  }

  function doMoveDown() {
    if (selectedIndex < 0 || selectedIndex >= $prompts.length - 1) return;
    commitEdits();
    movePrompt(selectedIndex, selectedIndex + 1);
    selectedIndex++;
  }

  import { getCurrentWindow } from "@tauri-apps/api/window";

  function doSave() {
    commitEdits();
    showStatus(t($currentLanguage, "saved"));
    showToast(t($currentLanguage, "saved"));
  }

  async function doSaveExit() {
    commitEdits();
    showToast(t($currentLanguage, "saved"));
    await getCurrentWindow().hide();
  }

  function showStatus(msg: string) {
    statusMessage = msg;
    setTimeout(() => (statusMessage = ""), 2000);
  }

  // Tab management
  function doAddTab() {
    const name = "New Tab";
    addTab(name);
    showStatus(t($currentLanguage, "saved"));
  }

  function startRenameTab(tabId: string, currentName: string) {
    editingTabId = tabId;
    editTabName = currentName;
  }

  function finishRenameTab() {
    if (editingTabId && editTabName.trim()) {
      renameTab(editingTabId, editTabName.trim());
    }
    editingTabId = null;
    editTabName = "";
  }

  function doDeleteTab(tabId: string) {
    if ($promptTabs.length <= 1) return;
    deleteTab(tabId);
    showStatus(t($currentLanguage, "deleted"));
  }
</script>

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
    <button class="nav-tab" on:click={() => currentView.set("settings")}
      >Settings</button
    >
    <button class="nav-tab active">Prompts</button>
  </div>

  <div class="content">
    <!-- Tab Manager -->
    <div class="tab-manager">
      <div class="tab-list">
        {#each $promptTabs as tab}
          <div class="tab-chip" class:active={$activeTabId === tab.id}>
            {#if editingTabId === tab.id}
              <input
                class="tab-rename-input"
                type="text"
                bind:value={editTabName}
                on:blur={finishRenameTab}
                on:keydown={(e) => e.key === "Enter" && finishRenameTab()}
                autofocus
              />
            {:else}
              <button
                class="tab-chip-btn"
                class:active={$activeTabId === tab.id}
                on:click={() => setActiveTab(tab.id)}
                on:dblclick={() => startRenameTab(tab.id, tab.name)}
              >
                {tab.name}
              </button>
              {#if $promptTabs.length > 1}
                <button
                  class="tab-close"
                  on:click|stopPropagation={() => doDeleteTab(tab.id)}
                  title={t($currentLanguage, "deleteTab")}>×</button
                >
              {/if}
            {/if}
          </div>
        {/each}
        <button
          class="btn btn-secondary btn-sm tab-add-btn"
          on:click={doAddTab}
        >
          {t($currentLanguage, "addTab")}
        </button>
      </div>
    </div>

    <div class="separator"></div>

    <div class="builder-body">
      <!-- Left Sidebar -->
      <div class="sidebar">
        <div class="recipe-list">
          {#each $prompts as prompt, i}
            <button
              class="recipe-item"
              class:selected={i === selectedIndex}
              on:click={() => selectItem(i)}
            >
              <span class="recipe-title">{prompt.title}</span>
            </button>
          {/each}
          {#if $prompts.length === 0}
            <div class="recipe-empty text-muted">
              {t($currentLanguage, "addNew")} →
            </div>
          {/if}
        </div>

        <div class="sidebar-actions">
          <div class="btn-row">
            <button class="btn btn-accent btn-sm flex-1" on:click={doAdd}
              >{t($currentLanguage, "addNew")}</button
            >
            <button
              class="btn btn-secondary btn-sm flex-1"
              on:click={doDuplicate}>{t($currentLanguage, "duplicate")}</button
            >
          </div>
          <div class="btn-row">
            <button
              class="btn btn-secondary btn-icon btn-sm"
              on:click={doMoveUp}>▲</button
            >
            <button
              class="btn btn-secondary btn-icon btn-sm"
              on:click={doMoveDown}>▼</button
            >
            <button class="btn btn-secondary btn-sm flex-1" on:click={doDelete}
              >{t($currentLanguage, "remove")}</button
            >
          </div>
        </div>
      </div>

      <!-- Right Panel -->
      <div class="editor">
        <div class="section-label">{t($currentLanguage, "instructions")}</div>

        {#if selectedIndex >= 0}
          <label for="edit-title">{t($currentLanguage, "recipeTitle")}</label>
          <input id="edit-title" type="text" bind:value={editTitle} />

          <label for="edit-prompt">{t($currentLanguage, "systemPrompt")}</label>
          <textarea id="edit-prompt" bind:value={editPrompt} rows="6"
          ></textarea>

          <div class="char-count text-muted">
            {editPrompt.length}
            {t($currentLanguage, "chars")}
          </div>

          <div class="editor-actions">
            {#if statusMessage}
              <span class="status-msg">{statusMessage}</span>
            {/if}
            <div class="save-btns">
              <button class="btn btn-accent btn-sm" on:click={doSave}
                >{t($currentLanguage, "save")}</button
              >
              <button class="btn btn-secondary btn-sm" on:click={doSaveExit}
                >{t($currentLanguage, "saveExit")}</button
              >
            </div>
          </div>
        {:else}
          <div class="empty-state text-secondary">
            {t($currentLanguage, "addNew")} →
          </div>
        {/if}
      </div>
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

  /* Tab Manager */
  .tab-manager {
    padding: 12px 20px 0;
  }

  .tab-list {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
    align-items: center;
  }

  .tab-chip {
    display: flex;
    align-items: center;
    gap: 2px;
    border-radius: 16px;
    overflow: hidden;
    border: 1px solid var(--separator);
    transition: all 100ms ease;
  }

  .tab-chip.active {
    border-color: var(--accent);
  }

  .tab-chip-btn {
    font-family: "Inter", sans-serif;
    font-size: 11px;
    font-weight: 500;
    padding: 5px 10px;
    background: none;
    border: none;
    color: var(--text-secondary);
    cursor: pointer;
    white-space: nowrap;
    transition: all 100ms ease;
  }

  .tab-chip-btn:hover {
    color: var(--text-primary);
  }

  .tab-chip-btn.active {
    color: var(--accent);
    font-weight: 700;
  }

  .tab-close {
    font-size: 12px;
    background: none;
    border: none;
    color: var(--text-muted);
    cursor: pointer;
    padding: 2px 6px 2px 0;
    transition: color 100ms ease;
  }

  .tab-close:hover {
    color: #e55;
  }

  .tab-rename-input {
    font-size: 11px;
    padding: 4px 8px;
    width: 100px;
    border: none;
    border-radius: 14px;
    background: var(--bg-input);
    color: var(--text-primary);
    outline: none;
  }

  .tab-add-btn {
    font-size: 10px;
    padding: 4px 10px;
    border-radius: 14px;
  }

  .content {
    flex: 1;
    padding: 0 20px 16px;
    display: flex;
    flex-direction: column;
    min-height: 0;
  }

  .separator {
    margin: 8px 0;
  }

  .builder-body {
    display: flex;
    gap: 16px;
    flex: 1;
    min-height: 0;
  }

  /* Sidebar */
  .sidebar {
    width: 190px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    flex-shrink: 0;
  }

  .recipe-list {
    display: flex;
    flex-direction: column;
    gap: 2px;
    overflow-y: auto;
    max-height: 280px;
    border-radius: var(--radius-sm);
    background: var(--bg-secondary);
    padding: 4px;
  }

  .recipe-item {
    display: flex;
    align-items: center;
    padding: 7px 10px;
    background: none;
    border: none;
    border-radius: var(--radius-xs);
    color: var(--text-primary);
    font-family: "Inter", sans-serif;
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    transition: background 80ms ease;
    text-align: left;
    width: 100%;
    border-left: 3px solid transparent;
  }

  .recipe-item:hover {
    background: var(--bg-hover);
  }

  .recipe-item.selected {
    background: var(--bg-hover);
    border-left-color: var(--accent);
    font-weight: 600;
  }

  .recipe-title {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .recipe-empty {
    padding: 12px;
    text-align: center;
    font-size: 11px;
  }

  .sidebar-actions {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .btn-row {
    display: flex;
    gap: 4px;
  }

  .flex-1 {
    flex: 1;
  }

  /* Editor */
  .editor {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }

  .section-label {
    font-size: 10px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--accent);
    margin-bottom: 4px;
  }

  label {
    font-size: 11px;
    color: var(--text-secondary);
    margin-top: 4px;
  }

  input,
  textarea {
    font-size: 12px;
    padding: 7px 10px;
  }

  textarea {
    min-height: 100px;
    flex: 1;
  }

  .char-count {
    text-align: right;
    font-size: 10px;
  }

  .editor-actions {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-top: 4px;
  }

  .status-msg {
    font-size: 11px;
    font-weight: 600;
    color: var(--accent);
  }

  .save-btns {
    display: flex;
    gap: 6px;
    margin-left: auto;
  }

  .empty-state {
    display: flex;
    align-items: center;
    justify-content: center;
    flex: 1;
    font-size: 13px;
  }
</style>
