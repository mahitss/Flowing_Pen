pub mod app_context;
pub mod audio;
pub mod clipboard;
pub mod config;
pub mod hotkey;
pub mod providers;
pub mod secrets;

use app_context::{classify_process_name, detect_foreground_process};
use audio::AudioRecorder;
use config::AppConfig;
use secrets::ApiKeySlot;
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::sync::{mpsc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, State, WindowEvent};

pub const PIPELINE_STATE_EVENT: &str = "pipeline-state-changed";
pub const PIPELINE_ERROR_EVENT: &str = "pipeline-error";
pub const AUDIO_LEVEL_EVENT: &str = "audio-level";

#[derive(Debug, Clone, Copy, Serialize)]
pub struct AudioLevelPayload {
    pub level: f32,
}

const TRAY_OPEN_ID: &str = "open";
const TRAY_TOGGLE_ID: &str = "toggle";
const TRAY_QUIT_ID: &str = "quit";
const MAX_DIAGNOSTIC_LOG_BYTES: u64 = 256 * 1024;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum PipelineState {
    Idle,
    Recording,
    Processing,
}

pub struct AppState {
    pub config: Mutex<AppConfig>,
    pub pipeline_state: Mutex<PipelineState>,
    pub recorder: Mutex<Option<AudioRecorder>>,
    pub pending_selected_text: Mutex<Option<String>>,
    pub pending_app_name: Mutex<Option<String>>,
}

impl AppState {
    pub fn new(initial_config: AppConfig) -> Self {
        Self {
            config: Mutex::new(initial_config),
            pipeline_state: Mutex::new(PipelineState::Idle),
            recorder: Mutex::new(None),
            pending_selected_text: Mutex::new(None),
            pending_app_name: Mutex::new(None),
        }
    }
}

/// Appends a non-secret diagnostic line to `%APPDATA%\FlowingPen\diagnostics.log`.
/// Never pass API keys, raw audio bytes, or user transcripts to this function.
fn log_diagnostic(message: &str) {
    let Ok(cfg_path) = config::config_path() else {
        return;
    };
    let Some(dir) = cfg_path.parent() else {
        return;
    };
    let log_path = dir.join("diagnostics.log");
    let _ = fs::create_dir_all(dir);

    if let Ok(meta) = fs::metadata(&log_path) {
        if meta.len() > MAX_DIAGNOSTIC_LOG_BYTES {
            let _ = fs::write(&log_path, "");
        }
    }

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&log_path) {
        let _ = writeln!(file, "[{ts}] {message}");
    }
}

fn emit_pipeline_error(app: &AppHandle, message: String) {
    log_diagnostic(&format!("ERROR: {message}"));
    let _ = app.emit(PIPELINE_ERROR_EVENT, message);

    // Briefly show the floating pill so errors are visible even when `main` is hidden in tray.
    if let Some(pill) = app.get_webview_window("pill") {
        position_pill_bottom_center(app);
        let _ = pill.show();
        let app_clone = app.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(4)).await;
            if current_pipeline_state(&app_clone) == Some(PipelineState::Idle) {
                if let Some(p) = app_clone.get_webview_window("pill") {
                    let _ = p.hide();
                }
            }
        });
    }
}

fn position_pill_bottom_center(app: &AppHandle) {
    let Some(pill) = app.get_webview_window("pill") else {
        return;
    };
    if let Ok(Some(monitor)) = pill.primary_monitor() {
        let screen_size = monitor.size();
        let screen_pos = monitor.position();
        let pill_size = pill.outer_size().unwrap_or(tauri::PhysicalSize {
            width: 280,
            height: 56,
        });
        let x = screen_pos.x + ((screen_size.width as i32 - pill_size.width as i32) / 2);
        let y = screen_pos.y + screen_size.height as i32 - pill_size.height as i32 - 72;
        let _ = pill.set_position(PhysicalPosition::new(x, y));
    }
}

fn sync_pill_visibility(app: &AppHandle, state: PipelineState) {
    let Some(pill) = app.get_webview_window("pill") else {
        return;
    };
    match state {
        PipelineState::Recording | PipelineState::Processing => {
            position_pill_bottom_center(app);
            let _ = pill.show();
        }
        PipelineState::Idle => {
            let _ = pill.hide();
        }
    }
}

fn set_pipeline_state(app: &AppHandle, state: PipelineState) {
    let app_state = app.state::<AppState>();
    if let Ok(mut guard) = app_state.pipeline_state.lock() {
        *guard = state;
    }
    sync_pill_visibility(app, state);
    let _ = app.emit(PIPELINE_STATE_EVENT, state);
}

fn show_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

#[tauri::command]
fn get_config(state: State<'_, AppState>) -> Result<AppConfig, String> {
    state
        .config
        .lock()
        .map(|guard| guard.clone())
        .map_err(|_| "Config state lock poisoned".to_string())
}

#[tauri::command]
async fn update_config(app: AppHandle, new_config: AppConfig) -> Result<AppConfig, String> {
    new_config.validate().map_err(|e| e.to_string())?;
    hotkey::parse_hotkey(&new_config.hotkey).map_err(|e| e.to_string())?;
    hotkey::parse_hotkey(&new_config.edit_mode_hotkey).map_err(|e| e.to_string())?;

    let (dictate_hk, edit_hk) = (new_config.hotkey.clone(), new_config.edit_mode_hotkey.clone());
    let (tx, rx) = mpsc::channel::<Result<(), String>>();
    let app_for_main = app.clone();
    app_for_main
        .run_on_main_thread(move || {
            let res = hotkey::reregister_hotkeys(&dictate_hk, &edit_hk).map_err(|e| e.to_string());
            let _ = tx.send(res);
        })
        .map_err(|e| format!("Failed to schedule hotkey update on main thread: {e}"))?;

    match rx.recv() {
        Ok(Ok(())) => {}
        Ok(Err(err)) => return Err(err),
        Err(_) => return Err("Main thread dropped hotkey update channel".to_string()),
    }

    config::save_config(&new_config).map_err(|e| e.to_string())?;

    let app_state = app.state::<AppState>();
    let mut guard = app_state
        .config
        .lock()
        .map_err(|_| "Config state lock poisoned".to_string())?;
    *guard = new_config.clone();
    Ok(new_config)
}

#[tauri::command]
fn get_pipeline_state(state: State<'_, AppState>) -> Result<PipelineState, String> {
    state
        .pipeline_state
        .lock()
        .map(|guard| *guard)
        .map_err(|_| "Pipeline state lock poisoned".to_string())
}

#[tauri::command]
fn start_recording(app: AppHandle) -> Result<(), String> {
    start_recording_internal(&app, None)
}

fn start_recording_internal(app: &AppHandle, selected_text: Option<String>) -> Result<(), String> {
    let app_state = app.state::<AppState>();

    let max_record_seconds = {
        let current = *app_state
            .pipeline_state
            .lock()
            .map_err(|_| "Pipeline state lock poisoned".to_string())?;
        if current != PipelineState::Idle {
            return Err(format!("Cannot start recording while state is {current:?}"));
        }
        app_state
            .config
            .lock()
            .map(|c| c.max_record_seconds)
            .map_err(|_| "Config state lock poisoned".to_string())?
    };

    let app_name = detect_foreground_process().filter(|n| !n.eq_ignore_ascii_case("flowing-pen.exe"));
    let app_for_levels = app.clone();
    let recorder = AudioRecorder::start_with_level_callback(max_record_seconds, move |level| {
        let _ = app_for_levels.emit(AUDIO_LEVEL_EVENT, AudioLevelPayload { level });
    })
    .map_err(|e| e.to_string())?;
    {
        let mut rec_guard = app_state
            .recorder
            .lock()
            .map_err(|_| "Recorder state lock poisoned".to_string())?;
        *rec_guard = Some(recorder);
    }
    {
        let mut sel_guard = app_state
            .pending_selected_text
            .lock()
            .map_err(|_| "Selection state lock poisoned".to_string())?;
        *sel_guard = selected_text;
    }
    {
        let mut app_guard = app_state
            .pending_app_name
            .lock()
            .map_err(|_| "App context lock poisoned".to_string())?;
        *app_guard = app_name;
    }

    log_diagnostic("Recording started");
    set_pipeline_state(app, PipelineState::Recording);
    Ok(())
}

#[tauri::command]
async fn stop_and_process(app: AppHandle, selected_text: Option<String>) -> Result<String, String> {
    stop_and_process_internal(app, selected_text).await
}

async fn stop_and_process_internal(
    app: AppHandle,
    explicit_selected_text: Option<String>,
) -> Result<String, String> {
    let (recorder, cfg, pending_selected, pending_app) = {
        let app_state = app.state::<AppState>();
        let current = *app_state
            .pipeline_state
            .lock()
            .map_err(|_| "Pipeline state lock poisoned".to_string())?;
        if current != PipelineState::Recording {
            return Err(format!("Cannot stop recording while state is {current:?}"));
        }

        let rec = app_state
            .recorder
            .lock()
            .map_err(|_| "Recorder state lock poisoned".to_string())?
            .take()
            .ok_or_else(|| "No active recording session found".to_string())?;

        let cfg = app_state
            .config
            .lock()
            .map(|c| c.clone())
            .map_err(|_| "Config state lock poisoned".to_string())?;

        let pending = app_state
            .pending_selected_text
            .lock()
            .map_err(|_| "Selection state lock poisoned".to_string())?
            .take();

        let pending_app = app_state
            .pending_app_name
            .lock()
            .map_err(|_| "App context lock poisoned".to_string())?
            .take();

        (rec, cfg, pending, pending_app)
    };

    let selected_text = explicit_selected_text.or(pending_selected);
    let current_app = detect_foreground_process()
        .filter(|n| !n.eq_ignore_ascii_case("flowing-pen.exe"))
        .or(pending_app);
    let app_category = current_app.as_deref().map(classify_process_name);
    set_pipeline_state(&app, PipelineState::Processing);

    let result = async {
        let capture = tauri::async_runtime::spawn_blocking(move || recorder.stop())
            .await
            .map_err(|e| format!("Audio stop task failed: {e}"))?
            .map_err(|e| e.to_string())?;

        log_diagnostic(&format!(
            "Audio captured: device='{}' rate={}Hz ch={} fmt={} samples={} peak={:.4} rms={:.4} wav_bytes={}",
            capture.device_name,
            capture.input_sample_rate,
            capture.input_channels,
            capture.sample_format,
            capture.captured_samples,
            capture.peak,
            capture.rms,
            capture.wav_bytes.len()
        ));

        let stt_key = secrets::get_api_key(ApiKeySlot::Stt).map_err(|e| e.to_string())?;
        let raw_transcript =
            providers::transcribe_audio(capture.wav_bytes, &cfg, stt_key.as_deref())
                .await
                .map_err(|e| e.to_string())?;

        log_diagnostic(&format!(
            "STT succeeded: model='{}' chars={}",
            cfg.stt_model,
            raw_transcript.chars().count()
        ));

        if raw_transcript.trim().is_empty() {
            return Err("No speech detected in recording.".to_string());
        }

        let llm_key = secrets::get_api_key(ApiKeySlot::Llm).map_err(|e| e.to_string())?;
        let cleaned_text = providers::cleanup_transcript_with_context(
            &raw_transcript,
            selected_text.as_deref(),
            app_category,
            &cfg,
            llm_key.as_deref(),
        )
        .await
        .map_err(|e| e.to_string())?;

        // Apply voice snippets deterministically for Dictation only (never inside Edit Mode).
        let final_text = if selected_text.is_none() {
            providers::apply_voice_snippets(&cleaned_text, &cfg.voice_snippets)
        } else {
            cleaned_text
        };

        log_diagnostic(&format!(
            "LLM succeeded: model='{}' chars={} app='{}' category='{}'",
            cfg.llm_model,
            final_text.chars().count(),
            current_app.as_deref().unwrap_or("unknown"),
            app_category
                .map(|c| c.as_str())
                .unwrap_or("general")
        ));

        let text_for_paste = final_text.clone();
        if !text_for_paste.is_empty() {
            tauri::async_runtime::spawn_blocking(move || {
                clipboard::paste_and_restore(&text_for_paste)
            })
            .await
            .map_err(|e| format!("Clipboard task failed: {e}"))?
            .map_err(|e| e.to_string())?;
            log_diagnostic("Clipboard paste & restore succeeded");
        }

        Ok::<String, String>(final_text)
    }
    .await;

    set_pipeline_state(&app, PipelineState::Idle);
    if let Err(ref err) = result {
        log_diagnostic(&format!("Pipeline failed: {err}"));
    }
    result
}

fn current_pipeline_state(app: &AppHandle) -> Option<PipelineState> {
    let app_state = app.state::<AppState>();
    let guard = app_state.pipeline_state.lock().ok()?;
    Some(*guard)
}

fn handle_hotkey_toggle(app: AppHandle) {
    let Some(current) = current_pipeline_state(&app) else {
        return;
    };

    match current {
        PipelineState::Idle => {
            if let Err(err) = start_recording_internal(&app, None) {
                emit_pipeline_error(&app, err);
            }
        }
        PipelineState::Recording => {
            let app_clone = app.clone();
            tauri::async_runtime::spawn(async move {
                if let Err(err) = stop_and_process_internal(app_clone.clone(), None).await {
                    emit_pipeline_error(&app_clone, err);
                }
            });
        }
        PipelineState::Processing => {}
    }
}

fn handle_edit_mode_toggle(app: AppHandle) {
    let Some(current) = current_pipeline_state(&app) else {
        return;
    };

    match current {
        PipelineState::Idle => {
            let app_clone = app.clone();
            tauri::async_runtime::spawn(async move {
                let captured = tauri::async_runtime::spawn_blocking(
                    clipboard::capture_selected_text_and_restore,
                )
                .await
                .map_err(|e| format!("Clipboard capture task failed: {e}"))
                .and_then(|res| res.map_err(|e| e.to_string()));

                match captured {
                    Ok(Some(selected)) => {
                        if let Err(err) = start_recording_internal(&app_clone, Some(selected)) {
                            emit_pipeline_error(&app_clone, err);
                        }
                    }
                    Ok(None) => {
                        emit_pipeline_error(
                            &app_clone,
                            "No text selected. Highlight text before pressing the Edit Mode shortcut."
                                .to_string(),
                        );
                    }
                    Err(err) => {
                        emit_pipeline_error(&app_clone, err);
                    }
                }
            });
        }
        PipelineState::Recording => {
            let app_clone = app.clone();
            tauri::async_runtime::spawn(async move {
                if let Err(err) = stop_and_process_internal(app_clone.clone(), None).await {
                    emit_pipeline_error(&app_clone, err);
                }
            });
        }
        PipelineState::Processing => {}
    }
}

fn setup_tray(app: &mut tauri::App) -> tauri::Result<()> {
    let open_item = MenuItem::with_id(app, TRAY_OPEN_ID, "Open Flowing Pen", true, None::<&str>)?;
    let toggle_item =
        MenuItem::with_id(app, TRAY_TOGGLE_ID, "Start/Stop Recording", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, TRAY_QUIT_ID, "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open_item, &toggle_item, &quit_item])?;

    let mut builder = TrayIconBuilder::with_id("main-tray")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            TRAY_OPEN_ID => show_main_window(app),
            TRAY_TOGGLE_ID => handle_hotkey_toggle(app.clone()),
            TRAY_QUIT_ID => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon().cloned() {
        builder = builder.icon(icon);
    }

    builder.build(app)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let initial_config = config::load_or_create_config().unwrap_or_default();
    let initial_hotkey = initial_config.hotkey.clone();
    let initial_edit_hotkey = initial_config.edit_mode_hotkey.clone();

    tauri::Builder::default()
        .manage(AppState::new(initial_config))
        .on_window_event(|window, event| {
            if window.label() == "main" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .setup(move |app| {
            setup_tray(app)?;

            let dictate_handle = app.handle().clone();
            let edit_handle = app.handle().clone();
            if let Err(err) = hotkey::register_hotkeys(
                &initial_hotkey,
                &initial_edit_hotkey,
                move || handle_hotkey_toggle(dictate_handle.clone()),
                move || handle_edit_mode_toggle(edit_handle.clone()),
            ) {
                emit_pipeline_error(app.handle(), err.to_string());
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            update_config,
            secrets::save_api_key,
            secrets::delete_api_key,
            secrets::has_api_key,
            get_pipeline_state,
            start_recording,
            stop_and_process,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
