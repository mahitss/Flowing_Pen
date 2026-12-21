# Flowing Pen

Windows-native, private, subscription-free voice dictation and voice-driven text-editing desktop application.

## Current Status

- **Milestone:** M001 — Foundation & Architecture Baseline (`M001.2` scaffold)
- **Version:** `0.1.0` (Foundation Shell)
- **Implemented:** Minimal Tauri v2 desktop shell (React + TypeScript + Vite + Tailwind CSS) with least-privilege baseline capability (`core:default`).
- **Not yet implemented:** Audio capture, speech-to-text, LLM editing, global hotkeys, clipboard injection, and credential storage (planned for M002+).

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
