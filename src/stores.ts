import { writable, derived } from 'svelte/store'
import type { Prompt, AppSettings, AppView, AIResult, ProviderName, ThemeMode, Language } from './types'
import { PROVIDER_DEFAULTS } from './types'

// === Default prompts ===
const DEFAULT_PROMPTS: Prompt[] = [
    { id: '1', title: '1. Écologie de l\'attention', prompt: 'Rephrase to be concise, elegant, and flowing. Use neuromarketing flow.' },
    { id: '2', title: '2. Élégance & Structure', prompt: 'Rephrase in an elegant manner. Nice flow, proper syntax.' },
    { id: '3', title: '3. Correction Orthographe', prompt: 'Correct spelling and grammar. Keep original language.' },
    { id: '4', title: '4. FR/CN Smart Bridge', prompt: 'If text is mostly French: improve elegantly and translate to Chinese. If text is mostly Chinese: translate to elegant French.' },
    { id: '5', title: '5. Traduction EN/ES/FR', prompt: 'Translation logic: If English -> translate to Spanish. If Spanish -> translate to French. If French -> translate to Spanish.' },
]

// === Load from localStorage ===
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

// === Prompts Store ===
const storedPrompts = loadFromStorage<Prompt[]>('mp_prompts', DEFAULT_PROMPTS)
export const prompts = writable<Prompt[]>(storedPrompts)
prompts.subscribe(v => saveToStorage('mp_prompts', v))

let _nextId = storedPrompts.length + 1
export function addPrompt(title = 'New Prompt', prompt = '') {
    prompts.update(list => [...list, { id: String(_nextId++), title, prompt }])
}

export function duplicatePrompt(index: number) {
    prompts.update(list => {
        if (index < 0 || index >= list.length) return list
        const copy = { ...list[index], id: String(_nextId++), title: list[index].title + ' (copy)' }
        const next = [...list]
        next.splice(index + 1, 0, copy)
        return next
    })
}

export function deletePrompt(index: number) {
    prompts.update(list => list.filter((_, i) => i !== index))
}

export function updatePrompt(index: number, title: string, prompt: string) {
    prompts.update(list => {
        const next = [...list]
        if (next[index]) {
            next[index] = { ...next[index], title, prompt }
        }
        return next
    })
}

export function movePrompt(from: number, to: number) {
    prompts.update(list => {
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
        'DeepSeek': { name: 'DeepSeek', apiUrl: PROVIDER_DEFAULTS.DeepSeek.apiUrl, apiKey: '', model: PROVIDER_DEFAULTS.DeepSeek.model },
        'Claude': { name: 'Claude', apiUrl: PROVIDER_DEFAULTS.Claude.apiUrl, apiKey: '', model: PROVIDER_DEFAULTS.Claude.model },
        'OpenAI': { name: 'OpenAI', apiUrl: PROVIDER_DEFAULTS.OpenAI.apiUrl, apiKey: '', model: PROVIDER_DEFAULTS.OpenAI.model },
        'OpenRouter': { name: 'OpenRouter', apiUrl: PROVIDER_DEFAULTS.OpenRouter.apiUrl, apiKey: '', model: PROVIDER_DEFAULTS.OpenRouter.model },
        'z.AI': { name: 'z.AI', apiUrl: PROVIDER_DEFAULTS['z.AI'].apiUrl, apiKey: '', model: PROVIDER_DEFAULTS['z.AI'].model },
        'Custom': { name: 'Custom', apiUrl: '', apiKey: '', model: '' },
    },
    hotkey: 'Ctrl+Shift+Alt+K',
    theme: 'dark',
    language: 'fr',
    startWithWindows: false,
    startHidden: true,
    closeOnClickOutside: true,
}

const storedSettings = loadFromStorage<AppSettings>('mp_settings', defaultSettings)
export const settings = writable<AppSettings>(storedSettings)
settings.subscribe(v => {
    saveToStorage('mp_settings', v)
    // Apply theme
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

// === App View ===
export const currentView = writable<AppView>('menu')

// === Selected Text (simulated for browser, real via Tauri IPC in production) ===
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
