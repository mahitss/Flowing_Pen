# Flowing Pen

**Windows-native, private, subscription-free voice dictation and voice-driven text-editing desktop app.**

Built with **Tauri v2 (Rust)**, **React**, **TypeScript**, and **Tailwind CSS v4** — zero cloud lock-in, zero plaintext secrets, and zero audio written to disk.

## Download & Install

Grab the latest Windows installer from the [Releases page](https://github.com/mahitss/Flowing_Pen/releases/latest):

- **MSI Installer:** `Flowing Pen_1.0.0_x64_en-US.msi`
- **NSIS Setup:** `Flowing Pen_1.0.0_x64-setup.exe`

On first launch, the built-in **3-Step Onboarding Wizard** guides you through API key setup (Windows Credential Manager), live microphone testing, and your first dictation scratchpad.

## v1.0.0 Highlights

### Always-Ready Tray Daemon
- **Close-to-Tray:** Closing Settings hides the window while keeping global hotkeys live (`Open Settings`, `Start/Stop Recording`, `Copy Last Dictation`, `Copy Raw Transcript`, `Quit`).
- **Silent Autostart (`--autostart`):** Optional Windows Startup shortcut boots Flowing Pen invisibly into the system tray with hotkeys ready.
- **Single-Instance Guard:** `tauri-plugin-single-instance` prevents duplicate tray icons and focuses the existing Settings window on second launch.
- **Optional Floating Edge Dock Pill:** Tiny, translucent, always-on-top, non-focusable bottom-center click trigger (toggleable in Settings → **General**; left-click toggles recording, double-click / right-click opens Settings).

### Fast & Ergonomic Capture
- **Hold-to-Talk & Toggle Modes:** Choose press-to-toggle or hold-to-talk (ignores auto-repeat `Pressed` events and treats post-`Esc` `Released` as a safe no-op).
- **`Esc` to Cancel:** Temporary global `Escape` shortcut registered only while listening; drops the in-memory audio buffer cleanly with no STT/LLM request.
- **Short-Phrase Fast Path:** Skips LLM cleanup on 1–4 word Dictation phrases while still expanding voice snippets deterministically.
- **Synthesized Audio Cues:** Optional 45–80ms soft sine-wave chimes (`Start`, `Stop`, `Cancel`, `Success`) generated in memory and played non-blocking via `cpal`.
- **Silence / No-Mic-Input Warning:** Tracks in-memory atomic `peak_rms`, skips STT/LLM below `0.005`, and flashes an amber *"No mic input detected"* pill.
- **Reactive Waveform Pill & Mic Picker:** 25 Hz live RMS waveform pill with app context badge (`Code` / `Chat` / `Email`), `✓ Pasted` confirmation, and selectable `cpal` input device with automatic System Default fallback.

### Power-User Control
- **Custom Per-App Formatting Rules:** Match foreground executables case-insensitively (`Code.exe`, `WindowsTerminal.exe`, `Discord.exe`, etc.) to apply `no_trailing_period`, `force_lowercase`, `skip_llm_cleanup`, and soft `style_hint` overrides.
- **Local Offline STT Preset:** Loopback HTTP (`localhost`, `127.0.0.1`, `[::1]`) endpoints work with offline `whisper.cpp` / Faster-Whisper servers without requiring a Credential Manager API key, plus a one-click **Use Local Whisper (Offline)** preset (`http://127.0.0.1:8080/v1`, `whisper-1`).
- **Edit Mode (`Ctrl+Shift+E`):** Captures highlighted text via `Ctrl+C` (preserving clipboard), transcribes your spoken instruction, applies delimited `<selected_text>` / `<instruction>` transformation with soft app-context hints, and replaces the selection in place.
- **Personal Dictionary & Voice Snippets:** Custom vocabulary sent to Whisper's `prompt` field plus deterministic case-insensitive snippet expansion.

### Differentiators
- **Smart Diff Guard:** Detects dropped URLs, numbers, `camelCase`, and `snake_case` identifiers after Dictation LLM cleanup, flashes an amber warning pill, logs count only (never transcript text), and exposes **Copy Raw Transcript** in the tray menu.
- **Hinglish / Code-Switch Mode:** Optional `hinglish_mode` (`off` / `preserve` / `translate_en`) to keep English technical terms verbatim in Hinglish speech or translate spoken Hindi/Hinglish into clean English prose.
- **Structured Output Templates:** Optional `output_template` (`plain`, `bullets`, `commit_message`, `pr_summary`) applied strictly during Dictation LLM cleanup (excluded from Edit Mode).

### Zero-Friction Setup & Privacy
- **3-Step First-Run Onboarding Wizard:** Guides new users through **API Keys** → **Microphone Test** → **Try It Now** scratchpad (re-openable anytime from **Diagnostics**).
- **Windows Credential Manager Hygiene:** API keys are stored strictly via OS keyring (`com.mahitss.flowingpen`) — never written to `%APPDATA%\FlowingPen\config.json`. Remote endpoints require `https://` (`http://` allowed only for loopback hosts).
- **RAM-Only Audio & History:** 16 kHz mono PCM WAV audio is captured exclusively in memory; the last 15 outputs and last raw transcript live only in RAM.
- **Non-Secret Config Backup & Restore:** One-click JSON export/import of preferences, Personal Dictionary, Voice Snippets, and App Rules with strict recursive rejection of secret-like key names.
- **In-App Diagnostics:** Read-only status summary, Credential Manager presence check, recent `diagnostics.log` tail, and one-click **Copy Report**.

## Build from Source

### Prerequisites (Windows)
- Node.js & npm
- Rust (`stable-x86_64-pc-windows-msvc`)
- Visual Studio Build Tools 2022 (**Desktop development with C++** + Windows 10/11 SDK)
- Microsoft Edge WebView2 Runtime

### Local Development
```powershell
npm install
npx tauri dev
```

### Build & Verify
```powershell
npx tsc --noEmit
npm run build
cd src-tauri
cargo check
cargo test
cd ..
npx tauri build
```

Release artifacts are written to:
- `src-tauri\target\release\flowing-pen.exe`
- `src-tauri\target\release\bundle\msi\Flowing Pen_1.0.0_x64_en-US.msi`
- `src-tauri\target\release\bundle\nsis\Flowing Pen_1.0.0_x64-setup.exe`

See [docs/architecture.md](docs/architecture.md) for backend module responsibilities and IPC commands, and [CHANGELOG.md](CHANGELOG.md) for full release history.
