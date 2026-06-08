# TPlus

A minimal desktop app that sends selected text to any AI API with a single hotkey. Built with Tauri + Svelte.

Select text anywhere → press `Ctrl+Space` → get an AI response in a floating overlay.

## Features

- **Hotkey activation** — `Ctrl+Space` (customizable) triggers an overlay on any selected text
- **Any AI provider** — OpenAI, Anthropic, Google, local LLMs. Just paste your endpoint and key
- **Overlay UI** — floating, always-on-top, no context switching
- **Prompt templates** — pre-built prompts + custom prompt builder
- **Multi-language** — 9 languages (EN, FR, ES, PT, ZH, JA, HI, AR, RU)
- **System tray** — runs in background, zero distraction
- **Offline-capable** — works with local LLM endpoints (Ollama, LM Studio, etc.)
- **Dark/light theme**

## Download

**Windows:** [TPlus_0.1.0_x64-setup.exe](https://github.com/xdlye/TPlus/releases/latest)

macOS and Linux builds coming soon.

## Build from source

Requires [Node.js](https://nodejs.org/) and [Rust](https://rustup.rs/).

```bash
git clone https://github.com/xdlye/TPlus.git
cd TPlus
npm install
npm run tauri build
```

The installer will be in `release/bundle/nsis/`.

## Tech stack

- [Tauri v2](https://v2.tauri.app/) — Rust backend, native performance
- [Svelte](https://svelte.dev/) — lightweight reactive UI
- [TypeScript](https://www.typescriptlang.org/) — type-safe frontend

## License

MIT © Lyes Hammadouche
