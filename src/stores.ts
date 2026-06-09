import { writable, derived, get } from 'svelte/store'
import type { Prompt, AppSettings, AppView, AIResult, ProviderName, ThemeMode, Language, HistoryRetention, PromptHistoryEntry, PromptTab } from './types'
import { PROVIDER_DEFAULTS } from './types'

// === Helpers ===
function deepMerge(target: any, source: any) {
    if (typeof target !== 'object' || target === null) return source;
    if (typeof source !== 'object' || source === null) return target;

    Object.keys(source).forEach(key => {
        if (target[key] === undefined) {
            target[key] = source[key];
        } else if (typeof source[key] === 'object' && source[key] !== null) {
            deepMerge(target[key], source[key]);
        }
    });
    return target;
}

function loadFromStorage<T>(key: string, fallback: T): T {
    try {
        const raw = localStorage.getItem(key)
        if (!raw) return fallback;
        const parsed = JSON.parse(raw);
        return deepMerge(parsed, fallback);
    } catch {
        return fallback
    }
}

function saveToStorage(key: string, value: unknown) {
    try {
        localStorage.setItem(key, JSON.stringify(value))
    } catch { }
}

// === Default prompts ===
const DEFAULT_PROMPTS: Prompt[] = [
    { id: '1', title: '✨ Réécriture fluide', prompt: 'Rewrite this text. Make it concise, natural, and well-paced. Remove filler words, tighten phrasing, improve rhythm. Preserve the exact meaning and language. Output the rewritten text only, no explanations.' },
    { id: '2', title: '📝 Correction pro', prompt: 'Fix all errors in this text: spelling, grammar, punctuation, typos, subject-verb agreement, tense consistency. Keep the original style, tone, and language. Output the corrected text only.' },
    { id: '3', title: '🎯 Style percutant', prompt: 'Rewrite this text to be punchy and impactful. Use active voice, strong verbs, varied sentence lengths. Keep it professional. Preserve the original meaning and language. Output the rewritten text only.' },
    { id: '4', title: '🔍 Simplifier', prompt: 'Simplify this text. Break long sentences into shorter ones. Replace jargon with plain language. Remove unnecessary complexity but preserve all key information. Keep the original language. Output the simplified text only.' },
    { id: '5', title: '🇫🇷↔🇨🇳 FR⇄CN', prompt: 'Translate this text. If French → output Chinese (Simplified). If Chinese → output French. Translate naturally, not word-for-word. Match the original tone and register. Output the translation only.' },
    { id: '6', title: '🌍 EN/ES/FR', prompt: 'Translate this text: English → Spanish, Spanish → French, French → English, any other language → English. Translate naturally, not word-for-word. Match the original tone. Output the translation only.' },
    { id: '7', title: '📋 Mise en forme', prompt: 'Reformat this messy text into clean structure. Add line breaks, bullet points, or numbered lists where appropriate. Fix spacing, capitalization, and punctuation. Create clear paragraphs. Keep the original language. Output the formatted text only.' },
    { id: '8', title: '🗣️ Nettoyer vocal', prompt: 'This text was transcribed from speech. Clean it up: remove filler words (um, uh, like, you know), fix run-on sentences, add punctuation, create coherent paragraphs, remove false starts and repetitions. Preserve the speaker\'s meaning. Keep the original language. Output the cleaned text only.' },
    { id: '9', title: '⚖️ Formel ↔ Informel', prompt: 'Detect the register of this text. If it is casual/informal → rewrite it in formal register. If it is formal → rewrite it in casual/informal register. Preserve the meaning and language. Output the rewritten text only.' },
    { id: '10', title: '✂️ Réduire 50%', prompt: 'Shorten this text to approximately half its length. Keep every key point and essential detail. Remove redundancy and verbosity. Keep the original language. Output the shortened text only.' },
]

// === Prompt Tabs (Library) ===
const DEFAULT_TABS: PromptTab[] = [
    { id: 'tab-texte', name: 'Texte', prompts: DEFAULT_PROMPTS },
    { id: 'tab-ai-prompting', name: 'AI Prompting', prompts: [
        { id: 'p1', title: '🔧 Optimiser prompt', prompt: 'Rewrite this prompt to be precise and effective for an LLM. Add clear constraints, expected output format, and edge case handling. Remove any vagueness. Output the optimized prompt only.' },
        { id: 'p2', title: '🎭 Ajouter rôle', prompt: 'Add an expert persona/role definition at the beginning of this prompt. Specify domain expertise, key skills, and decision-making framework. Output the enhanced prompt only.' },
        { id: 'p3', title: '📦 Format sortie', prompt: 'Add strict output formatting instructions to this prompt: define structure (sections, headers), format (bullets, numbered list, paragraphs), length constraints, and what to include or exclude. Output the enhanced prompt only.' },
        { id: 'p4', title: '🧪 + Few-shot', prompt: 'Add 2-3 input/output examples to this prompt that demonstrate the desired behavior. Cover both typical cases and edge cases. Output the enhanced prompt only.' },
        { id: 'p5', title: '🔒 Contraintes', prompt: 'Add hard constraints to this prompt: what NOT to do, clear boundaries, and failure modes to avoid. Output the enhanced prompt only.' },
        { id: 'p6', title: '🔗 Chaîne de pensée', prompt: 'Add step-by-step reasoning instructions to this prompt so the LLM thinks through the problem before producing a final answer. Output the enhanced prompt only.' },
    ] },
    { id: 'tab-ai-meta', name: 'AI Meta', prompts: [
        { id: 'm1', title: '🔍 Analyser', prompt: 'Analyze this text. Identify: main thesis, key supporting points, logical structure, tone and register, biases or assumptions, strengths and weaknesses. Be concise. Use the same language as the input. Output the analysis only.' },
        { id: 'm2', title: '💡 Résumer', prompt: 'Summarize this text in 3 to 5 bullet points. Each bullet must capture one essential idea. Prioritize key arguments, data, and conclusions. Use the same language as the input. Output the bullet points only.' },
        { id: 'm3', title: '❓ Questions critiques', prompt: 'Generate 5 critical questions about this text that challenge assumptions, explore implications, and identify gaps in reasoning. Use the same language as the input. Output a numbered list only.' },
        { id: 'm4', title: '🔄 3 versions', prompt: 'Rewrite this text in three versions:\nVERSION 1 — Academic: scholarly language, precise terminology, complex structures.\nVERSION 2 — Casual: everyday conversational language, lighter tone.\nVERSION 3 — Ultra-concise: bare essentials, telegraphic style.\nPreserve all key information. Use the same language as the input.' },
        { id: 'm5', title: '🎯 Objectif & action', prompt: 'Extract from this text: what the author wants, from whom, why it matters, and what action is expected. Use the same language as the input. Output a structured list only.' },
        { id: 'm6', title: '🧩 Tableau comparatif', prompt: 'Extract all contrasting or comparable elements from this text. Output as a markdown table with columns: Item | Aspect A | Aspect B. Use the same language as the input.' },
    ] },
]

const DEFAULT_PROMPTS_VERSION = 2;

function loadTabs(): PromptTab[] {
    const storedVersion = parseInt(localStorage.getItem('mp_prompts_version') || '0', 10);

    try {
        const raw = localStorage.getItem('mp_prompt_tabs')
        if (raw) {
            const parsed = JSON.parse(raw) as PromptTab[];
            if (Array.isArray(parsed) && parsed.length > 0) {
                if (storedVersion < DEFAULT_PROMPTS_VERSION) {
                    needsPromptUpdate.set(true);
                }
                return parsed;
            }
        }
    } catch { }

    // Migration: if old mp_prompts exists, wrap them into the first tab
    try {
        const rawOld = localStorage.getItem('mp_prompts')
        if (rawOld) {
            const oldPrompts = JSON.parse(rawOld) as Prompt[];
            if (Array.isArray(oldPrompts) && oldPrompts.length > 0) {
                const migrated: PromptTab[] = [
                    { id: 'tab-texte', name: 'Texte', prompts: oldPrompts },
                    { id: 'tab-ai-prompting', name: 'AI Prompting', prompts: [] },
                    { id: 'tab-ai-meta', name: 'AI Meta', prompts: [] },
                ]
                localStorage.removeItem('mp_prompts')
                return migrated;
            }
        }
    } catch { }

    localStorage.setItem('mp_prompts_version', String(DEFAULT_PROMPTS_VERSION));
    return DEFAULT_TABS;
}

export const needsPromptUpdate = writable<boolean>(false);

export function applyPromptUpdate(mode: 'replace' | 'keep') {
    if (mode === 'replace') {
        promptTabs.set(DEFAULT_TABS);
        activeTabId.set(DEFAULT_TABS[0]?.id || 'tab-texte');
    }
    localStorage.setItem('mp_prompts_version', String(DEFAULT_PROMPTS_VERSION));
    needsPromptUpdate.set(false);
}

const storedTabs = loadTabs()
export const promptTabs = writable<PromptTab[]>(storedTabs)
promptTabs.subscribe(v => saveToStorage('mp_prompt_tabs', v))

const storedActiveTab = loadFromStorage<string>('mp_active_tab', storedTabs[0]?.id || 'tab-texte')
const validActiveTab = storedTabs.find(t => t.id === storedActiveTab) ? storedActiveTab : (storedTabs[0]?.id || 'tab-texte')
export const activeTabId = writable<string>(validActiveTab)
activeTabId.subscribe(v => saveToStorage('mp_active_tab', v))

// Derived: prompts for the active tab (backward compat)
export const prompts = derived([promptTabs, activeTabId], ([tabs, tabId]) => {
    const tab = tabs.find(t => t.id === tabId)
    return tab ? tab.prompts : (tabs[0]?.prompts || [])
})

let _nextId = Date.now()

// === Tab CRUD ===
export function addTab(name: string) {
    const id = 'tab-' + (++_nextId)
    promptTabs.update(tabs => [...tabs, { id, name, prompts: [] }])
    activeTabId.set(id)
}

export function renameTab(tabId: string, newName: string) {
    promptTabs.update(tabs => tabs.map(t => t.id === tabId ? { ...t, name: newName } : t))
}

export function deleteTab(tabId: string) {
    promptTabs.update(tabs => {
        const filtered = tabs.filter(t => t.id !== tabId)
        if (filtered.length === 0) return tabs; // Don't delete last tab
        return filtered
    })
    // Switch to first tab if active was deleted
    const tabs = get(promptTabs)
    const current = get(activeTabId)
    if (!tabs.find(t => t.id === current)) {
        activeTabId.set(tabs[0]?.id || '')
    }
}

export function setActiveTab(tabId: string) {
    activeTabId.set(tabId)
}

// === Prompt CRUD (within active tab) ===
function updateActiveTab(fn: (prompts: Prompt[]) => Prompt[]) {
    const currentTabId = get(activeTabId)
    promptTabs.update(tabs => tabs.map(tab => {
        if (tab.id === currentTabId) {
            return { ...tab, prompts: fn(tab.prompts) }
        }
        return tab
    }))
}

export function addPrompt(title = 'New Prompt', prompt = '') {
    updateActiveTab(list => [...list, { id: String(++_nextId), title, prompt }])
}

export function duplicatePrompt(index: number) {
    updateActiveTab(list => {
        if (index < 0 || index >= list.length) return list
        const copy = { ...list[index], id: String(++_nextId), title: list[index].title + ' (copy)' }
        const next = [...list]
        next.splice(index + 1, 0, copy)
        return next
    })
}

export function deletePrompt(index: number) {
    updateActiveTab(list => list.filter((_, i) => i !== index))
}

export function updatePrompt(index: number, title: string, prompt: string) {
    updateActiveTab(list => {
        const next = [...list]
        if (next[index]) {
            next[index] = { ...next[index], title, prompt }
        }
        return next
    })
}

export function movePrompt(from: number, to: number) {
    updateActiveTab(list => {
        if (from < 0 || from >= list.length || to < 0 || to >= list.length) return list
        const next = [...list]
        const [item] = next.splice(from, 1)
        next.splice(to, 0, item)
        return next
    })
}

// === Settings Store ===
const defaultSettings: AppSettings = {
    provider: 'DeepSeek',
    providers: {
        'Ollama': { name: 'Ollama', apiUrl: PROVIDER_DEFAULTS.Ollama.apiUrl, apiKey: '', model: PROVIDER_DEFAULTS.Ollama.model },
        'DeepSeek': { name: 'DeepSeek', apiUrl: PROVIDER_DEFAULTS.DeepSeek.apiUrl, apiKey: '', model: PROVIDER_DEFAULTS.DeepSeek.model },
        'Claude': { name: 'Claude', apiUrl: PROVIDER_DEFAULTS.Claude.apiUrl, apiKey: '', model: PROVIDER_DEFAULTS.Claude.model },
        'OpenAI': { name: 'OpenAI', apiUrl: PROVIDER_DEFAULTS.OpenAI.apiUrl, apiKey: '', model: PROVIDER_DEFAULTS.OpenAI.model },
        'OpenRouter': { name: 'OpenRouter', apiUrl: PROVIDER_DEFAULTS.OpenRouter.apiUrl, apiKey: '', model: PROVIDER_DEFAULTS.OpenRouter.model },
        'z.AI': { name: 'z.AI', apiUrl: PROVIDER_DEFAULTS['z.AI'].apiUrl, apiKey: '', model: PROVIDER_DEFAULTS['z.AI'].model },
        'Custom': { name: 'Custom', apiUrl: '', apiKey: '', model: '' },
    },
    hotkey: 'Ctrl+Shift+Alt+K',
    mouseHotkey: '',
    theme: 'dark',
    language: 'fr',
    startWithWindows: false,
    startHidden: true,
    closeOnClickOutside: true,
    historyRetention: 'never',
}

const storedSettings = loadFromStorage<AppSettings>('mp_settings', defaultSettings)
export const settings = writable<AppSettings>(storedSettings)
settings.subscribe(v => {
    saveToStorage('mp_settings', v)
    document.documentElement.setAttribute('data-theme', v.theme)
})

export function updateProvider(name: ProviderName) {
    settings.update(s => ({ ...s, provider: name }))
}

export function updateProviderConfig(name: ProviderName, key: 'apiKey' | 'apiUrl' | 'model', value: string) {
    settings.update(s => {
        const providers = { ...s.providers }
        providers[name] = { ...providers[name], [key]: value }
        return { ...s, providers }
    })
}

export function setTheme(theme: ThemeMode) {
    settings.update(s => ({ ...s, theme }))
}

export function setLanguage(lang: Language) {
    settings.update(s => ({ ...s, language: lang }))
}

// === Derived Stores ===
export const currentProvider = derived(settings, s => s.providers[s.provider])
export const currentLanguage = derived(settings, s => s.language)
export const currentTheme = derived(settings, s => s.theme)

// Cross-webview sync: overlay receives settings from main window
export function syncSettings(incoming: AppSettings) {
    settings.set(incoming)
}

// Cross-webview sync: overlay receives prompt tabs from main window
export function syncPromptTabs(incoming: PromptTab[]) {
    promptTabs.set(incoming)
}

// === App View ===
export const currentView = writable<AppView>('settings')

// === Selected Text ===
export const selectedText = writable<string>('')

// === AI Result ===
export const aiResult = writable<AIResult | null>(null)

// === Loading State ===
export const isLoading = writable<boolean>(false)

// === Toast ===
export const toastMessage = writable<string>('')
let toastTimer: ReturnType<typeof setTimeout>

export function showToast(message: string, duration = 2000) {
    toastMessage.set(message)
    clearTimeout(toastTimer)
    toastTimer = setTimeout(() => toastMessage.set(''), duration)
}

// === Prompt History ===
const MAX_HISTORY = 50

function loadHistory(): PromptHistoryEntry[] {
    try {
        const raw = localStorage.getItem('mp_prompt_history')
        if (raw) {
            const parsed = JSON.parse(raw)
            if (Array.isArray(parsed)) return parsed
        }
    } catch { }
    return []
}

export const promptHistory = writable<PromptHistoryEntry[]>(loadHistory())
promptHistory.subscribe(v => saveToStorage('mp_prompt_history', v))

// Auto-purge expired history entries on startup
function purgeExpiredHistory() {
    const s = get(settings)
    if (s.historyRetention === 'never') return
    const now = Date.now()
    const maxAge = s.historyRetention === '1h' ? 3600_000 : 86400_000
    promptHistory.update(list => list.filter(e => (now - e.timestamp) < maxAge))
}
purgeExpiredHistory()

export function addToHistory(entry: Omit<PromptHistoryEntry, 'timestamp'>) {
    promptHistory.update(list => {
        const newEntry: PromptHistoryEntry = { ...entry, timestamp: Date.now() }
        const updated = [newEntry, ...list]
        return updated.slice(0, MAX_HISTORY)
    })
}

export function clearHistory() {
    promptHistory.set([])
}

export function setHistoryRetention(retention: HistoryRetention) {
    settings.update(s => ({ ...s, historyRetention: retention }))
    // Immediately purge if switching to a shorter retention
    if (retention !== 'never') {
        const now = Date.now()
        const maxAge = retention === '1h' ? 3600_000 : 86400_000
        promptHistory.update(list => list.filter(e => (now - e.timestamp) < maxAge))
    }
}

// Derived: most recent history entry
export const lastHistoryEntry = derived(promptHistory, h => h.length > 0 ? h[0] : null)
