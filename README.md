# Flowing Pen

Windows-native, private, subscription-free voice dictation and voice-driven text-editing desktop application.

## Current Status

- **Milestone:** M002 — Core Dictation Engine (`M002.1` backend)
- **Version:** `0.1.0`
- **Implemented:**
  - Tauri v2 desktop shell (React + TypeScript + Vite + Tailwind CSS) with least-privilege baseline capability (`core:default`).
  - Core Rust backend (`src-tauri/src/`): `config.rs`, `secrets.rs`, `audio.rs`, `providers.rs`, `clipboard.rs`, `hotkey.rs`, and Tauri IPC wiring in `lib.rs`.
  - See [docs/architecture.md](docs/architecture.md) for module responsibilities, IPC commands, and events.
- **Not yet implemented:** Full Settings UI and floating Status Pill (planned for M003).

## Approved Stack (₹0 / Local & BYOK)

- **Desktop Shell:** Tauri v2 (Rust)
- **Frontend:** React, TypeScript, Vite, Tailwind CSS
- **STT / LLM (planned):** BYOK Groq / local Ollama

## Prerequisites (Windows)

- Node.js & npm
- Rust (`stable-x86_64-pc-windows-msvc`)
- Visual Studio Build Tools 2022 (**Desktop development with C++** workload + Windows 10/11 SDK)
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
```
