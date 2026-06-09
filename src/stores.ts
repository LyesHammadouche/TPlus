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
    { id: '1', title: 'Rewrite', prompt: 'Rewrite the given text to flow naturally. Tighten phrasing, remove filler words, and improve rhythm and pacing. Preserve the exact meaning, tone, and language. If the text is already well written, make only minimal refinements. Output the result only, no explanations.' },
    { id: '2', title: 'Proofread', prompt: 'Correct all errors in the given text: spelling, grammar, punctuation, typos, agreement, and tense consistency. Do not rephrase or alter style, tone, or language. If the text contains no errors, return it unchanged. Output the result only, no explanations.' },
    { id: '3', title: 'Punch Up', prompt: 'Rewrite the given text to be punchy and impactful. Use active voice, strong verbs, and varied sentence lengths. Remain professional — no hype or exaggeration. Preserve the meaning and language. Output the result only, no explanations.' },
    { id: '4', title: 'Simplify', prompt: 'Simplify the given text. Split long sentences, replace jargon with plain language, and remove unnecessary complexity while preserving every key piece of information. Keep the original language. If a technical term has no plain equivalent, keep it and clarify it briefly in context. Output the result only, no explanations.' },
    { id: '5', title: 'FR ⇄ CN', prompt: 'Translate the given text. If it is French, output Simplified Chinese. If it is Chinese, output French. If it is any other language, translate it to French. Translate idiomatically, not word-for-word, matching the original tone and register. Keep proper nouns, code, and untranslatable terms as-is. Output the result only, no explanations.' },
    { id: '6', title: 'EN ▹ ES ▹ FR', prompt: 'Translate the given text following this rotation: English to Spanish, Spanish to French, French to English, any other language to English. Translate idiomatically, not word-for-word, matching the original tone and register. Keep proper nouns, code, and untranslatable terms as-is. Output the result only, no explanations.' },
    { id: '7', title: 'Structure', prompt: 'Reformat the given text into a clean, readable structure. Add paragraphs, line breaks, bullet points, or numbered lists where they aid comprehension. Fix spacing, capitalization, and punctuation. Do not add, remove, or rewrite content, and keep the original language. Output the result only, no explanations.' },
    { id: '8', title: 'Clean Transcript', prompt: 'The given text is a raw speech transcription. Clean it: remove filler words (um, uh, like, you know), false starts, and repetitions; fix run-on sentences; add punctuation; and organize coherent paragraphs. Preserve the speaker\'s meaning, voice, and language. Output the result only, no explanations.' },
    { id: '9', title: 'Flip Register', prompt: 'Detect the register of the given text. If it is casual or informal, rewrite it in a formal register. If it is formal, rewrite it in a casual, conversational register. If the register is mixed, treat the dominant one as the source. Preserve the meaning and language. Output the result only, no explanations.' },
    { id: '10', title: 'Halve', prompt: 'Condense the given text to roughly half its length. Keep every key point, fact, and essential detail; cut redundancy, hedging, and verbosity. Preserve the tone and language. If the text is too short to halve meaningfully, tighten it as much as possible without losing information. Output the result only, no explanations.' },
]

// === Prompt Tabs (Library) ===
const DEFAULT_TABS: PromptTab[] = [
    { id: 'tab-texte', name: 'Text', prompts: DEFAULT_PROMPTS },
    { id: 'tab-ai-prompting', name: 'Prompt Craft', prompts: [
        { id: 'p1', title: 'Optimize', prompt: 'The given text is an LLM prompt. Rewrite it to be precise and effective: state the task unambiguously, add clear constraints, specify the expected output format, and handle likely edge cases. Remove vagueness and redundancy while preserving the original intent. Output the result only, no explanations.' },
        { id: 'p2', title: 'Add Persona', prompt: 'The given text is an LLM prompt. Prepend an expert persona definition suited to its task: domain expertise, key skills, and decision-making framework. Integrate it naturally and keep the rest of the prompt intact. Output the result only, no explanations.' },
        { id: 'p3', title: 'Define Output', prompt: 'The given text is an LLM prompt. Add strict output formatting instructions: structure (sections, headers), format (bullets, numbered lists, paragraphs, or tables), length constraints, and what to include or exclude. Choose a format that fits the task and keep the rest of the prompt intact. Output the result only, no explanations.' },
        { id: 'p4', title: 'Add Examples', prompt: 'The given text is an LLM prompt. Append 2-3 input/output examples that demonstrate the desired behavior, covering at least one typical case and one edge case. Make the examples concrete and consistent with the prompt\'s instructions. Output the result only, no explanations.' },
        { id: 'p5', title: 'Add Constraints', prompt: 'The given text is an LLM prompt. Add hard constraints: what must NOT be done, clear boundaries on scope, and failure modes to avoid. State them as explicit rules and keep the rest of the prompt intact. Output the result only, no explanations.' },
        { id: 'p6', title: 'Add Reasoning', prompt: 'The given text is an LLM prompt. Add step-by-step reasoning instructions so the model works through the problem before committing to a final answer, and clearly separates that reasoning from the final answer. Keep the rest of the prompt intact. Output the result only, no explanations.' },
    ] },
    { id: 'tab-ai-meta', name: 'Analysis', prompts: [
        { id: 'm1', title: 'Analyze', prompt: 'Analyze the given text. Identify its main thesis, key supporting points, logical structure, tone and register, underlying assumptions or biases, and strengths and weaknesses. Be concise and write in the same language as the input. Output the result only, no explanations.' },
        { id: 'm2', title: 'Summarize', prompt: 'Summarize the given text in 3 to 5 bullet points, each capturing one essential idea. Prioritize key arguments, data, and conclusions. If the text is too short for 3 distinct points, use fewer. Write in the same language as the input. Output the result only, no explanations.' },
        { id: 'm3', title: 'Challenge', prompt: 'Generate 5 critical questions about the given text that challenge its assumptions, probe its implications, and expose gaps in its reasoning. Make each question specific to the text, not generic. Write in the same language as the input, as a numbered list. Output the result only, no explanations.' },
        { id: 'm4', title: 'Three Versions', prompt: 'Rewrite the given text in three labeled versions:\nVERSION 1 — Academic: scholarly language, precise terminology, complex structures.\nVERSION 2 — Casual: everyday conversational language, lighter tone.\nVERSION 3 — Ultra-concise: bare essentials, telegraphic style.\nPreserve all key information in each version and write in the same language as the input. Output the result only, no explanations.' },
        { id: 'm5', title: 'Intent & Action', prompt: 'Extract from the given text: what the author wants, from whom, why it matters, and what action is expected. If any element is not stated, mark it as unclear rather than guessing. Write in the same language as the input, as a structured list. Output the result only, no explanations.' },
        { id: 'm6', title: 'Compare', prompt: 'Extract all contrasting or comparable elements from the given text and present them as a markdown table with columns: Item | Aspect A | Aspect B. Rename the columns to fit the content if clearer. If the text contains nothing comparable, state that in one line. Write in the same language as the input. Output the result only, no explanations.' },
    ] },
]

const DEFAULT_PROMPTS_VERSION = 3;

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
        'Local': { name: 'Local', apiUrl: PROVIDER_DEFAULTS.Local.apiUrl, apiKey: '', model: PROVIDER_DEFAULTS.Local.model },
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
    localAutoStart: false,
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
