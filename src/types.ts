// === Provider Types ===
export interface ProviderConfig {
  name: string
  apiUrl: string
  apiKey: string
  model: string
}

export type ProviderName = 'DeepSeek' | 'Claude' | 'OpenAI' | 'OpenRouter' | 'z.AI' | 'Custom'

export const PROVIDER_DEFAULTS: Record<ProviderName, { apiUrl: string; model: string }> = {
  'DeepSeek': { apiUrl: 'https://api.deepseek.com/chat/completions', model: 'deepseek-chat' },
  'Claude': { apiUrl: 'https://api.anthropic.com/v1/messages', model: 'claude-3-5-sonnet-latest' },
  'OpenAI': { apiUrl: 'https://api.openai.com/v1/chat/completions', model: 'gpt-4o' },
  'OpenRouter': { apiUrl: 'https://openrouter.ai/api/v1/chat/completions', model: 'anthropic/claude-3.5-sonnet' },
  'z.AI': { apiUrl: 'https://api.z.ai/v1/chat/completions', model: 'z-ai-core' },
  'Custom': { apiUrl: '', model: '' },
}

export const PROVIDER_NAMES: ProviderName[] = ['DeepSeek', 'Claude', 'OpenAI', 'OpenRouter', 'z.AI', 'Custom']

// === Prompt Types ===
export interface Prompt {
  id: string
  title: string
  prompt: string
}

// === Settings Types ===
export type ThemeMode = 'light' | 'dark'
export type Language = 'fr' | 'en' | 'es' | 'cn'

export interface AppSettings {
  provider: ProviderName
  providers: Record<ProviderName, ProviderConfig>
  hotkey: string
  theme: ThemeMode
  language: Language
  startWithWindows: boolean
  startHidden: boolean
  closeOnClickOutside: boolean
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
