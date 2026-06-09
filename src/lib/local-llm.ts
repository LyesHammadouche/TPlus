import { invoke } from '@tauri-apps/api/core'
import type { LocalLlmStatus } from '../types'
import { showToast } from '../stores'

// Auto-stop the local llama.cpp server after this much idle time
const IDLE_TIMEOUT_MS = 5 * 60 * 1000
const IDLE_CHECK_INTERVAL_MS = 30 * 1000

let lastUsedAt = 0
let idleWatcher: ReturnType<typeof setInterval> | null = null

export async function getLocalLlmStatus(modelId?: string): Promise<LocalLlmStatus> {
    return invoke<LocalLlmStatus>('check_local_llm', { modelId: modelId ?? null })
}

export async function downloadLocalModel(modelId: string): Promise<void> {
    return invoke('download_model', { modelId })
}

export async function startLocalLlm(modelId: string): Promise<void> {
    return invoke('start_local_llm', { modelId })
}

export async function stopLocalLlm(): Promise<void> {
    return invoke('stop_local_llm')
}

export async function getLocalModelPath(): Promise<string> {
    return invoke<string>('get_local_model_path')
}

/** Mark the local LLM as used now, and arm the idle watcher. */
export function markLocalLlmUsed() {
    lastUsedAt = Date.now()
    if (idleWatcher) return
    idleWatcher = setInterval(async () => {
        if (!lastUsedAt || Date.now() - lastUsedAt < IDLE_TIMEOUT_MS) return
        lastUsedAt = 0
        try {
            const status = await getLocalLlmStatus()
            if (status.status === 'running') {
                await stopLocalLlm()
                showToast('Local model stopped (idle)')
            }
        } catch { }
    }, IDLE_CHECK_INTERVAL_MS)
}

/**
 * Make sure the local server is up before an AI call.
 * Starts it (downloading the runtime on first use) if it was stopped — e.g.
 * after an idle auto-stop. Throws if the model file is not downloaded yet.
 */
export async function ensureLocalLlm(modelId: string): Promise<void> {
    const status = await getLocalLlmStatus(modelId)
    if (status.status !== 'running') {
        if (!status.downloaded) {
            throw new Error('Local model not downloaded — open Settings → Local to download it')
        }
        await startLocalLlm(modelId)
    }
    markLocalLlmUsed()
}
