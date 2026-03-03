<script lang="ts">
  import { aiResult, currentView, currentLanguage, selectedText, showToast } from '../stores'
  import { t } from '../i18n'
  import { callAI } from '../ai-client'
  import { settings, currentProvider, isLoading } from '../stores'

  function copyAndClose() {
    if ($aiResult) {
      navigator.clipboard.writeText($aiResult.text)
      showToast(t($currentLanguage, 'copied'))
    }
    currentView.set('menu')
    aiResult.set(null)
  }

  function replaceAndClose() {
    if ($aiResult) {
      navigator.clipboard.writeText($aiResult.text)
      showToast(t($currentLanguage, 'replaced'))
    }
    currentView.set('menu')
    aiResult.set(null)
  }

  async function retry() {
    if (!$aiResult) return
    // Re-call with the same prompt (we'd need to store the last prompt)
    // For now, just close and let user re-trigger
    aiResult.set(null)
    currentView.set('menu')
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      currentView.set('menu')
      aiResult.set(null)
    }
  }

  function clickText() {
    copyAndClose()
  }
</script>

<svelte:window on:keydown={handleKeydown} />

{#if $aiResult}
  <div class="result-overlay anim-fade-in" role="dialog">
    <div class="result card anim-scale-in">
      <!-- Header -->
      <div class="result-header">
        <span class="section-header">{t($currentLanguage, 'clickToCopy')}</span>
        <span class="header-sep">|</span>
        <span class="section-header">{t($currentLanguage, 'escToCancel')}</span>
      </div>

      <!-- Stats -->
      <div class="stats text-secondary">
        {$aiResult.originalWords} {t($currentLanguage, 'words')} / {$aiResult.originalChars} car.
        →
        {$aiResult.resultWords} {t($currentLanguage, 'words')} / {$aiResult.resultChars} car.
      </div>

      <div class="separator"></div>

      <!-- Result Text -->
      <button class="result-text" on:click={clickText}>
        {$aiResult.text}
      </button>

      <div class="separator"></div>

      <!-- Action Buttons -->
      <div class="result-actions">
        <button class="btn btn-accent flex-1" on:click={copyAndClose}>
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <rect x="9" y="9" width="13" height="13" rx="2" ry="2"></rect>
            <path d="M5 15H4a2 2 0 01-2-2V4a2 2 0 012-2h9a2 2 0 012 2v1"></path>
          </svg>
          {t($currentLanguage, 'copy')}
        </button>
        <button class="btn btn-secondary flex-1" on:click={replaceAndClose}>
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path d="M17 1l4 4-4 4"></path>
            <path d="M3 11V9a4 4 0 014-4h14"></path>
            <path d="M7 23l-4-4 4-4"></path>
            <path d="M21 13v2a4 4 0 01-4 4H3"></path>
          </svg>
          {t($currentLanguage, 'replace')}
        </button>
        <button class="btn btn-secondary flex-1" on:click={retry}>
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path d="M1 4v6h6"></path>
            <path d="M3.51 15a9 9 0 102.13-9.36L1 10"></path>
          </svg>
          {t($currentLanguage, 'retry')}
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .result-overlay {
    position: fixed;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(0,0,0,0.35);
    z-index: 50;
  }

  .result {
    width: 560px;
    max-width: 95vw;
    padding: 20px 28px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .result-header {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
  }

  .header-sep {
    color: var(--text-muted);
    font-size: 11px;
  }

  .stats {
    text-align: center;
    font-size: 11px;
  }

  .result-text {
    padding: 16px 8px;
    font-size: 14px;
    font-weight: 500;
    line-height: 1.7;
    text-align: center;
    color: var(--text-primary);
    cursor: pointer;
    background: none;
    border: none;
    font-family: 'Inter', sans-serif;
    border-radius: var(--radius-sm);
    transition: background 100ms ease;
    max-height: 300px;
    overflow-y: auto;
    word-wrap: break-word;
  }

  .result-text:hover {
    background: var(--bg-hover);
  }

  .separator {
    margin: 4px 0;
  }

  .result-actions {
    display: flex;
    gap: 8px;
    margin-top: 4px;
  }

  .flex-1 {
    flex: 1;
  }
</style>
