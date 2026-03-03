<script lang="ts">
  import "./app.css";
  import { currentView, settings } from "./stores";
  import Settings from "./lib/Settings.svelte";
  import PromptBuilder from "./lib/PromptBuilder.svelte";
  import Toast from "./lib/Toast.svelte";
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";

  $: document.documentElement.setAttribute("data-theme", $settings.theme);

  onMount(async () => {
    await listen("navigate", (event) => {
      const view = event.payload as string;
      if (view === "settings") {
        currentView.set("settings");
      } else if (view === "builder") {
        currentView.set("builder");
      }
    });
  });
</script>

<div id="app">
  {#if $currentView === "settings"}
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
</style>
