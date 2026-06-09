<script lang="ts">
  import { toastMessage } from '../stores'
</script>

{#if $toastMessage}
  <div class="toast anim-slide-up">
    <span>{$toastMessage}</span>
  </div>
{/if}

<style>
  .toast {
    position: fixed;
    bottom: 16px;
    left: 50%;
    transform: translateX(-50%);
    background: var(--accent);
    color: var(--accent-text);
    font-size: 12px;
    font-weight: 600;
    padding: 8px 20px;
    border-radius: 20px;
    z-index: 9999;
    box-shadow: var(--shadow);
    pointer-events: none;
  }
</style>
