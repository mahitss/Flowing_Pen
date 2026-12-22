# Changelog

## Flowing Pen v0.2.0

A big UX and reliability pass bringing Flowing Pen closer to a seamless, local-first dictation workflow.

### What's New
- **25 Hz Reactive Waveform Pill:** Live RMS amplitude streaming animates the 7-bar status pill while listening (zero raw audio emitted over IPC) and resets cleanly when thinking/idle.
- **App-Aware Formatting:** Detects the active foreground executable via Win32 (`GetForegroundWindow` + process basename—never reads window titles) and tunes Dictation cleanup for `CodeTerminal`, `Chat`, and `EmailPro`.
- **Personal Dictionary & Voice Snippets:** Custom terms are passed directly to Whisper's `prompt` field for better spelling, and case-insensitive voice triggers expand deterministically in Dictation mode.
- **RAM-Only History + Copy Last Dictation:** Keeps the last 15 outputs strictly in memory (never written to disk or logs) with a **Copy Last Dictation** system tray action and a **Recent History (RAM only)** panel in Settings.
- **Dictation LLM Fallback:** If the LLM cleanup call fails during Dictation, Flowing Pen falls back to the raw Whisper transcript (with snippet expansion) so you don't lose what you said. Edit Mode still fails loudly instead of overwriting selected text.

### Fixes
- Forced `language: "en"` on STT requests to prevent random language hallucinations on quiet or short English clips.
- Raised LLM request timeout from 20s to 60s and added sanitized error classification (`timeout` / `connect` / `request` / `network`).

### Security & Hygiene
- API keys remain exclusively in Windows Credential Manager (`SECRET_FIELD_NAMES_FOUND: NONE` in `config.json`).
- 20/20 unit tests passing; 0 warnings across `cargo check` and `tsc`.
