# TPlus Demo Video Script

**Duration**: 60-90s | **Format**: 1920x1080, 30fps | **Voice**: EN, French accent
**OBS**: Window Capture, motion_blur_cursor.lua ON, no audio during filming

---

## ACT 1 — The Problem (0-10s)

Black screen. White text fades in:

> "Every day you copy-paste text into ChatGPT."

Quick montage: select text in VS Code → copy → open Chrome → paste → wait. Repeat in Slack. Repeat in Notion. Choppy, sped-up movements.

**VO**: *"You select text. You switch tabs. You paste. You wait. Over and over."*

---

## ACT 2 — The Solution (10-25s)

Cut to Windows desktop. TPlus running in system tray (subtle icon).
User selects text in any app.
Ctrl+Space.
TPlus popup appears on top.

**VO**: *"TPlus. Select text anywhere. Hit one hotkey. Choose your AI."*

---

## ACT 3 — 3-Context Demo (25-60s)

**Scene A — VS Code (~12s)**
Select code snippet → Ctrl+Space → pick "Explain" → opens ChatGPT with prefilled prompt

**Scene B — Slack (~12s)**
Select message in English → Ctrl+Space → "Translate to French" → opens Claude

**Scene C — Chrome/Notion (~12s)**
Select paragraph → Ctrl+Space → "Summarize" → opens Gemini

Each scene: select → hotkey → popup → AI result. Full flow visible.

**VO**: *"Code in VS Code. Messages in Slack. Anything in your browser. One hotkey sends it to ChatGPT, Claude, Gemini — or any AI you want."*

---

## ACT 4 — Settings + CTA (60-75s)

Cut to TPlus settings panel. Show:
- Adding a new AI endpoint (custom URL)
- Creating a preset prompt ("Rewrite formally")
- Customizable hotkey

**VO**: *"Add your own AI endpoints. Build custom prompts. Make it yours."*

Cut to black. Logo + tagline + URL:

> **TPlus** — *Text to AI, one hotkey away.*
> tplus.pages.dev

---

## OBS Setup

- Scene: Window Capture (desktop)
- Scripts: motion_blur_cursor.lua enabled
- Audio: ALL OFF during filming (VO recorded separately)
- Format: MKV → convert to MP4 after
- Record each act as separate clip (easier to edit)

## Voiceover

Record separately. English, natural pace. Can be done in OBS with a dedicated audio-only scene, or phone. Send me the .wav/.mp3 when done, I'll sync in post.

## Post-Production (I handle)

- ffmpeg: trim clips, sync VO, text overlays (Act 1), fade transitions
- Export: MP4, 720p for web (~5-8 MB)
- Integration: section between hero and simulator on tplus.pages.dev
- Hosting: add to GitHub Release assets OR embed in CF Pages

---

## Filming Checklist

- [ ] Close irrelevant windows, clean desktop
- [ ] TPlus running in tray
- [ ] OBS Scene 1: Window Capture on desktop
- [ ] motion_blur_cursor.lua active
- [ ] Mic OFF
- [ ] Record Act 2 (desktop + hotkey trigger) — 2-3 takes
- [ ] Record Act 3 scenes A, B, C — 2 takes each
- [ ] Record Act 4 (settings panel) — 1-2 takes
- [ ] Record VO separately (all 4 acts)
- [ ] Send me the clips + VO
