<script lang="ts">
  import { onMount, afterUpdate, tick } from "svelte";
  import {
    prompts,
    promptTabs,
    activeTabId,
    setActiveTab,
    settings,
    currentProvider,
    currentLanguage,
    showToast,
    addToHistory,
    lastHistoryEntry,
  } from "./stores";
  import { t } from "./i18n";
  import { callAI, refineAI, countWords } from "./ai-client";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWindow, LogicalSize } from "@tauri-apps/api/window";
  import { fade, fly } from "svelte/transition";

  // Each Tauri webview has its own document — apply theme here too
  $: document.documentElement.setAttribute("data-theme", $settings.theme);

  let contentEl: HTMLElement;

  function handleClickOutside(e: MouseEvent) {
    if (state === "hidden" || state === "loading") return;
    if (!$settings.closeOnClickOutside) return;
    if (!contentEl) return;
    if (e.target instanceof Node && contentEl.contains(e.target)) return;
    hideOverlay();
  }

  async function resizeToContent() {
    await tick();
    requestAnimationFrame(async () => {
      if (contentEl) {
        const h = contentEl.offsetHeight;
        if (h > 0) {
          await getCurrentWindow().setSize(new LogicalSize(420, h));
        }
      }
    });
  }

  afterUpdate(() => {
    if (state !== "hidden") {
      resizeToContent();
    }
  });

  type OverlayState = "hidden" | "menu" | "loading" | "result" | "no-key" | "error";

  let state: OverlayState = "hidden";
  let preLoadingState: "menu" | "result" = "menu";
  let selectedText = "";
  let resultText = "";
  let resultStats = {
    originalWords: 0,
    originalChars: 0,
    resultWords: 0,
    resultChars: 0,
  };
  let highlightIndex = -1;
  let showHistoryPopup = false;
  let errorMessage = "";
  let feedbackText = "";
  let refinementCount = 0;
  let lastSystemPrompt = "";
  let customPrompt = "";

  $: previewText = selectedText
    ? selectedText.length > 40
      ? selectedText.substring(0, 40) + "…"
      : selectedText
    : "No text captured";

  let shortcutInterval: ReturnType<typeof setInterval>;

  onMount(async () => {
    shortcutInterval = setInterval(async () => {
      try {
        const triggered = await invoke<boolean>("check_shortcut");
        if (triggered && !isCapturing) {
          if (state === "hidden") {
            showOverlay();
          } else {
            recaptureAndBringToFront();
          }
        }
      } catch (err) {
      }
    }, 300);

    await listen("trigger-shortcut", async () => {
      if (isCapturing) return;
      if (state === "hidden") {
        showOverlay();
      } else {
        recaptureAndBringToFront();
      }
    });

    // Cross-webview sync is handled in overlay.ts (entry point)
    // It subscribes to settings-sync and tabs-sync events globally,
    // covering ALL scenarios: provider changes, API keys, custom URLs, etc.

    return () => {
      clearInterval(shortcutInterval);
    };
  });

  let isCapturing = false;
  let capturePromise: Promise<void> | null = null;

  async function recaptureAndBringToFront() {
    if (isCapturing) return;
    isCapturing = true;
    try {
      selectedText = await invoke<string>("capture_selection");
      state = "menu";
      highlightIndex = -1;
      showHistoryPopup = false;
      feedbackText = "";
      resultText = "";
      errorMessage = "";
      await invoke("show_overlay", { promptCount: $prompts.length });
    } catch (err) {
      console.error("Recapture failed:", err);
    } finally {
      isCapturing = false;
    }
  }

  async function showOverlay() {
    if (isCapturing || capturePromise) return;
    isCapturing = true;
    capturePromise = (async () => {
    showHistoryPopup = false;

    try {
      if (!$currentProvider.apiKey && $settings.provider !== 'Ollama') {
        state = "no-key";
        await invoke("show_overlay", { promptCount: $prompts.length }).catch(
          (err) => console.error("Show failed:", err),
        );
        await getCurrentWindow().center();
        return;
      }

      try {
        selectedText = await invoke<string>("capture_selection");

        if (!selectedText || selectedText.trim().length === 0) {
          showToast("No text selected");
        }

        state = "menu";
        highlightIndex = -1;
        await invoke("show_overlay", { promptCount: $prompts.length });
        await getCurrentWindow().center();
      } catch (err) {
        console.error("Capture failed:", err);
        showToast("Failed to capture text");
        state = "menu";
        highlightIndex = -1;
        await invoke("show_overlay", { promptCount: $prompts.length }).catch(
          (e) => console.error(e),
        );
        await getCurrentWindow().center();
      }
    } finally {
      isCapturing = false;
      capturePromise = null;
    }
    })();
  }

  function handleKeydown(e: KeyboardEvent) {
    if (state === "hidden") return;

    if (e.key === "Escape") {
      e.preventDefault();
      if (showHistoryPopup) {
        showHistoryPopup = false;
      } else {
        hideOverlay();
      }
      return;
    }

    const tag = (e.target as HTMLElement)?.tagName;
    if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return;

    if (state === "result" && e.key === "Backspace") {
      e.preventDefault();
      backToMenu();
      return;
    }

    if (state === "menu") {
      if (e.key === "ArrowDown") {
        e.preventDefault();
        highlightIndex =
          highlightIndex < $prompts.length - 1 ? highlightIndex + 1 : 0;
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        highlightIndex =
          highlightIndex > 0 ? highlightIndex - 1 : $prompts.length - 1;
      } else if (e.key === "Enter" && highlightIndex >= 0) {
        e.preventDefault();
        executePrompt(highlightIndex);
      } else {
        const num = parseInt(e.key);
        if (num >= 1 && num <= 9 && num <= $prompts.length) {
          executePrompt(num - 1);
        }
      }
    } else if (state === "result") {
      if (e.key === "Enter" || e.key === " ") {
        e.preventDefault();
        copyResult();
      } else if (e.key === "1") {
        e.preventDefault();
        copyResult();
      } else if (e.key === "2") {
        e.preventDefault();
        replaceResult();
      }
    }
  }

  let lastPromptTitle = "";

  async function executePrompt(index: number) {
    if (!selectedText) return;
    const prompt = $prompts[index];
    if (!prompt) return;

    state = "loading";
    preLoadingState = "menu";
    lastPromptTitle = prompt.title;
    lastSystemPrompt = prompt.prompt;
    feedbackText = "";
    refinementCount = 0;

    try {
      const result = await callAI({
        provider: $settings.provider,
        apiUrl: $currentProvider.apiUrl,
        apiKey: $currentProvider.apiKey,
        model: $currentProvider.model,
        systemPrompt: prompt.prompt,
        userText: selectedText,
      });

      resultText = result;
      resultStats = {
        originalWords: countWords(selectedText),
        originalChars: selectedText.length,
        resultWords: countWords(result),
        resultChars: result.length,
      };
      state = "result";

      addToHistory({
        promptTitle: lastPromptTitle,
        input: selectedText,
        output: result,
      });
    } catch (err: any) {
      const msg = err?.message || err?.toString() || "Unknown error";
      // Show error IN the overlay so the user can actually read it
      errorMessage = msg.length > 200 ? msg.substring(0, 200) + "…" : msg;
      state = "error";
    }
  }

  async function executeCustomPrompt() {
    if (!selectedText || !customPrompt.trim()) return;
    const promptText = customPrompt.trim();

    state = "loading";
    preLoadingState = "menu";
    lastPromptTitle = "✎ " + promptText.substring(0, 30);
    lastSystemPrompt = promptText;
    feedbackText = "";
    refinementCount = 0;
    customPrompt = "";

    try {
      const result = await callAI({
        provider: $settings.provider,
        apiUrl: $currentProvider.apiUrl,
        apiKey: $currentProvider.apiKey,
        model: $currentProvider.model,
        systemPrompt: promptText,
        userText: selectedText,
      });

      resultText = result;
      resultStats = {
        originalWords: countWords(selectedText),
        originalChars: selectedText.length,
        resultWords: countWords(result),
        resultChars: result.length,
      };
      state = "result";

      addToHistory({
        promptTitle: lastPromptTitle,
        input: selectedText,
        output: result,
      });
    } catch (err: any) {
      const msg = err?.message || err?.toString() || "Unknown error";
      errorMessage = msg.length > 200 ? msg.substring(0, 200) + "…" : msg;
      state = "error";
    }
  }

  async function copyResult() {
    if (!resultText) return;

    try {
      await invoke("copy_to_clipboard", { text: resultText });
      showToast(t($currentLanguage, "copied"));
      hideOverlay(false);
    } catch (err) {
      console.error("Copy failed:", err);
      showToast("Failed to copy");
    }
  }

  async function replaceResult() {
    if (!resultText) return;

    try {
      await invoke("copy_to_clipboard", { text: resultText });
      showToast(t($currentLanguage, "replaced"));
      await invoke("hide_overlay");
      state = "hidden";
      selectedText = "";
      resultText = "";
      highlightIndex = -1;
      showHistoryPopup = false;
      await invoke("paste_in_source");
    } catch (err) {
      console.error("Replace failed:", err);
      showToast("Failed to replace");
    }
  }

  async function backToMenu() {
    resultText = "";
    errorMessage = "";
    feedbackText = "";
    refinementCount = 0;
    state = "menu";
    highlightIndex = -1;
    try {
      await invoke("show_overlay", { promptCount: $prompts.length });
    } catch (err) {
      console.error("show_overlay failed:", err);
    }
  }

  function handleBackClick(e: MouseEvent) {
    e.stopPropagation();
    backToMenu();
  }

  async function refineResult() {
    if (!feedbackText.trim() || !resultText) return;

    state = "loading";
    preLoadingState = "result";

    try {
      const result = await refineAI({
        provider: $settings.provider,
        apiUrl: $currentProvider.apiUrl,
        apiKey: $currentProvider.apiKey,
        model: $currentProvider.model,
        systemPrompt: lastSystemPrompt,
        currentResult: resultText,
        feedback: feedbackText.trim(),
      });

      resultText = result;
      resultStats = {
        originalWords: resultStats.originalWords,
        originalChars: resultStats.originalChars,
        resultWords: countWords(result),
        resultChars: result.length,
      };
      refinementCount++;
      feedbackText = "";
      state = "result";
    } catch (err: any) {
      const msg = err?.message || err?.toString() || "Unknown error";
      errorMessage = msg.length > 200 ? msg.substring(0, 200) + "…" : msg;
      state = "error";
    }
  }

  async function copyLastHistory() {
    if ($lastHistoryEntry) {
      try {
        await invoke("copy_to_clipboard", { text: $lastHistoryEntry.output });
        showToast(t($currentLanguage, "copied"));
        showHistoryPopup = false;
      } catch (err) {
        console.error("Copy failed:", err);
      }
    }
  }

  async function hideOverlay(restoreClipboard = true) {
    state = "hidden";
    selectedText = "";
    resultText = "";
    highlightIndex = -1;
    showHistoryPopup = false;
    if (restoreClipboard) {
      try {
        await invoke("restore_clipboard");
      } catch (err) {
      }
    }
    try {
      await invoke("hide_overlay");
    } catch (err) {
      console.error("Hide failed:", err);
    }
  }
</script>

<svelte:window on:keydown={handleKeydown} on:click={handleClickOutside} />

{#if state !== "hidden"}
  <div class="window-wrapper" bind:this={contentEl}>
    <div class="overlay-content anim-scale-in">
      {#if state === "loading"}
        <div class="loading-overlay">
          <div class="loading-spinner"></div>
          <span class="loading-label">{lastPromptTitle || $settings.provider}</span>
        </div>
      {/if}

      {#if state === "menu" || (state === "loading" && preLoadingState === "menu")}
        <div class="view-container" in:fly={{ y: 6, duration: 150 }}>
          <!-- Header -->
          <div class="header">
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
            <span class="section-header">{t($currentLanguage, "chooseAction")}</span>
            <div class="header-actions">
              <button
                class="icon-btn"
                class:has-history={$lastHistoryEntry !== null}
                on:click={() => (showHistoryPopup = !showHistoryPopup)}
                title={t($currentLanguage, "history")}
              >
                <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                  <path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/>
                  <path d="M3 3v5h5"/>
                  <path d="M12 7v5l4 2"/>
                </svg>
              </button>
              <button
                class="icon-btn"
                on:click={() => hideOverlay()}
                title={t($currentLanguage, "close")}
              >
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
                  <path d="M18 6L6 18M6 6l12 12"/>
                </svg>
              </button>
            </div>
          </div>

          <!-- History Popup -->
          {#if showHistoryPopup}
            <div class="history-popup anim-slide-up">
              {#if $lastHistoryEntry}
                <div class="history-label">{t($currentLanguage, "lastResult")}</div>
                <div class="history-prompt-title">
                  {$lastHistoryEntry.promptTitle}
                </div>
                <div class="history-preview">
                  {$lastHistoryEntry.output.length > 120
                    ? $lastHistoryEntry.output.substring(0, 120) + "…"
                    : $lastHistoryEntry.output}
                </div>
                <button
                  class="btn btn-accent btn-sm history-copy-btn"
                  on:click={copyLastHistory}
                >
                  {t($currentLanguage, "copy")}
                </button>
              {:else}
                <div class="history-empty">{t($currentLanguage, "noHistory")}</div>
              {/if}
            </div>
            <div class="separator"></div>
          {/if}

          <!-- Tab Bar -->
          {#if $promptTabs.length > 1}
            <div class="tab-bar">
              {#each $promptTabs as tab}
                <button
                  class="tab-pill"
                  class:active={$activeTabId === tab.id}
                  on:click={() => setActiveTab(tab.id)}
                >
                  {tab.name}
                </button>
              {/each}
            </div>
          {/if}

          <!-- Preview -->
          <div class="preview text-secondary">
            {t($currentLanguage, "preview", { text: previewText })}
          </div>

          <div class="separator"></div>

          <!-- Menu Items -->
          <div class="menu-items">
            {#each $prompts as prompt, i}
              <button
                class="menu-item"
                class:highlighted={highlightIndex === i}
                on:click={() => executePrompt(i)}
                on:mouseenter={() => (highlightIndex = i)}
                on:mouseleave={() => (highlightIndex = -1)}
              >
                <span class="menu-item-text">{prompt.title}</span>
                <span class="menu-item-shortcut">{i + 1}</span>
              </button>
              {#if i === 2 && $prompts.length > 3}
                <div class="separator"></div>
              {/if}
            {/each}
            {#if $prompts.length === 0}
              <div class="menu-empty text-secondary">
                {t($currentLanguage, "addNew")} →
              </div>
            {/if}
          </div>

          <div class="separator"></div>

          <!-- Custom Prompt Input -->
          <div class="custom-prompt-row">
            <input
              class="custom-prompt-input"
              type="text"
              placeholder={t($currentLanguage, "customPromptPlaceholder")}
              bind:value={customPrompt}
              on:keydown={(e) => { if (e.key === "Enter" && customPrompt.trim() && selectedText) { e.preventDefault(); executeCustomPrompt(); } }}
            />
            <button
              class="btn btn-refine btn-sm"
              on:click={executeCustomPrompt}
              disabled={!customPrompt.trim() || !selectedText}
            >
              →
            </button>
          </div>

          <div class="separator"></div>

          <!-- Footer -->
          <div class="footer">
            <span class="text-muted">{$settings.hotkey} {t($currentLanguage, "shortcuts")}</span>
          </div>
        </div>
      {:else if state === "no-key"}
        <div class="view-container" in:fly={{ y: 6, duration: 150 }}>
          <div class="header">
            <span class="section-header" style="color: var(--error);"
              >Configuration Required</span
            >
            <button
              class="icon-btn"
              style="margin-left: auto;"
              on:click={() => hideOverlay()}
              title={t($currentLanguage, "close")}
            >
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
                <path d="M18 6L6 18M6 6l12 12"/>
              </svg>
            </button>
          </div>
          <div class="separator"></div>
          <div class="loading-state" style="text-align: center; gap: 8px;">
            <svg
              width="24"
              height="24"
              viewBox="0 0 24 24"
              fill="none"
              stroke="var(--error)"
              stroke-width="2"
              style="margin-bottom: 8px;"
            >
              <circle cx="12" cy="12" r="10"></circle>
              <line x1="12" y1="8" x2="12" y2="12"></line>
              <line x1="12" y1="16" x2="12.01" y2="16"></line>
            </svg>
            <span
              style="font-size: 14px; font-weight: 600; color: var(--text-primary);"
              >API Key Missing</span
            >
            <span
              style="font-size: 12px; color: var(--text-secondary); line-height: 1.5;"
              >Please open the main Settings window<br />and configure your {$settings.provider}
              API key.</span
            >
          </div>
          <div class="separator"></div>
          <div class="result-actions">
            <button class="btn btn-secondary full-width" on:click={() => hideOverlay()}>
              Close
            </button>
          </div>
        </div>
      {:else if state === "error"}
        <div class="view-container" in:fly={{ y: 6, duration: 150 }}>
          <div class="header">
            <span class="section-header" style="color: var(--error);"
              >Error</span
            >
            <button
              class="icon-btn"
              style="margin-left: auto;"
              on:click={() => hideOverlay()}
              title={t($currentLanguage, "close")}
            >
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
                <path d="M18 6L6 18M6 6l12 12"/>
              </svg>
            </button>
          </div>
          <div class="separator"></div>
          <div class="loading-state" style="text-align: center; gap: 8px;">
            <svg
              width="24"
              height="24"
              viewBox="0 0 24 24"
              fill="none"
              stroke="var(--error)"
              stroke-width="2"
              style="margin-bottom: 8px;"
            >
              <circle cx="12" cy="12" r="10"></circle>
              <line x1="15" y1="9" x2="9" y2="15"></line>
              <line x1="9" y1="9" x2="15" y2="15"></line>
            </svg>
            <span
              style="font-size: 14px; font-weight: 600; color: var(--text-primary);"
              >{$settings.provider} Request Failed</span
            >
            <span
              style="font-size: 11px; color: var(--text-secondary); line-height: 1.5; word-break: break-word; max-width: 360px;"
            >{errorMessage}</span
            >
          </div>
          <div class="separator"></div>
          <div class="result-actions" style="gap: 6px;">
            <button class="btn btn-accent" style="flex:1;" on:click={backToMenu}>
              {t($currentLanguage, "retry")}
            </button>
            <button class="btn btn-secondary" style="flex:1;" on:click={() => hideOverlay()}>
              {t($currentLanguage, "close")}
            </button>
          </div>
        </div>
      {:else if state === "result" || (state === "loading" && preLoadingState === "result")}
        <div class="view-container" in:fly={{ y: 6, duration: 150 }}>
          <!-- Result Header -->
          <div class="header">
            <button
              class="icon-btn"
              on:click={handleBackClick}
              title={t($currentLanguage, "back")}
            >
              <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <path d="M19 12H5M12 19l-7-7 7-7"/>
              </svg>
            </button>
            <span class="prompt-title" style="margin-left: auto; margin-right: auto;">{lastPromptTitle}</span>
            <button
              class="icon-btn"
              on:click={() => hideOverlay()}
              title={t($currentLanguage, "close")}
            >
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
                <path d="M18 6L6 18M6 6l12 12"/>
              </svg>
            </button>
          </div>

          <!-- Stats -->
          <div class="stats text-secondary">
            {resultStats.originalWords}
            {t($currentLanguage, "words")} / {resultStats.originalChars} {t($currentLanguage, "charsShort")} →
            {resultStats.resultWords}
            {t($currentLanguage, "words")} / {resultStats.resultChars} {t($currentLanguage, "charsShort")}
          </div>

          <div class="separator"></div>

          <!-- Result Text -->
          <button class="result-text" on:click={copyResult}>
            {resultText}
          </button>

          <div class="separator"></div>

          <!-- Feedback Row -->
          <div class="feedback-row">
            <input
              class="feedback-input"
              type="text"
              placeholder={t($currentLanguage, "refinePlaceholder")}
              bind:value={feedbackText}
              on:keydown={(e) => { if (e.key === "Enter" && feedbackText.trim()) { e.preventDefault(); refineResult(); } }}
            />
            <button
              class="btn btn-refine btn-sm"
              on:click={refineResult}
              disabled={!feedbackText.trim()}
            >
              {#if refinementCount > 0}
                {t($currentLanguage, "refine")} (×{refinementCount})
              {:else}
                {t($currentLanguage, "refine")}
              {/if}
            </button>
          </div>

          <div class="separator"></div>

          <!-- Action -->
          <div class="result-actions">
            <button class="btn btn-accent" on:click={copyResult}>
              <svg
                width="14"
                height="14"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
              >
                <rect x="9" y="9" width="13" height="13" rx="2" ry="2"></rect>
                <path d="M5 15H4a2 2 0 01-2-2V4a2 2 0 012-2h9a2 2 0 012 2v1"></path>
              </svg>
              {t($currentLanguage, "copy")} <span style="font-size: 9px; opacity: 0.8; margin-left: 2px;">[1]</span>
            </button>
            <button class="btn btn-secondary" on:click={replaceResult}>
              <svg
                width="14"
                height="14"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
              >
                <path d="M17 3a2.828 2.828 0 114 4L7.5 20.5 2 22l1.5-5.5L17 3z"></path>
              </svg>
              {t($currentLanguage, "replace")} <span style="font-size: 9px; opacity: 0.6; margin-left: 2px;">[2]</span>
            </button>
          </div>
        </div>
      {/if}
    </div>
  </div>
{/if}

<style>
  .view-container {
    display: flex;
    flex-direction: column;
    width: 100%;
    height: auto;
  }

  .overlay-content {
    width: 100%;
    min-height: auto;
    padding: 14px 0;
    display: flex;
    flex-direction: column;
    background: var(--bg-elevated);
    border-radius: var(--radius);
    border: 1px solid var(--border-strong);
    box-shadow: var(--shadow-lg), var(--edge-highlight);
    overflow: hidden;
    position: relative;
    box-sizing: border-box;
  }

  .loading-overlay {
    position: absolute;
    inset: 0;
    background: color-mix(in srgb, var(--bg-elevated) 78%, transparent);
    backdrop-filter: blur(8px);
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 16px;
    z-index: 100;
  }

  .loading-label {
    font-family: var(--font-mono);
    font-size: 10px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.1em;
    color: var(--text-muted);
  }

  .header {
    padding: 0 20px 8px;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
  }

  .header-actions {
    margin-left: auto;
    display: flex;
    gap: 4px;
    align-items: center;
  }

  .prompt-title {
    font-size: 12px;
    font-weight: 600;
    color: var(--text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 200px;
    text-align: center;
  }

  .icon-btn {
    background: none;
    border: none;
    width: 28px;
    height: 28px;
    color: var(--text-muted);
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    transition: color var(--dur) var(--ease), background var(--dur) var(--ease);
    flex-shrink: 0;
    border-radius: var(--radius-xs);
  }

  .icon-btn:hover {
    color: var(--text-primary);
    background: var(--bg-hover);
  }

  .icon-btn.has-history {
    color: var(--accent);
  }

  /* History popup */
  .history-popup {
    margin: 0 16px 8px;
    padding: 10px 14px;
    background: var(--bg-secondary);
    border: 1px solid var(--separator);
    border-radius: var(--radius-sm);
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .history-label {
    font-family: var(--font-mono);
    font-size: 9px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.1em;
    color: var(--accent);
  }

  .history-prompt-title {
    font-size: 11px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .history-preview {
    font-size: 11px;
    color: var(--text-secondary);
    line-height: 1.4;
    word-break: break-word;
  }

  .history-copy-btn {
    align-self: flex-end;
    margin-top: 4px;
  }

  .history-empty {
    font-size: 11px;
    color: var(--text-muted);
    text-align: center;
    padding: 4px 0;
  }

  /* Tab bar */
  .tab-bar {
    display: flex;
    gap: 2px;
    padding: 4px 16px 8px;
    overflow-x: auto;
    flex-shrink: 0;
  }

  .tab-pill {
    font-family: var(--font-sans);
    font-size: 11px;
    font-weight: 500;
    padding: 4px 12px;
    border-radius: var(--radius-xs);
    border: 1px solid transparent;
    background: none;
    color: var(--text-secondary);
    cursor: pointer;
    white-space: nowrap;
    transition: background var(--dur) var(--ease), color var(--dur) var(--ease), border-color var(--dur) var(--ease);
  }

  .tab-pill:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .tab-pill.active {
    background: var(--accent-soft);
    color: var(--accent);
    border-color: color-mix(in srgb, var(--accent) 30%, transparent);
    font-weight: 600;
  }

  .preview {
    padding: 0 20px 12px;
    font-size: 11px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .menu-items {
    display: flex;
    flex-direction: column;
    padding: 4px 0;
  }

  .menu-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 10px 14px;
    margin: 1px 12px;
    width: calc(100% - 24px);
    border-radius: var(--radius-sm);
    background: none;
    border: none;
    color: var(--text-primary);
    font-family: var(--font-sans);
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
    transition: background var(--dur-fast) var(--ease), color var(--dur-fast) var(--ease);
    text-align: left;
    box-sizing: border-box;
  }

  .menu-item:hover,
  .menu-item.highlighted {
    background: var(--bg-hover);
  }

  .menu-item:active {
    background: var(--accent-soft);
    color: var(--accent);
  }

  .menu-item-shortcut {
    font-family: var(--font-mono);
    font-size: 10px;
    font-weight: 500;
    color: var(--text-muted);
    background: none;
    border: 1px solid var(--separator);
    border-radius: 4px;
    padding: 1px 6px;
    min-width: 20px;
    text-align: center;
    transition: color var(--dur-fast) var(--ease), border-color var(--dur-fast) var(--ease);
  }

  .menu-item:hover .menu-item-shortcut,
  .menu-item.highlighted .menu-item-shortcut {
    color: var(--text-secondary);
    border-color: var(--border-strong);
  }

  .menu-item:active .menu-item-shortcut {
    color: var(--accent);
    border-color: color-mix(in srgb, var(--accent) 35%, transparent);
  }

  .menu-empty {
    padding: 16px 20px;
    text-align: center;
    font-size: 12px;
  }

  .custom-prompt-row {
    display: flex;
    gap: 6px;
    padding: 0 16px;
    align-items: center;
  }

  .custom-prompt-input {
    flex: 1;
    font-family: var(--font-sans);
    font-size: 12px;
    padding: 6px 10px;
    background: var(--bg-input);
    border: 1px solid var(--separator);
    border-radius: var(--radius-sm);
    color: var(--text-primary);
    outline: none;
    transition: border-color var(--dur) var(--ease), box-shadow var(--dur) var(--ease);
  }

  .custom-prompt-input:focus {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }

  .custom-prompt-input::placeholder {
    color: var(--text-muted);
  }

  .separator {
    margin: 4px 20px;
  }

  .footer {
    padding: 8px 20px 0;
  }

  .footer .text-muted {
    font-family: var(--font-mono);
    font-size: 9.5px;
    letter-spacing: 0.02em;
  }

  .loading-state {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 16px;
    padding: 40px 20px;
    font-size: 13px;
    font-weight: 500;
  }

  /* Minimal three-dot pulse: the div is the center dot, pseudos are the sides */
  .loading-spinner {
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: var(--accent);
    position: relative;
    animation: dotPulse 1.1s var(--ease) infinite;
    animation-delay: 165ms;
    animation-fill-mode: backwards;
  }

  .loading-spinner::before,
  .loading-spinner::after {
    content: '';
    position: absolute;
    top: 0;
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: var(--accent);
    animation: dotPulse 1.1s var(--ease) infinite;
    animation-fill-mode: backwards;
  }

  .loading-spinner::before {
    left: -11px;
    animation-delay: 0ms;
  }

  .loading-spinner::after {
    left: 11px;
    animation-delay: 330ms;
  }

  @keyframes dotPulse {
    0%, 100% {
      opacity: 0.25;
      transform: scale(0.8);
    }
    40% {
      opacity: 1;
      transform: scale(1);
    }
  }

  .stats {
    text-align: center;
    font-family: var(--font-mono);
    font-size: 10px;
    letter-spacing: 0.02em;
    padding: 0 20px;
  }

  .result-text {
    padding: 14px 16px;
    font-size: 13.5px;
    font-weight: 400;
    line-height: 1.65;
    text-align: left;
    color: var(--text-primary);
    cursor: pointer;
    background: none;
    border: none;
    font-family: var(--font-sans);
    border-radius: var(--radius-sm);
    transition: background var(--dur) var(--ease);
    max-height: 250px;
    overflow-y: auto;
    word-wrap: break-word;
    margin: 0 12px;
  }

  .result-text:hover {
    background: var(--bg-secondary);
  }

  .result-actions {
    display: flex;
    gap: 8px;
    padding: 0 20px;
    margin-top: 8px;
  }

  .result-actions .btn {
    flex: 1;
  }

  .feedback-row {
    display: flex;
    gap: 6px;
    padding: 0 20px;
    align-items: center;
  }

  .feedback-input {
    flex: 1;
    font-family: var(--font-sans);
    font-size: 12px;
    padding: 6px 10px;
    background: var(--bg-input);
    border: 1px solid var(--separator);
    border-radius: var(--radius-sm);
    color: var(--text-primary);
    outline: none;
    transition: border-color var(--dur) var(--ease), box-shadow var(--dur) var(--ease);
  }

  .feedback-input:focus {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }

  .feedback-input::placeholder {
    color: var(--text-muted);
  }

  .btn-refine {
    background: var(--accent);
    color: var(--accent-text);
    font-family: var(--font-sans);
    font-size: 11px;
    font-weight: 600;
    padding: 6px 12px;
    border: none;
    border-radius: var(--radius-sm);
    cursor: pointer;
    white-space: nowrap;
    transition: background var(--dur) var(--ease), opacity var(--dur) var(--ease), transform var(--dur) var(--ease);
  }

  .btn-refine:hover:not(:disabled) {
    background: var(--accent-hover);
    transform: scale(1.01);
  }

  .btn-refine:active:not(:disabled) {
    transform: scale(0.98);
  }

  .btn-refine:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .full-width {
    width: 100%;
  }
</style>
