<script lang="ts">
  import "./app.css";
  import { currentView, settings, needsPromptUpdate, applyPromptUpdate } from "./stores";
  import Settings from "./lib/Settings.svelte";
  import PromptBuilder from "./lib/PromptBuilder.svelte";
  import Toast from "./lib/Toast.svelte";
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { invoke } from "@tauri-apps/api/core";

  $: document.documentElement.setAttribute("data-theme", $settings.theme);

  onMount(async () => {
    try {
      await invoke("register_hotkey", { hotkey: $settings.hotkey });
    } catch (err) {
      console.error("Failed to register hotkey:", err);
    }

    if ($settings.mouseHotkey) {
      try {
        await invoke("register_mouse_hotkey", { hotkey: $settings.mouseHotkey });
      } catch (err) {
        console.error("Failed to register mouse hotkey:", err);
      }
    }

    await listen("navigate", (event) => {
      const view = event.payload as string;
      if (view === "settings") {
        currentView.set("settings");
      } else if (view === "builder") {
        currentView.set("builder");
      }
    });

    setInterval(async () => {
      try {
        const nav = await invoke<string | null>("check_nav");
        if (nav) {
          currentView.set(nav as "settings" | "builder");
        }
      } catch {
      }
    }, 500);
  });
</script>

<div id="app">
  {#if $needsPromptUpdate}
    <div class="update-overlay">
      <div class="update-dialog">
        <h2>New prompts available</h2>
        <p>The default prompts have been updated. What would you like to do?</p>
        <div class="update-actions">
          <button class="btn btn-primary" on:click={() => applyPromptUpdate('replace')}>
            Replace with new defaults
          </button>
          <button class="btn btn-secondary" on:click={() => applyPromptUpdate('keep')}>
            Keep my current prompts
          </button>
        </div>
      </div>
    </div>
  {:else if $currentView === "settings"}
    <Settings />
  {:else if $currentView === "builder"}
    <PromptBuilder />
  {/if}
  <Toast />
</div>

<style>
  #app {
    height: 100vh;
    width: 100vw;
    background: var(--bg-primary);
    overflow-y: auto;
  }

  .update-overlay {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.6);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 9999;
  }

  .update-dialog {
    background: var(--bg-secondary);
    border: 1px solid var(--border-color);
    border-radius: 12px;
    padding: 32px;
    max-width: 460px;
    width: 90%;
    text-align: center;
  }

  .update-dialog h2 {
    margin: 0 0 12px 0;
    color: var(--text-primary);
    font-size: 1.3rem;
  }

  .update-dialog p {
    margin: 0 0 24px 0;
    color: var(--text-secondary);
    font-size: 0.95rem;
  }

  .update-actions {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
</style>
