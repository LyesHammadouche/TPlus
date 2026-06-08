<script lang="ts">
  import { settings, setLanguage, currentLanguage } from '../stores'
  import { LANGUAGE_LABELS, LANGUAGE_CODES } from '../i18n'
  import type { Language } from '../types'

  let open = false

  function select(lang: Language) {
    setLanguage(lang)
    open = false
  }

  function toggle() {
    open = !open
  }

  // Close on outside click
  function handleClickOutside(e: MouseEvent) {
    const target = e.target as HTMLElement
    if (!target.closest('.lang-selector')) {
      open = false
    }
  }
</script>

<svelte:window on:click={handleClickOutside} />

<div class="lang-selector">
  <button class="lang-btn" on:click|stopPropagation={toggle}>
    {LANGUAGE_LABELS[$currentLanguage].substring(0, 4)}
    <svg width="10" height="10" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5">
      <path d="M6 9l6 6 6-6" />
    </svg>
  </button>

  {#if open}
    <div class="lang-dropdown anim-scale-in">
      {#each LANGUAGE_CODES as lang}
        <button
          class="lang-option"
          class:active={$currentLanguage === lang}
          on:click|stopPropagation={() => select(lang)}
        >
          {LANGUAGE_LABELS[lang]}
          {#if $currentLanguage === lang}
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="var(--accent)" stroke-width="3">
              <path d="M5 13l4 4L19 7" />
            </svg>
          {/if}
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .lang-selector {
    position: relative;
  }

  .lang-btn {
    display: flex;
    align-items: center;
    gap: 3px;
    background: none;
    border: none;
    color: var(--text-secondary);
    font-family: 'Inter', sans-serif;
    font-size: 11px;
    font-weight: 500;
    cursor: pointer;
    padding: 4px 6px;
    border-radius: var(--radius-xs);
    transition: background 100ms ease;
  }

  .lang-btn:hover {
    background: var(--bg-hover);
  }

  .lang-dropdown {
    position: absolute;
    bottom: 100%;
    right: 0;
    margin-bottom: 4px;
    background: var(--bg-primary);
    border-radius: var(--radius-sm);
    box-shadow: var(--shadow-lg);
    overflow: hidden;
    min-width: 140px;
    z-index: 100;
  }

  .lang-option {
    display: flex;
    align-items: center;
    justify-content: space-between;
    width: 100%;
    background: none;
    border: none;
    color: var(--text-primary);
    font-family: 'Inter', sans-serif;
    font-size: 12px;
    padding: 8px 12px;
    cursor: pointer;
    transition: background 80ms ease;
  }

  .lang-option:hover {
    background: var(--bg-hover);
  }

  .lang-option.active {
    font-weight: 600;
  }
</style>
