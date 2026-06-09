// === Provider Types ===
export interface ProviderConfig {
  name: string
  apiUrl: string
  apiKey: string
  model: string
}

export type ProviderName = 'Local' | 'Ollama' | 'DeepSeek' | 'Claude' | 'OpenAI' | 'OpenRouter' | 'z.AI' | 'Custom'

export const PROVIDER_DEFAULTS: Record<ProviderName, { apiUrl: string; model: string }> = {
  'Local': { apiUrl: 'http://localhost:18394/v1/chat/completions', model: 'gemma-3-4b-it-q4km' },
  'Ollama': { apiUrl: 'http://localhost:11434/v1/chat/completions', model: 'llama3.2' },
  'DeepSeek': { apiUrl: 'https://api.deepseek.com/chat/completions', model: 'deepseek-chat' },
  'Claude': { apiUrl: 'https://api.anthropic.com/v1/messages', model: 'claude-3-5-sonnet-latest' },
  'OpenAI': { apiUrl: 'https://api.openai.com/v1/chat/completions', model: 'gpt-4o-mini' },
  'OpenRouter': { apiUrl: 'https://openrouter.ai/api/v1/chat/completions', model: 'anthropic/claude-3.5-sonnet' },
  'z.AI': { apiUrl: 'https://api.z.ai/api/paas/v4/chat/completions', model: 'glm-4-flash' },
  'Custom': { apiUrl: '', model: '' },
}

// Curated model options per provider: cost-efficient → highest quality
export const PROVIDER_MODELS: Record<ProviderName, { id: string; label: string }[]> = {
  'Local': [
    { id: 'gemma-3-4b-it-q4km', label: 'Gemma 3 4B Q4_K_M — ~2.5GB, recommended' },
    { id: 'gemma-3-4b-it-q8', label: 'Gemma 3 4B Q8_0 — ~4.5GB, higher quality' },
  ],
  'Ollama': [
    { id: 'llama3.2', label: 'Llama 3.2 — fast, general purpose' },
    { id: 'llama3.1', label: 'Llama 3.1 — larger, better reasoning' },
    { id: 'mistral', label: 'Mistral — efficient, multilingual' },
    { id: 'gemma2', label: 'Gemma 2 — lightweight, fast' },
    { id: 'phi3', label: 'Phi-3 — compact, capable' },
    { id: 'qwen2.5', label: 'Qwen 2.5 — strong multilingual' },
    { id: 'deepseek-r1', label: 'DeepSeek R1 — reasoning (local)' },
  ],
  'DeepSeek': [
    { id: 'deepseek-chat', label: 'DeepSeek Chat — fast & affordable' },
    { id: 'deepseek-reasoner', label: 'DeepSeek Reasoner — reasoning' },
  ],
  'Claude': [
    { id: 'claude-3-5-haiku-latest', label: 'Haiku 3.5 — fast & cheapest' },
    { id: 'claude-3-5-sonnet-latest', label: 'Sonnet 3.5 — balanced' },
    { id: 'claude-sonnet-4-20250514', label: 'Sonnet 4 — latest balanced' },
    { id: 'claude-3-opus-latest', label: 'Opus 3 — highest quality' },
  ],
  'OpenAI': [
    { id: 'gpt-4o-mini', label: 'GPT-4o Mini — cheapest' },
    { id: 'gpt-4o', label: 'GPT-4o — balanced' },
    { id: 'o3-mini', label: 'o3 Mini — reasoning, affordable' },
  ],
  'OpenRouter': [
    { id: 'deepseek/deepseek-chat', label: 'DeepSeek Chat — cheapest' },
    { id: 'anthropic/claude-3.5-sonnet', label: 'Claude 3.5 Sonnet — balanced' },
    { id: 'openai/gpt-4o', label: 'GPT-4o — balanced' },
    { id: 'google/gemini-2.5-pro-preview', label: 'Gemini 2.5 Pro — quality' },
  ],
  'z.AI': [
    { id: 'glm-4-flash', label: 'GLM-4 Flash — free tier, fast' },
    { id: 'glm-4-plus', label: 'GLM-4 Plus — better quality' },
    { id: 'glm-4', label: 'GLM-4 — standard' },
    { id: 'glm-5.1', label: 'GLM-5.1 — latest, premium' },
  ],
  'Custom': [],
}

export const PROVIDER_NAMES: ProviderName[] = ['Local', 'Ollama', 'DeepSeek', 'Claude', 'OpenAI', 'OpenRouter', 'z.AI', 'Custom']

// === Prompt Types ===
export interface Prompt {
  id: string
  title: string
  prompt: string
}

// === Settings Types ===
export type ThemeMode = 'light' | 'dark'
export type Language = 'fr' | 'en' | 'es' | 'cn'
export type HistoryRetention = '1h' | '1d' | 'never'

export interface AppSettings {
  provider: ProviderName
  providers: Record<ProviderName, ProviderConfig>
  hotkey: string
  mouseHotkey: string
  theme: ThemeMode
  language: Language
  startWithWindows: boolean
  startHidden: boolean
  closeOnClickOutside: boolean
  historyRetention: HistoryRetention
  localAutoStart: boolean
}

// === Local LLM ===
export interface LocalLlmStatus {
  status: 'stopped' | 'downloading' | 'starting' | 'running' | 'error'
  progress: number
  model: string
  error: string
  downloaded: boolean
}

export interface LocalLlmProgress {
  phase: 'model' | 'binary'
  downloaded: number
  total: number
  percent: number
}

// === View Types ===
export type AppView = 'menu' | 'settings' | 'builder' | 'result'

// === AI Result ===
export interface AIResult {
  text: string
  originalText: string
  originalWords: number
  originalChars: number
  resultWords: number
  resultChars: number
}

// === Prompt History ===
export interface PromptHistoryEntry {
  timestamp: number
  promptTitle: string
  input: string
  output: string
}

// === Prompt Tabs (Library) ===
export interface PromptTab {
  id: string
  name: string
  prompts: Prompt[]
}
