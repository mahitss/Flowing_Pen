# Flowing Pen

**Windows-native, private, subscription-free voice dictation and voice-driven text-editing desktop app.**

Built with **Tauri v2 (Rust)**, **React**, **TypeScript**, and **Tailwind CSS v4** — zero cloud lock-in, zero plaintext secrets, and zero audio written to disk.

## Download v1.10.0

Grab the latest Windows installer from the [v1.10.0 GitHub Release](https://github.com/mahitss/Flowing_Pen/releases/tag/v1.10.0):

- **NSIS Setup (Recommended):** [`Flowing.Pen_1.10.0_x64-setup.exe`](https://github.com/mahitss/Flowing_Pen/releases/download/v1.10.0/Flowing.Pen_1.10.0_x64-setup.exe)
- **MSI Installer:** [`Flowing.Pen_1.10.0_x64_en-US.msi`](https://github.com/mahitss/Flowing_Pen/releases/download/v1.10.0/Flowing.Pen_1.10.0_x64_en-US.msi)

> **winget (PR Open):** Package submission [`microsoft/winget-pkgs#516000`](https://github.com/microsoft/winget-pkgs/pull/516000) (`MahitSaxena.FlowingPen` `v1.5.0`) is under review; manifests live in [`packaging/winget/`](packaging/winget/).

On first launch, the built-in **3-Step Onboarding Wizard** guides you through API key setup (Windows Credential Manager), live microphone testing, and your first dictation scratchpad.

## Quick Demo Flow (20-Second Recording Script)

1. **Instant Voice Macro (0 ms LLM):** Press `Ctrl+Shift+Space`, say *"my github"*, release — watches `https://github.com/mahitss` paste instantly.
2. **Smart Dictation + Live Pill:** Tap `Ctrl+Shift+Space`, speak a natural sentence with a pause (or filler word *"um"*), and let **Smart Silence Auto-Stop (VAD)** stop, clean up, and paste automatically with `✓ Pasted`.
3. **Selection-Aware Edit Mode:** Highlight a messy line in VS Code or Notepad, press `Ctrl+Shift+E`, say *"make this concise and polite"*, and watch it rewrite in place while keeping your clipboard intact.
4. **Latency & Safety Check:** Open Settings → **General** to show the RAM-only **Last Dictation** card (STT/LLM/Total ms, route badge, Diff Guard, paste mode).

## Features (through v1.10.0)

### Hardened Always-Ready Windows Daemon
- **Obsidian Floating Dock Pill:** Sleek dark obsidian gradient capsule with a 3-bar idle waveform motif, smooth `150ms` hover expansion, click-to-dictate, and right-click/double-click for Settings.
- **First-Run Quick Local Whisper Setup Card:** Dismissible card shown when `whisper-server.exe` or a local model is missing, with one-click **Install Server**, **Download `base.en`**, **Test Mic**, and live `% / MiB` progress.
- **Start with Windows & System Tray Quick Actions:** Toggle silent tray launch via `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (`--autostart`) or the Windows Startup shortcut; right-click the tray icon for **Re-paste Last Dictation** and a synced **Per-App Smart Modes** toggle.
- **Close-to-Tray & Exit Guard:** Closing Settings hides to the system tray while keeping global hotkeys live; unexpected `RunEvent::ExitRequested` events are prevented unless you explicitly click **Quit** in the tray menu.
- **Silent Autostart (`--autostart`):** Optional Windows Startup shortcut boots invisibly into the system tray with hotkeys ready.
- **Single-Instance Guard:** `tauri-plugin-single-instance` prevents duplicate tray icons and ignores duplicate `--autostart` launches; normal second launches focus Settings.
- **Explicit Hotkey Registration Logs & Rollback:** Logs `hotkey_registered`, `hotkey_registration_failed`, `hotkey_reregistered`, and `hotkey_reregister_failed` (restoring previous shortcuts automatically on conflict) and surfaces startup errors on the pill.
- **Optional Floating Edge Dock Pill:** Tiny, translucent, always-on-top, non-focusable bottom-center click trigger (toggleable in Settings → **General**).

### Fast & Ergonomic Capture
- **Hold-to-Talk & Toggle Modes:** Press-to-toggle or hold-to-talk (ignores auto-repeat `Pressed` events and treats post-`Esc` `Released` as a safe no-op).
- **Smart Silence Auto-Stop (VAD, Toggle Mode):** Opt-in `auto_stop_silence_enabled` (default `false`) and `auto_stop_silence_ms` (default `1800`, clamped `800–5000 ms`) — waits until speech is detected (`RMS >= 0.015`) before arming, resets when speech resumes, and stops automatically after the pause (disabled in Hold-to-Talk).
- **Throttled Live Pill Waveform & `Esc` Hint:** Real-time RMS streaming drives the reactive waveform with app context badge (`Code` / `Chat` / `Email`), compact `Esc` hint chip while listening, and dynamic `✓ Pasted` / `✓ Copied` confirmation.
- **`Esc` to Cancel & Short-Phrase Fast Path:** Temporary global `Escape` shortcut registered only while listening (plus `cancel_recording` IPC, dropping the in-memory buffer cleanly); short 1–4 word Dictation phrases skip LLM cleanup while expanding voice snippets.
- **Synthesized Audio Cues & Silence Warning:** Optional 45–80 ms soft sine-wave chimes (`Start`, `Stop`, `Cancel`, `Success`) played non-blocking via `cpal`, plus amber *"No mic input detected"* warning if peak RMS stays below `0.005`.
- **Microphone Device Picker & Live Test Mic:** Select any `cpal` input device with a **Refresh** button and automatic fallback to System Default if disconnected, plus a **Test Mic** toggle to check RMS levels without pasting.
- **Duck Audio While Dictating:** Optional toggle symmetrically mutes background media on recording start and restores it on stop, finish, or `Esc` cancel.

### Power-User Control & Editing
- **Selection-Aware Edit Mode (`Ctrl+Shift+E`):** Toggleable `auto_capture_selection` (default `true`) snapshots the clipboard in RAM, sends `Ctrl+C`, waits ~120 ms, transforms `<selected_text>` using your spoken `<instruction>` with soft app-context hints, and restores the original clipboard safely.
- **Instant Local Voice Macros:** User-defined trigger → expansion pairs matched right after STT (`match_voice_macro`) for zero-LLM-latency paste (logs `voice_macro_triggered` without content).
- **Opt-in Clipboard-Aware Dictation:** Toggleable `clipboard_context_enabled` (default `false`) reads RAM-only `<clipboard_context>` as read-only reference during Dictation LLM cleanup, automatically skipping empty, >4,000-char, or secret-like text (`sk-`, `gsk_`, `nvapi-`, `ghp_`, `AIza`, `Bearer `).
- **Per-App Smart Modes & Custom `.exe` Overrides:** Auto-adapts tone for **Code** (`VS Code`, `Cursor`, `Antigravity IDE`, `Windows Terminal`, `PowerShell`, `cmd`), **Chat** (`Slack`, `Discord`, `WhatsApp`, `Telegram`, `Teams`), and **Formal** (`Outlook`, `Thunderbird`, `Word`, `Notion`, plus browser tabs for `Gmail`, `Google Docs`, `LinkedIn`, `Notion`), with user-defined `custom_app_rules` overriding built-in heuristics and a toggle in Settings → **Dictionary & Snippets** and the tray menu.
- **Personal Dictionary & Voice Snippets:** Custom vocabulary terms injected into Whisper's `prompt` field (cloud & Local Whisper) plus case-insensitive trigger-to-expansion snippets.
- **Per-App Rules & Terminal-Safe Paste Modes:** Match foreground executables case-insensitively (`Code.exe`, `WindowsTerminal.exe`, `Discord.exe`, etc.) to set `no_trailing_period`, `force_lowercase`, `skip_llm_cleanup`, soft `style_hint`, and `paste_mode` (`ctrl_v`, `shift_insert` for terminals/PowerShell, or `copy_only`).
- **Per-Project Dictionaries:** Named vocabulary profiles (`project_dictionaries`) with optional foreground window-title substring auto-matching (RAM-only, never logged) and a live **Project Dictionary** tray submenu.
- **Zero-Terminal Local Whisper (`whisper.cpp`) Offline STT:** Managed under `%LOCALAPPDATA%\FlowingPen\local_whisper\` — one-click Windows x64 `whisper-server.exe` installer (automatic rolling-release fallback), streaming `% / MiB` download progress bars for both server binary and GGML models (`tiny.en`, `base.en`, `small.en`, `base`, `small`) with per-model installed badges, silent auto-start on launch (`CREATE_NO_WINDOW`), automatic single-restart crash recovery on `127.0.0.1:8178`, and zero cloud API key required.
- **Local Offline STT Preset:** Loopback HTTP (`localhost`, `127.0.0.1`, `[::1]`) endpoints also work with any external offline `whisper.cpp` / Faster-Whisper server without requiring an API key in Credential Manager.
- **Multilingual / Hinglish Code-Switch Mode:** `off`, `preserve` (Hinglish), `translate_en`, and `multilingual_preserve` (keeps primary language natural while preserving English API names, Git branches, identifiers, URLs, and numbers verbatim).
- **Smart Diff Guard:** Flags dropped URLs, numbers, `camelCase`, and `snake_case` tokens after Dictation LLM cleanup, emits an amber warning pill, logs count only, and adds **Copy Raw Transcript** to the tray menu.
- **Structured Output Templates:** `plain`, `bullets`, `commit_message`, and `pr_summary` (Dictation LLM cleanup only; excluded from Edit Mode).

### Observability, Updates & Privacy
- **RAM-Only Recent Dictations (Last 10) & Latency Panel:** Zero-disk in-memory ring buffer showing the last 10 dictations with `smart_mode` + `engine` badges, **Copy**, **Re-paste Last**, and **Clear** controls, alongside the **Last Dictation** card (`Audio · STT · Cleanup · Total ms`, `Engine`, `Mode`, route badge, Diff Guard, and `paste_mode`) — never logged or persisted.
- **Copy Diagnostics & Secret-Free Snapshot:** One-click **Copy Diagnostics** button on the **Last Dictation** card copies a clean JSON snapshot (`version`, Whisper status, active model, Smart Modes, autostart, and last metrics — zero secrets or transcripts).
- **Privacy & Security Posture:**
  - API keys live exclusively in **Windows Credential Manager** (`keyring`, service `com.mahitss.flowingpen`) — zero secrets in `%APPDATA%\FlowingPen\config.json`.
  - Remote endpoints require `https://` (`http://` allowed only for loopback hosts).
  - Audio capture, last 15 history entries, last raw transcript, and latency metrics stay strictly in RAM.
  - Non-secret JSON backup & restore exports preferences, dictionary, snippets, macros, project profiles, and app rules with strict recursive rejection of secret-like key names.
  - Built-in **Diagnostics** panel with Credential Manager presence check, recent `diagnostics.log` tail, and one-click **Copy Report**.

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
- `src-tauri\target\release\bundle\msi\Flowing Pen_1.10.0_x64_en-US.msi`
- `src-tauri\target\release\bundle\nsis\Flowing Pen_1.10.0_x64-setup.exe`

See [docs/architecture.md](docs/architecture.md) for backend module responsibilities and IPC commands, and [CHANGELOG.md](CHANGELOG.md) for full release history.
