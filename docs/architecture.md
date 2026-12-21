# Flowing Pen — Backend Architecture (M002.1)

All microphone capture, credential storage, network I/O, clipboard operations, and global hotkey handling live inside the Rust backend (`src-tauri/src/`). The WebView frontend remains constrained to least-privilege capabilities (`core:default`).

## Rust Modules (`src-tauri/src/`)

| Module | Responsibility |
| --- | --- |
| `config.rs` | Non-secret JSON configuration stored in `%APPDATA%\FlowingPen\config.json` (auto-created with safe defaults). Enforces URL validation: `https://` for remote hosts; `http://` only for loopback (`localhost`, `127.0.0.1`, `::1`). |
| `secrets.rs` | Windows Credential Manager integration via `keyring` (`service = com.mahitss.flowingpen`, entries `stt_api_key` and `llm_api_key`). Raw secrets are only read inside Rust for outbound requests and are never returned over IPC. |
| `audio.rs` | In-memory microphone capture via `cpal` on a dedicated background thread, linear resampling to mono 16 kHz, and in-memory 16-bit PCM WAV encoding via `hound` (`Cursor<Vec<u8>>`). Zero temporary files written to disk. Enforces `max_record_seconds`. |
| `providers.rs` | OpenAI-compatible HTTP client via `reqwest` (`rustls-tls`) with configurable timeout (default 20s). Supports `/audio/transcriptions` (multipart) and `/chat/completions` (cleanup & Edit Mode with `<selected_text>` / `<instruction>` delimiters). |
| `clipboard.rs` | Safe clipboard text snapshot, `Ctrl+V` simulation via `enigo`, brief settle delay (~150 ms), and guaranteed snapshot restoration via `Drop` guard (even on error paths). |
| `hotkey.rs` | Global hotkey registration via `global-hotkey` (default `Ctrl+Shift+Space`). Keeps the Win32 manager on the UI thread via `thread_local!` and dispatches presses to the dictation toggle handler. |
| `lib.rs` | Tauri managed state (`AppState`), pipeline state machine (`Idle` \| `Recording` \| `Processing`), event emitters, and IPC command wiring. |

## Tauri IPC Commands

| Command | Parameters | Returns | Notes |
| --- | --- | --- | --- |
| `get_config` | — | `AppConfig` | Non-secret preferences only. |
| `update_config` | `new_config: AppConfig` | `AppConfig` | Validates URLs/bounds and persists to `config.json`. |
| `save_api_key` | `slot: String, key: String` | `()` | Stores in Windows Credential Manager (`stt_api_key` / `llm_api_key`). |
| `delete_api_key` | `slot: String` | `()` | Removes entry from Credential Manager. |
| `has_api_key` | `slot: String` | `bool` | Checks presence only; never returns key material. |
| `get_pipeline_state` | — | `PipelineState` | `"Idle"` \| `"Recording"` \| `"Processing"`. |
| `start_recording` | — | `()` | Starts in-memory audio capture. |
| `stop_and_process` | `selected_text?: String` | `String` | Stops recording, runs STT + LLM cleanup/edit, pastes and restores clipboard. |

## Frontend Events

- `pipeline-state-changed` — payload is `"Idle"` \| `"Recording"` \| `"Processing"`.
- `pipeline-error` — payload is a sanitized error string (never contains API keys, audio bytes, or transcripts).
