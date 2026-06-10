import type { ProviderName } from './types'

// Detect if running inside Tauri
const IS_TAURI = !!(window as any).__TAURI_INTERNALS__

const STRICT_RULE = ' IMPORTANT: You are a direct text transformation API. You MUST output ONLY the final transformed raw text. Do NOT wrap your response in quotes, markdown blocks, or code blocks. Do NOT include ANY conversational text, greetings, explanations, or notes.'

interface AICallParams {
    provider: ProviderName
    apiUrl: string
    apiKey: string
    model: string
    systemPrompt: string
    userText: string
}

interface RefineAIParams {
    provider: ProviderName
    apiUrl: string
    apiKey: string
    model: string
    systemPrompt: string
    currentResult: string
    feedback: string
}

export async function callAI(params: AICallParams): Promise<string> {
    if (IS_TAURI) {
        return callAITauri(params)
    }
    return callAIBrowser(params)
}

// Local provider: make sure the bundled llama.cpp server is running
// (restarts it transparently after an idle auto-stop)
async function ensureLocalProvider(provider: ProviderName, model: string) {
    if (provider !== 'Local' || !IS_TAURI) return
    const { ensureLocalLlm } = await import('./lib/local-llm')
    await ensureLocalLlm(model)
}

// Tauri backend call (Rust handles HTTP)
async function callAITauri(params: AICallParams): Promise<string> {
    const { invoke } = await import('@tauri-apps/api/core')
    await ensureLocalProvider(params.provider, params.model)
    return invoke<string>('call_ai', {
        request: {
            provider: params.provider,
            api_url: params.apiUrl,
            api_key: params.apiKey,
            model: params.model,
            system_prompt: params.systemPrompt,
            user_text: params.userText,
        }
    })
}

// Browser fallback (fetch API directly — may hit CORS in some cases)
async function callAIBrowser(params: AICallParams): Promise<string> {
    const { provider, apiUrl, apiKey, model, systemPrompt, userText } = params
    const fullSystemPrompt = systemPrompt + STRICT_RULE

    let body: string
    let headers: Record<string, string>

    if (provider === 'Claude') {
        body = JSON.stringify({
            model,
            system: fullSystemPrompt,
            messages: [{ role: 'user', content: userText }],
            max_tokens: 4096,
            temperature: 0.5,
        })
        headers = {
            'x-api-key': apiKey,
            'anthropic-version': '2023-06-01',
            'content-type': 'application/json',
        }
    } else {
        body = JSON.stringify({
            model,
            messages: [
                { role: 'system', content: fullSystemPrompt },
                { role: 'user', content: userText },
            ],
            stream: false,
            temperature: 0.5,
        })
        headers = {
            'Authorization': `Bearer ${apiKey}`,
            'Content-Type': 'application/json; charset=utf-8',
        }
        if (provider === 'OpenRouter') {
            headers['HTTP-Referer'] = 'http://localhost'
            headers['X-Title'] = 'TPlus'
        }
    }

    const response = await fetch(apiUrl, { method: 'POST', headers, body })

    if (!response.ok) {
        const errorText = await response.text()
        throw new Error(`API Error ${response.status}: ${errorText.substring(0, 200)}`)
    }

    const data = await response.json()

    if (provider === 'Claude') {
        return data?.content?.[0]?.text || ''
    } else {
        return data?.choices?.[0]?.message?.content || ''
    }
}

export function countWords(text: string): number {
    const trimmed = text.trim().replace(/\s+/g, ' ')
    if (trimmed === '') return 0
    // Count CJK characters individually (each character is a "word")
    const cjk = trimmed.match(/[\u4e00-\u9fff\u3400-\u4dbf\uf900-\ufaff]/g)
    const withoutCjk = trimmed.replace(/[\u4e00-\u9fff\u3400-\u4dbf\uf900-\ufaff]/g, ' ').trim()
    const latinWords = withoutCjk === '' ? 0 : withoutCjk.split(/\s+/).length
    return (cjk?.length || 0) + latinWords
}

export async function refineAI(params: RefineAIParams): Promise<string> {
    if (IS_TAURI) {
        const { invoke } = await import('@tauri-apps/api/core')
        await ensureLocalProvider(params.provider, params.model)
        return invoke<string>('call_ai_refine', {
            request: {
                provider: params.provider,
                api_url: params.apiUrl,
                api_key: params.apiKey,
                model: params.model,
                system_prompt: params.systemPrompt,
                current_result: params.currentResult,
                feedback: params.feedback,
            }
        })
    }
    return refineAIBrowser(params)
}

async function refineAIBrowser(params: RefineAIParams): Promise<string> {
    const { provider, apiUrl, apiKey, model, systemPrompt, currentResult, feedback } = params
    const fullSystemPrompt = systemPrompt + STRICT_RULE

    let body: string
    let headers: Record<string, string>

    if (provider === 'Claude') {
        body = JSON.stringify({
            model,
            system: fullSystemPrompt,
            messages: [
                { role: 'user', content: currentResult },
                { role: 'assistant', content: currentResult },
                { role: 'user', content: feedback },
            ],
            max_tokens: 4096,
            temperature: 0.5,
        })
        headers = {
            'x-api-key': apiKey,
            'anthropic-version': '2023-06-01',
            'content-type': 'application/json',
        }
    } else {
        body = JSON.stringify({
            model,
            messages: [
                { role: 'system', content: fullSystemPrompt },
                { role: 'user', content: currentResult },
                { role: 'assistant', content: currentResult },
                { role: 'user', content: feedback },
            ],
            stream: false,
            temperature: 0.5,
        })
        headers = {
            'Authorization': `Bearer ${apiKey}`,
            'Content-Type': 'application/json; charset=utf-8',
        }
        if (provider === 'OpenRouter') {
            headers['HTTP-Referer'] = 'http://localhost'
            headers['X-Title'] = 'TPlus'
        }
    }

    const response = await fetch(apiUrl, { method: 'POST', headers, body })

    if (!response.ok) {
        const errorText = await response.text()
        throw new Error(`API Error ${response.status}: ${errorText.substring(0, 200)}`)
    }

    const data = await response.json()

    if (provider === 'Claude') {
        return data?.content?.[0]?.text || ''
    } else {
        return data?.choices?.[0]?.message?.content || ''
    }
}
