pub mod audio;
pub mod clipboard;
pub mod config;
pub mod hotkey;
pub mod providers;
pub mod secrets;

use audio::AudioRecorder;
use config::AppConfig;
use secrets::ApiKeySlot;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State};

pub const PIPELINE_STATE_EVENT: &str = "pipeline-state-changed";
pub const PIPELINE_ERROR_EVENT: &str = "pipeline-error";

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
}

impl AppState {
    pub fn new(initial_config: AppConfig) -> Self {
        Self {
            config: Mutex::new(initial_config),
            pipeline_state: Mutex::new(PipelineState::Idle),
            recorder: Mutex::new(None),
        }
    }
}

fn set_pipeline_state(app: &AppHandle, state: PipelineState) {
    let app_state = app.state::<AppState>();
    if let Ok(mut guard) = app_state.pipeline_state.lock() {
        *guard = state;
    }
    let _ = app.emit(PIPELINE_STATE_EVENT, state);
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
fn update_config(new_config: AppConfig, state: State<'_, AppState>) -> Result<AppConfig, String> {
    new_config.validate().map_err(|e| e.to_string())?;
    config::save_config(&new_config).map_err(|e| e.to_string())?;
    let mut guard = state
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
    start_recording_internal(&app)
}

fn start_recording_internal(app: &AppHandle) -> Result<(), String> {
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

    let recorder = AudioRecorder::start(max_record_seconds).map_err(|e| e.to_string())?;
    {
        let mut rec_guard = app_state
            .recorder
            .lock()
            .map_err(|_| "Recorder state lock poisoned".to_string())?;
        *rec_guard = Some(recorder);
    }

    set_pipeline_state(app, PipelineState::Recording);
    Ok(())
}

#[tauri::command]
async fn stop_and_process(app: AppHandle, selected_text: Option<String>) -> Result<String, String> {
    stop_and_process_internal(app, selected_text).await
}

async fn stop_and_process_internal(
    app: AppHandle,
    selected_text: Option<String>,
) -> Result<String, String> {
    let (recorder, cfg) = {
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

        (rec, cfg)
    };

    set_pipeline_state(&app, PipelineState::Processing);

    let result = async {
        let wav_bytes = tauri::async_runtime::spawn_blocking(move || recorder.stop())
            .await
            .map_err(|e| format!("Audio stop task failed: {e}"))?
            .map_err(|e| e.to_string())?;

        let stt_key = secrets::get_api_key(ApiKeySlot::Stt).map_err(|e| e.to_string())?;
        let raw_transcript = providers::transcribe_audio(wav_bytes, &cfg, stt_key.as_deref())
            .await
            .map_err(|e| e.to_string())?;

        let llm_key = secrets::get_api_key(ApiKeySlot::Llm).map_err(|e| e.to_string())?;
        let final_text =
            providers::cleanup_transcript(&raw_transcript, selected_text.as_deref(), &cfg, llm_key.as_deref())
                .await
                .map_err(|e| e.to_string())?;

        let text_for_paste = final_text.clone();
        if !text_for_paste.is_empty() {
            tauri::async_runtime::spawn_blocking(move || clipboard::paste_and_restore(&text_for_paste))
                .await
                .map_err(|e| format!("Clipboard task failed: {e}"))?
                .map_err(|e| e.to_string())?;
        }

        Ok::<String, String>(final_text)
    }
    .await;

    set_pipeline_state(&app, PipelineState::Idle);
    result
}

fn handle_hotkey_toggle(app: AppHandle) {
    let current = {
        let app_state = app.state::<AppState>();
        let guard = match app_state.pipeline_state.lock() {
            Ok(guard) => guard,
            Err(_) => return,
        };
        *guard
    };

    match current {
        PipelineState::Idle => {
            if let Err(err) = start_recording_internal(&app) {
                let _ = app.emit(PIPELINE_ERROR_EVENT, err);
            }
        }
        PipelineState::Recording => {
            let app_clone = app.clone();
            tauri::async_runtime::spawn(async move {
                if let Err(err) = stop_and_process_internal(app_clone.clone(), None).await {
                    let _ = app_clone.emit(PIPELINE_ERROR_EVENT, err);
                }
            });
        }
        PipelineState::Processing => {
            // Ignore re-entrant toggle while an STT/LLM request is in flight.
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let initial_config = config::load_or_create_config().unwrap_or_default();
    let initial_hotkey = initial_config.hotkey.clone();

    tauri::Builder::default()
        .manage(AppState::new(initial_config))
        .setup(move |app| {
            let handle = app.handle().clone();
            if let Err(err) = hotkey::register_toggle_hotkey(&initial_hotkey, move || {
                handle_hotkey_toggle(handle.clone());
            }) {
                #[cfg(debug_assertions)]
                eprintln!("Failed to register global hotkey '{initial_hotkey}': {err}");
                let _ = app.handle().emit(PIPELINE_ERROR_EVENT, err.to_string());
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
