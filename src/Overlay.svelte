<script lang="ts">
  import { onMount, afterUpdate, tick } from "svelte";
  import {
    prompts,
    settings,
    currentProvider,
    currentLanguage,
    isLoading,
    showToast,
  } from "./stores";
  import { t } from "./i18n";
  import { callAI, countWords } from "./ai-client";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWindow, LogicalSize } from "@tauri-apps/api/window";

  let contentEl: HTMLElement;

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

  type OverlayState = "hidden" | "menu" | "loading" | "result" | "no-key";

  let state: OverlayState = "hidden";
  let selectedText = "";
  let resultText = "";
  let resultStats = {
    originalWords: 0,
    originalChars: 0,
    resultWords: 0,
    resultChars: 0,
  };
  let highlightIndex = -1;

  $: previewText = selectedText
    ? selectedText.length > 40
      ? selectedText.substring(0, 40) + "…"
      : selectedText
    : "No text captured";

  onMount(async () => {
    // Release builds on Windows vigorously sleep hidden Webviews.
    // IPC events ('tauri://focus', 'trigger-shortcut') are frequently dropped.
    // We implement a low-overhead Rust polling mechanism to guarantee wakeup.
    setInterval(async () => {
      try {
        const triggered = await invoke<boolean>("check_shortcut");
        if (triggered && state === "hidden") {
          await showOverlay();
        }
      } catch (err) {
        // Ignore polling errors during shutdown
      }
    }, 150); // 150ms is very responsive but low CPU

    // Keep original custom event as an instant fallback
    await listen("trigger-shortcut", async () => {
      if (state === "hidden") showOverlay();
    });

    // Close on click outside: when the overlay window loses focus, hide it
    await listen("tauri://blur", () => {
      if (state !== "hidden" && $settings.closeOnClickOutside) {
        hideOverlay();
      }
    });
  });

  let isCapturing = false;

  async function showOverlay() {
    if (isCapturing) return;
    isCapturing = true;

    try {
      if (!$currentProvider.apiKey) {
        state = "no-key";
        await invoke("show_overlay", { promptCount: $prompts.length }).catch(
          (err) => console.error("Show failed:", err),
        );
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
      } catch (err) {
        console.error("Capture failed:", err);
        showToast("Failed to capture text");
        state = "menu";
        highlightIndex = -1;
        await invoke("show_overlay", { promptCount: $prompts.length }).catch(
          (e) => console.error(e),
        );
      }
    } finally {
      isCapturing = false;
    }
  }

  function handleKeydown(e: KeyboardEvent) {
    if (state === "hidden") return;

    if (e.key === "Escape") {
      e.preventDefault();
      hideOverlay();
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
      }
    }
  }

  async function executePrompt(index: number) {
    if (!selectedText) return;
    const prompt = $prompts[index];
    if (!prompt) return;

    state = "loading";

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
    } catch (err: any) {
      showToast(`Error: ${err.message?.substring(0, 60)}`);
      hideOverlay();
    }
  }

  async function copyResult() {
    if (!resultText) return;

    try {
      await invoke("copy_to_clipboard", { text: resultText });
      showToast(t($currentLanguage, "copied"));
      hideOverlay();
    } catch (err) {
      console.error("Copy failed:", err);
      showToast("Failed to copy");
    }
  }

  async function hideOverlay() {
    state = "hidden";
    selectedText = "";
    resultText = "";
    highlightIndex = -1;
    try {
      await invoke("hide_overlay");
    } catch (err) {
      console.error("Hide failed:", err);
    }
  }
</script>

<svelte:window on:keydown={handleKeydown} />

{#if state !== "hidden"}
  <div class="overlay-content anim-scale-in" bind:this={contentEl}>
    {#if state === "menu"}
      <!-- Header -->
      <div class="header">
        <span class="section-header">{t($currentLanguage, "chooseAction")}</span
        >
      </div>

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
      </div>

      <div class="separator"></div>

      <!-- Footer -->
      <div class="footer">
        <span class="text-muted">{t($currentLanguage, "shortcuts")}</span>
      </div>
    {:else if state === "loading"}
      <div class="loading-state">
        <div class="loading-spinner"></div>
        <span>{$settings.provider} : {t($currentLanguage, "analyzing")}...</span
        >
      </div>
    {:else if state === "no-key"}
      <div class="header">
        <span class="section-header" style="color: var(--error);"
          >Configuration Required</span
        >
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
        <button class="btn btn-secondary full-width" on:click={hideOverlay}>
          Close
        </button>
      </div>
    {:else if state === "result"}
      <!-- Result Header -->
      <div class="header">
        <span class="section-header">{t($currentLanguage, "clickToCopy")}</span>
        <span class="header-sep">|</span>
        <span class="section-header">{t($currentLanguage, "escToCancel")}</span>
      </div>

      <!-- Stats -->
      <div class="stats text-secondary">
        {resultStats.originalWords}
        {t($currentLanguage, "words")} / {resultStats.originalChars} car. →
        {resultStats.resultWords}
        {t($currentLanguage, "words")} / {resultStats.resultChars} car.
      </div>

      <div class="separator"></div>

      <!-- Result Text -->
      <button class="result-text" on:click={copyResult}>
        {resultText}
      </button>

      <div class="separator"></div>

      <!-- Action -->
      <div class="result-actions">
        <button class="btn btn-accent full-width" on:click={copyResult}>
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
          {t($currentLanguage, "copy")}
        </button>
      </div>
    {/if}
  </div>
{/if}

<style>
  .overlay-content {
    width: 100%;
    min-height: 100vh;
    padding: 16px 0;
    display: flex;
    flex-direction: column;
    background: var(--bg-primary);
    border-radius: 0;
    overflow: hidden;
  }

  .header {
    padding: 0 20px 8px;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
  }

  .header-sep {
    color: var(--text-muted);
    font-size: 11px;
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
    padding: 8px 20px;
    background: none;
    border: none;
    color: var(--text-primary);
    font-family: "Inter", sans-serif;
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
    transition: background 80ms ease;
    text-align: left;
    width: 100%;
  }

  .menu-item:hover,
  .menu-item.highlighted {
    background: var(--bg-hover);
  }

  .menu-item:active {
    background: var(--accent);
    color: var(--accent-text);
  }

  .menu-item-shortcut {
    font-size: 10px;
    font-weight: 600;
    color: var(--text-muted);
    background: var(--bg-secondary);
    border-radius: 4px;
    padding: 2px 7px;
    min-width: 20px;
    text-align: center;
  }

  .menu-item:active .menu-item-shortcut {
    background: rgba(255, 255, 255, 0.2);
    color: var(--accent-text);
  }

  .separator {
    margin: 4px 20px;
  }

  .footer {
    padding: 8px 20px 0;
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

  .loading-spinner {
    width: 24px;
    height: 24px;
    border: 2px solid var(--separator);
    border-top-color: var(--accent);
    border-radius: 50%;
    animation: spin 600ms linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  .stats {
    text-align: center;
    font-size: 11px;
    padding: 0 20px;
  }

  .result-text {
    padding: 16px 20px;
    font-size: 14px;
    font-weight: 500;
    line-height: 1.6;
    text-align: center;
    color: var(--text-primary);
    cursor: pointer;
    background: none;
    border: none;
    font-family: "Inter", sans-serif;
    border-radius: var(--radius-sm);
    transition: background 100ms ease;
    max-height: 250px;
    overflow-y: auto;
    word-wrap: break-word;
    margin: 0 12px;
  }

  .result-text:hover {
    background: var(--bg-hover);
  }

  .result-actions {
    display: flex;
    gap: 8px;
    padding: 0 20px;
    margin-top: 8px;
  }

  .full-width {
    width: 100%;
  }
</style>
