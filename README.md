# Flowing Pen

Windows-native, private, subscription-free voice dictation and voice-driven text-editing desktop application.

## V1 Features (`M004.1`)

- **Global Dictation (`Ctrl+Shift+Space`):** In-memory 16 kHz mono PCM WAV capture (`cpal` + `hound`) → OpenAI-compatible STT (default Groq `whisper-large-v3-turbo`) → LLM cleanup → safe clipboard snapshot/paste/restore.
- **Edit Mode (`Ctrl+Shift+E`):** Captures highlighted text via `Ctrl+C` (preserving original clipboard), transcribes your spoken instruction, runs delimited `<selected_text>` / `<instruction>` transformation via LLM, and replaces the selection in place.
- **Live Hotkey Re-registration:** Updating either shortcut in Settings unregisters the previous binding and applies the new one immediately without restarting (with automatic rollback on failure).
- **System Tray & Close-to-Tray:** Tray icon menu with **Open Flowing Pen**, **Start/Stop Recording**, and **Quit**. Closing the Settings window hides it to the tray while background hotkeys stay active.
- **Floating Status Pill:** Always-on-top, frameless, non-focus-stealing overlay positioned near the bottom-center of the primary monitor (`Listening…` / `Thinking…`). Automatically hides when `Idle`.
- **Secure BYOK Storage:** API keys live only in Windows Credential Manager (`keyring`, service `com.mahitss.flowingpen`). Non-secret preferences live in `%APPDATA%\FlowingPen\config.json`. Remote endpoints require `https://` (`http://` allowed only for loopback hosts such as local Ollama at `http://localhost:11434/v1`).

## Approved Stack (₹0 / Local & BYOK)

- **Desktop Shell:** Tauri v2 (Rust, `tray-icon`)
- **Frontend:** React, TypeScript, Vite, Tailwind CSS v4
- **STT / LLM:** BYOK Groq / local Ollama (OpenAI-compatible)

## Prerequisites (Windows)

- Node.js & npm
- Rust (`stable-x86_64-pc-windows-msvc`)
- Visual Studio Build Tools 2022 (**Desktop development with C++** + Windows 10/11 SDK)
- Microsoft Edge WebView2 Runtime

## Local Development

```powershell
npm install
npx tauri dev
```

## Build & Verification Commands

```powershell
npx tsc --noEmit
npm run build
cd src-tauri
cargo check
cargo test
cd ..
npx tauri build
```

See [docs/architecture.md](docs/architecture.md) for backend module responsibilities and IPC commands.
