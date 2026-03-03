<script lang="ts">
  import { prompts, currentView, selectedText, isLoading, aiResult, settings, currentLanguage, showToast, currentProvider } from '../stores'
  import { t } from '../i18n'
  import { callAI, countWords } from '../ai-client'
  import LanguageSelector from './LanguageSelector.svelte'

  let highlightIndex = -1

  // Preview text
  $: previewText = $selectedText
    ? ($selectedText.length > 40 ? $selectedText.substring(0, 40) + '…' : $selectedText)
    : 'Select text and press your shortcut...'

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      currentView.set('menu')
      return
    }
    if (e.key === 'ArrowDown') {
      e.preventDefault()
      highlightIndex = highlightIndex < $prompts.length - 1 ? highlightIndex + 1 : 0
    } else if (e.key === 'ArrowUp') {
      e.preventDefault()
      highlightIndex = highlightIndex > 0 ? highlightIndex - 1 : $prompts.length - 1
    } else if (e.key === 'Enter' && highlightIndex >= 0) {
      e.preventDefault()
      executePrompt(highlightIndex)
    } else {
      const num = parseInt(e.key)
      if (num >= 1 && num <= 9 && num <= $prompts.length) {
        executePrompt(num - 1)
      }
    }
  }

  async function executePrompt(index: number) {
    if (!$selectedText) {
      showToast('No text selected')
      return
    }
    const prompt = $prompts[index]
    if (!prompt) return

    const prov = $currentProvider
    if (!prov.apiKey) {
      currentView.set('settings')
      showToast('Please configure your API key first')
      return
    }

    isLoading.set(true)
    currentView.set('menu')

    try {
      const result = await callAI({
        provider: $settings.provider,
        apiUrl: prov.apiUrl,
        apiKey: prov.apiKey,
        model: prov.model,
        systemPrompt: prompt.prompt,
        userText: $selectedText,
      })

      aiResult.set({
        text: result,
        originalText: $selectedText,
        originalWords: countWords($selectedText),
        originalChars: $selectedText.length,
        resultWords: countWords(result),
        resultChars: result.length,
      })
      currentView.set('result')
    } catch (err: any) {
      showToast(`Error: ${err.message?.substring(0, 60)}`)
    } finally {
      isLoading.set(false)
    }
  }
</script>

<svelte:window on:keydown={handleKeydown} />

<div class="context-menu card anim-scale-in">
  <!-- Header -->
  <div class="header">
    <span class="section-header">{t($currentLanguage, 'chooseAction')}</span>
  </div>

  <!-- Preview -->
  <div class="preview text-secondary">
    {t($currentLanguage, 'preview', { text: previewText })}
  </div>

  <div class="separator"></div>

  <!-- Menu Items -->
  <div class="menu-items">
    {#each $prompts as prompt, i}
      <button
        class="menu-item"
        class:highlighted={highlightIndex === i}
        on:click={() => executePrompt(i)}
        on:mouseenter={() => highlightIndex = i}
        on:mouseleave={() => highlightIndex = -1}
      >
        <span class="menu-item-text">{prompt.title}</span>
        <span class="menu-item-shortcut">{i + 1}</span>
      </button>
      {#if i === 2 && $prompts.length > 3}
        <div class="separator"></div>
      {/if}
    {/each}
  </div>

  <!-- Footer -->
  <div class="separator"></div>
  <div class="footer">
    <span class="text-muted">{t($currentLanguage, 'shortcuts')}</span>
    <LanguageSelector />
  </div>
</div>

{#if $isLoading}
  <div class="loading-overlay anim-fade-in">
    <div class="loading-card card">
      <div class="loading-spinner"></div>
      <span>{$settings.provider} : {t($currentLanguage, 'analyzing')}...</span>
    </div>
  </div>
{/if}

<style>
  .context-menu {
    width: 300px;
    padding: 14px 0;
    display: flex;
    flex-direction: column;
  }

  .header {
    padding: 0 16px 6px;
  }

  .preview {
    padding: 0 16px 10px;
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
    padding: 7px 16px;
    background: none;
    border: none;
    color: var(--text-primary);
    font-family: 'Inter', sans-serif;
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
    padding: 1px 6px;
    min-width: 18px;
    text-align: center;
  }

  .menu-item:active .menu-item-shortcut {
    background: rgba(255,255,255,0.2);
    color: var(--accent-text);
  }

  .separator {
    margin: 4px 16px;
  }

  .footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 6px 16px 0;
  }

  /* Loading Overlay */
  .loading-overlay {
    position: fixed;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(0,0,0,0.3);
    z-index: 100;
  }

  .loading-card {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 16px 24px;
    font-size: 13px;
    font-weight: 500;
  }

  .loading-spinner {
    width: 18px;
    height: 18px;
    border: 2px solid var(--separator);
    border-top-color: var(--accent);
    border-radius: 50%;
    animation: spin 600ms linear infinite;
  }

  @keyframes spin {
    to { transform: rotate(360deg); }
  }
</style>
