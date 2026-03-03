<script lang="ts">
  import {
    prompts,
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

  function selectItem(index: number) {
    // Save current edits before switching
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
    selectedIndex = $prompts.length; // Will be length after add
    editTitle = "New Prompt";
    editPrompt = "";
    // Need tick for store update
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

  function goBack() {
    commitEdits();
    currentView.set("menu");
  }
</script>

<div class="page">
  <!-- Nav Tabs -->
  <div class="nav-bar">
    <button class="nav-tab" on:click={() => currentView.set("settings")}
      >Settings</button
    >
    <button class="nav-tab active">Prompts</button>
  </div>

  <div class="content">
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
              >{t($currentLanguage, "delete")}</button
            >
          </div>
        </div>
      </div>

      <!-- Right Panel -->
      <div class="editor">
        <div class="section-label">{t($currentLanguage, "instructions")}</div>

        {#if selectedIndex >= 0}
          <label>{t($currentLanguage, "recipeTitle")}</label>
          <input type="text" bind:value={editTitle} />

          <label>{t($currentLanguage, "systemPrompt")}</label>
          <textarea bind:value={editPrompt} rows="6"></textarea>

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

  .content {
    flex: 1;
    padding: 16px 20px;
    display: flex;
    flex-direction: column;
    min-height: 0;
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
