pub mod app_context;
pub mod audio;
pub mod clipboard;
pub mod config;
pub mod hotkey;
pub mod local_whisper;
pub mod providers;
pub mod secrets;
pub mod stats;

use app_context::{detect_foreground_process, detect_foreground_window_title};
use audio::AudioRecorder;
use config::AppConfig;
use global_hotkey::HotKeyState;
use secrets::ApiKeySlot;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, State, WindowEvent};

pub const PIPELINE_STATE_EVENT: &str = "pipeline-state-changed";
pub const PIPELINE_ERROR_EVENT: &str = "pipeline-error";
pub const PIPELINE_WARNING_EVENT: &str = "pipeline-warning";
pub const PIPELINE_CONTEXT_EVENT: &str = "pipeline-context";
pub const PIPELINE_SUCCESS_EVENT: &str = "pipeline-success";
pub const AUDIO_LEVEL_EVENT: &str = "audio-level";
pub const HISTORY_UPDATED_EVENT: &str = "history-updated";
pub const DICTATION_METRICS_EVENT: &str = "dictation-metrics";
pub const HOTKEYS_PAUSED_EVENT: &str = "hotkeys-paused-changed";
pub const SCRATCHPAD_MODE_EVENT: &str = "scratchpad-mode-changed";
pub const SCRATCHPAD_UPDATED_EVENT: &str = "scratchpad-updated";

/// RAM-only latency and routing telemetry for the most recent dictation/edit run.
/// Never persisted or logged; contains zero transcript text.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LastDictationMetrics {
    #[serde(default)]
    pub audio_ms: u64,
    pub stt_ms: u64,
    pub llm_ms: u64,
    pub total_ms: u64,
    pub route: String,
    #[serde(default)]
    pub engine: String,
    #[serde(default)]
    pub smart_mode: String,
    pub diff_guard_triggered: bool,
    pub paste_mode: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_url: String,
}

#[derive(Debug, Deserialize)]
struct GitHubReleaseResponse {
    tag_name: String,
    html_url: String,
}

/// Parses a `major.minor.patch` version string (optionally prefixed with `v`/`V`).
fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let mut parts = trimmed.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch_part = parts.next()?;
    let patch = patch_part
        .split(['-', '+'])
        .next()?
        .parse::<u64>()
        .ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

/// Returns `true` when `latest` is strictly newer than `current` using semver ordering.
pub fn is_newer_version(current: &str, latest: &str) -> bool {
    match (parse_semver(current), parse_semver(latest)) {
        (Some(cur), Some(lat)) => lat > cur,
        _ => false,
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct DiagnosticsSummary {
    pub version: String,
    pub config_path: String,
    pub log_path: String,
    pub recent_logs: String,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct AudioLevelPayload {
    pub level: f32,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct MicLevelTestResult {
    pub peak: f32,
    pub rms: f32,
    pub samples: usize,
}

const TRAY_OPEN_ID: &str = "open";
const TRAY_TOGGLE_ID: &str = "toggle";
const TRAY_COPY_LAST_ID: &str = "copy-last";
const TRAY_REPASTE_LAST_ID: &str = "repaste-last";
const TRAY_COPY_RAW_ID: &str = "copy-raw";
const TRAY_SMART_MODES_ID: &str = "smart-modes-toggle";
const TRAY_PAUSE_HOTKEYS_ID: &str = "pause-hotkeys";
const TRAY_PROJ_DICT_NONE_ID: &str = "proj-dict-none";
const TRAY_PROJ_DICT_PREFIX: &str = "proj-dict:";
const TRAY_QUIT_ID: &str = "quit";
const DOCK_MENU_TOGGLE_ID: &str = "dock-toggle";
const DOCK_MENU_PAUSE_HOTKEYS_ID: &str = "dock-pause-hotkeys";
const DOCK_MENU_SCRATCHPAD_MODE_ID: &str = "dock-scratchpad-mode";
const DOCK_MENU_COPY_SCRATCHPAD_ID: &str = "dock-copy-scratchpad";
const DOCK_MENU_COPY_LAST_ID: &str = "dock-copy-last";
const DOCK_MENU_REPASTE_LAST_ID: &str = "dock-repaste-last";
const DOCK_MENU_RETRANSCRIBE_ID: &str = "dock-retranscribe-last";
const DOCK_MENU_UNDO_LAST_ID: &str = "dock-undo-last";
const DOCK_MENU_OPEN_SETTINGS_ID: &str = "dock-open-settings";
const DOCK_MENU_MIC_DEFAULT_ID: &str = "dock-mic-default";
const DOCK_MENU_MIC_PREFIX: &str = "dock-mic-dev:";
const MAX_DIAGNOSTIC_LOG_BYTES: u64 = 256 * 1024;
pub const HISTORY_CAPACITY: usize = 15;
pub const RECENT_DICTATIONS_CAPACITY: usize = 10;

/// RAM-only metadata entry for the last 10 successful dictations.
/// Never written to disk or logged.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RecentDictation {
    pub id: u64,
    pub text: String,
    pub engine: String,
    pub smart_mode: String,
    pub timestamp_ms: u64,
    #[serde(default)]
    pub pinned: bool,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct SessionStats {
    pub dictations: u64,
    pub words: u64,
    pub recording_ms: u64,
    pub avg_wpm: u64,
}

/// Computes rounded average words-per-minute for RAM-only session stats.
pub fn compute_avg_wpm(words: u64, recording_ms: u64) -> u64 {
    if words == 0 || recording_ms == 0 {
        return 0;
    }
    ((words as f64) / (recording_ms as f64 / 60_000.0)).round() as u64
}

pub fn retain_pinned_or_clear(entries: &mut VecDeque<RecentDictation>, force: bool) {
    if force {
        entries.clear();
    } else {
        entries.retain(|e| e.pinned);
    }
}

/// Joins only pinned dictation texts with blank lines (`"\n\n"`). Returns `""` when none are pinned.
pub fn format_pinned_plain_text(entries: &[RecentDictation]) -> String {
    entries
        .iter()
        .filter(|e| e.pinned)
        .map(|e| e.text.as_str())
        .collect::<Vec<_>>()
        .join("\n\n")
}

pub fn format_pinned_dictations(entries: &VecDeque<RecentDictation>) -> Option<(String, usize)> {
    let pinned: Vec<&str> = entries
        .iter()
        .filter(|e| e.pinned)
        .map(|e| e.text.as_str())
        .collect();
    if pinned.is_empty() {
        None
    } else {
        let count = pinned.len();
        Some((pinned.join("\n\n"), count))
    }
}

/// Formats recent dictation entries into a clean Markdown report with timestamps,
/// smart mode/engine context, and text. Returns an empty string when `entries` is empty.
pub fn format_history_markdown(entries: &[RecentDictation]) -> String {
    if entries.is_empty() {
        return String::new();
    }
    let body = entries
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let pin_tag = if e.pinned { " [Pinned]" } else { "" };
            format!(
                "- **{}**{} — `{}` · `{}` · `{}` ms\n  > {}",
                i + 1,
                pin_tag,
                e.smart_mode,
                e.engine,
                e.timestamp_ms,
                e.text.replace('\n', "\n  > ")
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!("## Flowing Pen — Recent Dictations\n\n{body}\n")
}

/// Formats a UTC `history-YYYYMMDD-HHMMSS.md` filename from Unix seconds without extra crates.
fn format_history_filename_utc(unix_secs: u64) -> String {
    let days = (unix_secs / 86_400) as i64;
    let secs_of_day = unix_secs % 86_400;
    let hh = secs_of_day / 3_600;
    let mm = (secs_of_day % 3_600) / 60;
    let ss = secs_of_day % 60;
    // Howard Hinnant's civil_from_days algorithm (days since 1970-01-01).
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let mut y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    if m <= 2 {
        y += 1;
    }
    format!("history-{y:04}{m:02}{d:02}-{hh:02}{mm:02}{ss:02}.md")
}

#[tauri::command]
fn export_history_markdown(state: State<'_, AppState>) -> Result<String, String> {
    let entries: Vec<RecentDictation> = state
        .recent_dictations
        .lock()
        .map(|g| g.iter().cloned().collect())
        .map_err(|_| "Recent dictations lock poisoned".to_string())?;
    let markdown = format_history_markdown(&entries);
    if markdown.is_empty() {
        return Err("No recent dictations available to export.".to_string());
    }
    let cfg_path = config::config_path().map_err(|e| e.to_string())?;
    let dir = cfg_path
        .parent()
        .ok_or_else(|| "Unable to resolve parent config directory.".to_string())?;
    fs::create_dir_all(dir)
        .map_err(|e| format!("Failed to create config directory {}: {e}", dir.display()))?;
    let unix_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let filename = format_history_filename_utc(unix_secs);
    let out_path = dir.join(&filename);
    fs::write(&out_path, markdown.as_bytes())
        .map_err(|e| format!("Failed to write history export {}: {e}", out_path.display()))?;
    Ok(filename)
}

/// Formats recent dictation entries as Markdown (`as_markdown = true`) or plain text.
pub fn format_history_export(entries: &VecDeque<RecentDictation>, as_markdown: bool) -> String {
    if entries.is_empty() {
        return String::new();
    }
    if as_markdown {
        let body = entries
            .iter()
            .enumerate()
            .map(|(i, e)| {
                let pin_tag = if e.pinned { "[Pinned] " } else { "" };
                format!(
                    "### {}. {}{} · {}\n\n{}",
                    i + 1,
                    pin_tag,
                    e.smart_mode,
                    e.engine,
                    e.text
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n---\n\n");
        format!("## Flowing Pen — Recent Dictations\n\n{body}")
    } else {
        entries
            .iter()
            .map(|e| {
                let pin_tag = if e.pinned { "[PINNED] " } else { "" };
                format!("{pin_tag}[{} | {}]\n{}", e.smart_mode, e.engine, e.text)
            })
            .collect::<Vec<_>>()
            .join("\n\n---\n\n")
    }
}

pub fn push_recent_dictation_entry(
    entries: &mut VecDeque<RecentDictation>,
    id: u64,
    text: String,
    engine: String,
    smart_mode: String,
    timestamp_ms: u64,
) {
    if text.trim().is_empty() {
        return;
    }
    entries.push_front(RecentDictation {
        id,
        text,
        engine,
        smart_mode,
        timestamp_ms,
        pinned: false,
    });
    while entries.len() > RECENT_DICTATIONS_CAPACITY {
        if let Some(pos) = entries.iter().rposition(|e| !e.pinned) {
            entries.remove(pos);
        } else {
            break;
        }
    }
}

/// Bounded, RAM-only ring buffer storing the most recent dictation/edit outputs.
/// Never written to disk or diagnostics.
#[derive(Debug, Default)]
pub struct HistoryBuffer {
    entries: VecDeque<String>,
}

impl HistoryBuffer {
    pub fn push(&mut self, text: String) {
        if text.trim().is_empty() {
            return;
        }
        self.entries.push_front(text);
        while self.entries.len() > HISTORY_CAPACITY {
            self.entries.pop_back();
        }
    }

    pub fn list(&self) -> Vec<String> {
        self.entries.iter().cloned().collect()
    }

    pub fn latest(&self) -> Option<String> {
        self.entries.front().cloned()
    }

    pub fn pop_latest(&mut self) -> Option<String> {
        self.entries.pop_front()
    }

    pub fn get(&self, index: usize) -> Option<String> {
        self.entries.get(index).cloned()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

/// Resolves the final text to paste after STT and LLM cleanup.
///
/// In Dictation mode (`!is_edit_mode`), an LLM failure falls back to the raw STT
/// transcript with deterministic voice snippet expansion. In Edit Mode, LLM errors
/// propagate so selected text is never overwritten with an unedited instruction.
pub fn resolve_dictation_output(
    raw_transcript: &str,
    llm_result: Result<String, String>,
    is_edit_mode: bool,
    snippets: &[config::Snippet],
) -> Result<(String, bool), String> {
    resolve_dictation_output_for_app(raw_transcript, llm_result, is_edit_mode, snippets, None, None)
}

pub fn resolve_dictation_output_for_app(
    raw_transcript: &str,
    llm_result: Result<String, String>,
    is_edit_mode: bool,
    snippets: &[config::Snippet],
    app_name: Option<&str>,
    window_title: Option<&str>,
) -> Result<(String, bool), String> {
    if is_edit_mode {
        return llm_result.map(|text| (text, false));
    }

    match llm_result {
        Ok(cleaned) => Ok((
            providers::apply_voice_snippets_for_app(&cleaned, snippets, app_name, window_title),
            false,
        )),
        Err(_) => Ok((
            providers::apply_voice_snippets_for_app(
                raw_transcript.trim(),
                snippets,
                app_name,
                window_title,
            ),
            true,
        )),
    }
}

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
    pub pending_window_title: Mutex<Option<String>>,
    pub last_app_context: Mutex<(String, String)>,
    pub history: Mutex<HistoryBuffer>,
    pub recent_dictations: Mutex<VecDeque<RecentDictation>>,
    pub next_recent_id: std::sync::atomic::AtomicU64,
    pub last_raw_transcript: Mutex<Option<String>>,
    pub last_metrics: Mutex<Option<LastDictationMetrics>>,
    pub local_whisper: local_whisper::LocalWhisperManager,
    pub user_requested_quit: AtomicBool,
    pub audio_ducked: AtomicBool,
    pub hotkeys_paused: AtomicBool,
    pub dictate_to_scratchpad: AtomicBool,
    pub dock_manually_hidden: AtomicBool,
    pub last_audio_wav: Mutex<Option<Vec<u8>>>,
    pub scratchpad: Mutex<String>,
    pub last_cleared_scratchpad: Mutex<Option<String>>,
    pub last_cleared_history: Mutex<Option<Vec<RecentDictation>>>,
    pub last_paste_context: Mutex<Option<(char, Instant)>>,
    pub last_clipboard_before_paste: Mutex<Option<String>>,
    pub stats: Mutex<stats::DictationStats>,
    pub session_dictations: std::sync::atomic::AtomicU64,
    pub session_words: std::sync::atomic::AtomicU64,
    pub session_recording_ms: std::sync::atomic::AtomicU64,
}

impl AppState {
    pub fn new(initial_config: AppConfig) -> Self {
        Self {
            config: Mutex::new(initial_config),
            pipeline_state: Mutex::new(PipelineState::Idle),
            recorder: Mutex::new(None),
            pending_selected_text: Mutex::new(None),
            pending_app_name: Mutex::new(None),
            pending_window_title: Mutex::new(None),
            last_app_context: Mutex::new((String::new(), String::new())),
            history: Mutex::new(HistoryBuffer::default()),
            recent_dictations: Mutex::new(VecDeque::new()),
            next_recent_id: std::sync::atomic::AtomicU64::new(1),
            last_raw_transcript: Mutex::new(None),
            last_metrics: Mutex::new(None),
            local_whisper: local_whisper::LocalWhisperManager::default(),
            user_requested_quit: AtomicBool::new(false),
            audio_ducked: AtomicBool::new(false),
            hotkeys_paused: AtomicBool::new(false),
            dictate_to_scratchpad: AtomicBool::new(false),
            dock_manually_hidden: AtomicBool::new(false),
            last_audio_wav: Mutex::new(None),
            scratchpad: Mutex::new(String::new()),
            last_cleared_scratchpad: Mutex::new(None),
            last_cleared_history: Mutex::new(None),
            last_paste_context: Mutex::new(None),
            last_clipboard_before_paste: Mutex::new(None),
            stats: Mutex::new(stats::load_stats()),
            session_dictations: std::sync::atomic::AtomicU64::new(0),
            session_words: std::sync::atomic::AtomicU64::new(0),
            session_recording_ms: std::sync::atomic::AtomicU64::new(0),
        }
    }
}

pub fn apply_hotkeys_paused(flag: &AtomicBool, paused: bool) -> bool {
    flag.store(paused, Ordering::SeqCst);
    flag.load(Ordering::SeqCst)
}

#[tauri::command]
fn get_hotkeys_paused(state: State<'_, AppState>) -> bool {
    state.hotkeys_paused.load(Ordering::SeqCst)
}

#[tauri::command]
fn set_hotkeys_paused(app: AppHandle, paused: bool) -> bool {
    let next = {
        let app_state = app.state::<AppState>();
        apply_hotkeys_paused(&app_state.hotkeys_paused, paused)
    };
    let _ = app.emit(HOTKEYS_PAUSED_EVENT, next);
    let cfg_opt = app
        .state::<AppState>()
        .config
        .lock()
        .ok()
        .map(|c| c.clone());
    if let Some(cfg) = cfg_opt {
        rebuild_tray_menu(&app, &cfg);
    }
    log_diagnostic(&format!("hotkeys_paused_changed: paused={next}"));
    next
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

fn emit_pipeline_warning(app: &AppHandle, message: String) {
    let _ = app.emit(PIPELINE_WARNING_EVENT, message);

    if let Some(pill) = app.get_webview_window("pill") {
        position_pill_bottom_center(app);
        let _ = pill.show();
        let app_clone = app.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(1600)).await;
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

const DOCK_SNAP_THRESHOLD_PX: i32 = 24;
const DOCK_EDGE_MARGIN_PX: i32 = 12;

fn snap_dock_position(
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    bounds: (i32, i32, i32, i32),
    threshold: i32,
) -> (i32, i32) {
    let (left, top, right, bottom) = bounds;
    let margin = DOCK_EDGE_MARGIN_PX;

    let min_x = left + margin;
    let max_x = (right - width - margin).max(min_x);
    let center_x = left + ((right - left - width) / 2);

    let min_y = top + margin;
    let max_y = (bottom - height - margin).max(min_y);

    let mut sx = x.clamp(left, (right - width).max(left));
    let mut sy = y.clamp(top, (bottom - height).max(top));

    if (sx - center_x).abs() <= threshold {
        sx = center_x;
    } else if (sx - min_x).abs() <= threshold {
        sx = min_x;
    } else if (sx - max_x).abs() <= threshold {
        sx = max_x;
    }

    if (sy - min_y).abs() <= threshold {
        sy = min_y;
    } else if (sy - max_y).abs() <= threshold {
        sy = max_y;
    }

    (sx, sy)
}

fn is_rect_covering_bounds(
    rect: (i32, i32, i32, i32),
    monitor_bounds: &[(i32, i32, i32, i32)],
) -> bool {
    let (rl, rt, rr, rb) = rect;
    monitor_bounds.iter().any(|&(ml, mt, mr, mb)| {
        rl <= ml + 1 && rt <= mt + 1 && rr >= mr - 1 && rb >= mb - 1
    })
}

#[cfg(windows)]
fn is_foreground_window_fullscreen(monitor_bounds: &[(i32, i32, i32, i32)]) -> bool {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetDesktopWindow, GetForegroundWindow, GetShellWindow, GetWindowRect,
        GetWindowThreadProcessId,
    };

    if monitor_bounds.is_empty() {
        return false;
    }

    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return false;
        }
        if hwnd == GetDesktopWindow() || hwnd == GetShellWindow() {
            return false;
        }
        let mut fg_pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut fg_pid);
        if fg_pid == GetCurrentProcessId() {
            return false;
        }
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if GetWindowRect(hwnd, &mut rect) == 0 {
            return false;
        }
        is_rect_covering_bounds(
            (rect.left, rect.top, rect.right, rect.bottom),
            monitor_bounds,
        )
    }
}

#[cfg(not(windows))]
fn is_foreground_window_fullscreen(_monitor_bounds: &[(i32, i32, i32, i32)]) -> bool {
    false
}

fn is_point_visible_on_bounds(
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    bounds: &[(i32, i32, u32, u32)],
) -> bool {
    let cx = x.saturating_add(width / 2);
    let cy = y.saturating_add(height / 2);
    bounds.iter().any(|&(bx, by, bw, bh)| {
        let right = bx.saturating_add(bw as i32);
        let bottom = by.saturating_add(bh as i32);
        cx >= bx && cx < right && cy >= by && cy < bottom
    })
}

fn position_dock_bottom_center(app: &AppHandle) {
    let Some(dock) = app.get_webview_window("dock") else {
        return;
    };
    if let Ok(Some(monitor)) = dock.primary_monitor() {
        let screen_size = monitor.size();
        let screen_pos = monitor.position();
        let dock_size = dock.outer_size().unwrap_or(tauri::PhysicalSize {
            width: 76,
            height: 32,
        });
        let x = screen_pos.x + ((screen_size.width as i32 - dock_size.width as i32) / 2);
        let y = screen_pos.y + screen_size.height as i32 - dock_size.height as i32 - 12;
        let _ = dock.set_position(PhysicalPosition::new(x, y));
    }
}

fn restore_dock_position(app: &AppHandle) {
    let Some(dock) = app.get_webview_window("dock") else {
        return;
    };
    let saved = app
        .state::<AppState>()
        .config
        .lock()
        .ok()
        .and_then(|c| c.dock_pill_x.zip(c.dock_pill_y));

    if let Some((x, y)) = saved {
        let dock_size = dock.outer_size().unwrap_or(tauri::PhysicalSize {
            width: 76,
            height: 32,
        });
        let mut bounds: Vec<(i32, i32, u32, u32)> = dock
            .available_monitors()
            .unwrap_or_default()
            .into_iter()
            .map(|m| (m.position().x, m.position().y, m.size().width, m.size().height))
            .collect();
        if bounds.is_empty() {
            if let Ok(Some(primary)) = dock.primary_monitor() {
                bounds.push((
                    primary.position().x,
                    primary.position().y,
                    primary.size().width,
                    primary.size().height,
                ));
            }
        }
        if is_point_visible_on_bounds(x, y, dock_size.width as i32, dock_size.height as i32, &bounds)
        {
            let _ = dock.set_position(PhysicalPosition::new(x, y));
            return;
        }
    }
    position_dock_bottom_center(app);
}

fn sync_dock_visibility(app: &AppHandle, enabled: bool) {
    let Some(dock) = app.get_webview_window("dock") else {
        return;
    };
    if enabled {
        restore_dock_position(app);
        let _ = dock.set_always_on_top(true);
        let _ = dock.show();
    } else {
        let _ = dock.hide();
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

    let (
        dictate_hk,
        edit_hk,
        toggle_dock_hk,
        pause_hk,
        undo_hk,
        copy_last_hk,
        retranscribe_hk,
        scratchpad_hk,
    ) = (
        new_config.hotkey.clone(),
        new_config.edit_mode_hotkey.clone(),
        new_config.toggle_dock_hotkey.trim().to_string(),
        new_config.pause_hotkey.trim().to_string(),
        new_config.undo_hotkey.trim().to_string(),
        new_config.copy_last_hotkey.trim().to_string(),
        new_config.retranscribe_hotkey.trim().to_string(),
        new_config.scratchpad_hotkey.trim().to_string(),
    );
    for opt in [
        &toggle_dock_hk,
        &pause_hk,
        &undo_hk,
        &copy_last_hk,
        &retranscribe_hk,
        &scratchpad_hk,
    ] {
        if !opt.is_empty() {
            hotkey::parse_hotkey(opt).map_err(|e| e.to_string())?;
        }
    }
    let (tx, rx) = mpsc::channel::<Result<(), String>>();
    let app_for_main = app.clone();
    app_for_main
        .run_on_main_thread(move || {
            let res = hotkey::reregister_hotkeys(
                &dictate_hk,
                &edit_hk,
                &toggle_dock_hk,
                &pause_hk,
                &undo_hk,
                &copy_last_hk,
                &retranscribe_hk,
                &scratchpad_hk,
            )
            .map_err(|e| e.to_string());
            let _ = tx.send(res);
        })
        .map_err(|e| format!("Failed to schedule hotkey update on main thread: {e}"))?;

    match rx.recv() {
        Ok(Ok(())) => {
            log_diagnostic(&format!(
                "hotkey_reregistered: dictate='{}' edit='{}' toggle_dock='{}' pause='{}' undo='{}' copy_last='{}' retranscribe='{}' scratchpad='{}'",
                new_config.hotkey,
                new_config.edit_mode_hotkey,
                new_config.toggle_dock_hotkey,
                new_config.pause_hotkey,
                new_config.undo_hotkey,
                new_config.copy_last_hotkey,
                new_config.retranscribe_hotkey,
                new_config.scratchpad_hotkey
            ));
        }
        Ok(Err(err)) => {
            log_diagnostic(&format!(
                "hotkey_reregister_failed: dictate='{}' edit='{}' toggle_dock='{}' pause='{}' undo='{}' copy_last='{}' retranscribe='{}' scratchpad='{}' err={err} (previous hotkeys restored)",
                new_config.hotkey,
                new_config.edit_mode_hotkey,
                new_config.toggle_dock_hotkey,
                new_config.pause_hotkey,
                new_config.undo_hotkey,
                new_config.copy_last_hotkey,
                new_config.retranscribe_hotkey,
                new_config.scratchpad_hotkey
            ));
            return Err(err);
        }
        Err(_) => return Err("Main thread dropped hotkey update channel".to_string()),
    }

    let mut normalized = new_config;
    normalized.auto_stop_silence_ms =
        config::clamp_auto_stop_silence_ms(normalized.auto_stop_silence_ms);
    normalized.dock_idle_opacity = config::clamp_dock_idle_opacity(normalized.dock_idle_opacity);
    normalized.toggle_dock_hotkey = normalized.toggle_dock_hotkey.trim().to_string();
    normalized.pause_hotkey = normalized.pause_hotkey.trim().to_string();
    normalized.undo_hotkey = normalized.undo_hotkey.trim().to_string();
    normalized.copy_last_hotkey = normalized.copy_last_hotkey.trim().to_string();
    normalized.retranscribe_hotkey = normalized.retranscribe_hotkey.trim().to_string();
    normalized.scratchpad_hotkey = normalized.scratchpad_hotkey.trim().to_string();
    if normalized.always_show_dock_pill || normalized.dock_pill_enabled {
        app.state::<AppState>()
            .dock_manually_hidden
            .store(false, Ordering::SeqCst);
    }
    if let Ok(path) = config::config_path() {
        if let Err(err) = config::rotate_config_backups(&path, 3) {
            log_diagnostic(&format!("config_backup_rotate_failed: {err}"));
        }
    }
    config::save_config(&normalized).map_err(|e| e.to_string())?;
    sync_dock_visibility(
        &app,
        normalized.always_show_dock_pill || normalized.dock_pill_enabled,
    );
    rebuild_tray_menu(&app, &normalized);

    let app_state = app.state::<AppState>();
    let mut guard = app_state
        .config
        .lock()
        .map_err(|_| "Config state lock poisoned".to_string())?;
    *guard = normalized.clone();
    drop(guard);
    let _ = app.emit("config-updated", &normalized);
    Ok(normalized)
}

#[tauri::command]
fn get_pipeline_state(state: State<'_, AppState>) -> Result<PipelineState, String> {
    state
        .pipeline_state
        .lock()
        .map(|guard| *guard)
        .map_err(|_| "Pipeline state lock poisoned".to_string())
}

fn record_stats_for_dictation(app: &AppHandle, text: &str, recording_ms: u64) {
    let app_state = app.state::<AppState>();
    let today = stats::today_utc_date();
    let words = stats::count_words(text);
    if words > 0 {
        app_state
            .session_dictations
            .fetch_add(1, Ordering::SeqCst);
        app_state.session_words.fetch_add(words, Ordering::SeqCst);
        app_state
            .session_recording_ms
            .fetch_add(recording_ms, Ordering::SeqCst);
    }
    let updated = {
        let Ok(mut guard) = app_state.stats.lock() else {
            return;
        };
        stats::record_dictation_on(&mut guard, text, &today);
        guard.clone()
    };
    let _ = stats::save_stats(&updated);
}

pub fn reset_session_metrics(
    dictations: &std::sync::atomic::AtomicU64,
    words: &std::sync::atomic::AtomicU64,
    recording_ms: &std::sync::atomic::AtomicU64,
) -> SessionStats {
    dictations.store(0, Ordering::SeqCst);
    words.store(0, Ordering::SeqCst);
    recording_ms.store(0, Ordering::SeqCst);
    SessionStats {
        dictations: 0,
        words: 0,
        recording_ms: 0,
        avg_wpm: 0,
    }
}

#[tauri::command]
fn get_session_stats(state: State<'_, AppState>) -> SessionStats {
    let dictations = state.session_dictations.load(Ordering::SeqCst);
    let words = state.session_words.load(Ordering::SeqCst);
    let recording_ms = state.session_recording_ms.load(Ordering::SeqCst);
    SessionStats {
        dictations,
        words,
        recording_ms,
        avg_wpm: compute_avg_wpm(words, recording_ms),
    }
}

#[tauri::command]
fn reset_session_stats(state: State<'_, AppState>) -> SessionStats {
    let zeroed = reset_session_metrics(
        &state.session_dictations,
        &state.session_words,
        &state.session_recording_ms,
    );
    log_diagnostic("session_stats_reset");
    zeroed
}

#[tauri::command]
async fn restore_previous_config_backup(app: AppHandle) -> Result<AppConfig, String> {
    let path = config::config_path().map_err(|e| e.to_string())?;
    let restored = config::load_latest_config_backup(&path)?;
    update_config(app, restored).await
}

#[tauri::command]
async fn restore_config_backup(app: AppHandle, slot_name: String) -> Result<AppConfig, String> {
    if !config::validate_backup_slot_name(&slot_name) {
        return Err(format!("Invalid backup slot name: '{slot_name}'"));
    }
    let cfg_path = config::config_path().map_err(|e| e.to_string())?;
    let dir = cfg_path
        .parent()
        .ok_or_else(|| "Unable to resolve parent config directory.".to_string())?;
    let backup_path = dir.join(&slot_name);
    if !backup_path.exists() {
        return Err(format!("Backup slot '{slot_name}' does not exist."));
    }
    let contents = fs::read_to_string(&backup_path)
        .map_err(|e| format!("Failed to read backup '{slot_name}': {e}"))?;
    let restored = config::import_safe_config_json(&contents, &AppConfig::default())?;
    update_config(app, restored).await
}

#[tauri::command]
fn get_stats(state: State<'_, AppState>) -> Result<stats::DictationStats, String> {
    state
        .stats
        .lock()
        .map(|g| g.clone())
        .map_err(|_| "Stats lock poisoned".to_string())
}

#[tauri::command]
fn reset_stats(state: State<'_, AppState>) -> Result<stats::DictationStats, String> {
    let fresh = stats::DictationStats::default();
    {
        let mut guard = state
            .stats
            .lock()
            .map_err(|_| "Stats lock poisoned".to_string())?;
        *guard = fresh.clone();
    }
    stats::save_stats(&fresh).map_err(|e| e.to_string())?;
    let _ = reset_session_metrics(
        &state.session_dictations,
        &state.session_words,
        &state.session_recording_ms,
    );
    log_diagnostic("stats_reset");
    Ok(fresh)
}

#[tauri::command]
fn get_hotkey_health(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let cfg = state
        .config
        .lock()
        .map_err(|_| "Config state lock poisoned".to_string())?;
    Ok(config::check_hotkey_health(&cfg))
}

#[tauri::command]
fn play_sound_cue_preview(kind: String) -> Result<(), String> {
    let cue = match kind.trim().to_ascii_lowercase().as_str() {
        "start" => audio::AudioCue::Start,
        "stop" => audio::AudioCue::Stop,
        "cancel" => audio::AudioCue::Cancel,
        "success" => audio::AudioCue::Success,
        other => {
            return Err(format!(
                "Invalid cue kind '{other}'; expected 'start', 'stop', 'cancel', or 'success'."
            ))
        }
    };
    audio::play_audio_cue(cue);
    Ok(())
}

#[tauri::command]
fn copy_history_export(format: String, state: State<'_, AppState>) -> Result<usize, String> {
    let as_markdown = match format.trim().to_ascii_lowercase().as_str() {
        "md" | "markdown" => true,
        "txt" | "text" => false,
        other => {
            return Err(format!(
                "Invalid export format '{other}'; expected 'md' or 'txt'."
            ))
        }
    };
    let guard = state
        .recent_dictations
        .lock()
        .map_err(|_| "Recent dictations lock poisoned".to_string())?;
    let count = guard.len();
    if count == 0 {
        return Err("No recent dictations to export.".to_string());
    }
    let formatted = format_history_export(&guard, as_markdown);
    drop(guard);
    clipboard::write_clipboard_text(&formatted).map_err(|e| e.to_string())?;
    Ok(count)
}

#[tauri::command]
fn copy_pinned_dictations(state: State<'_, AppState>) -> Result<usize, String> {
    let guard = state
        .recent_dictations
        .lock()
        .map_err(|_| "Recent dictations lock poisoned".to_string())?;
    let Some((joined, count)) = format_pinned_dictations(&guard) else {
        return Err("No pinned dictations to copy.".to_string());
    };
    drop(guard);
    clipboard::write_clipboard_text(&joined).map_err(|e| e.to_string())?;
    Ok(count)
}

#[tauri::command]
fn toggle_pin_recent_dictation(
    app: AppHandle,
    id: u64,
    state: State<'_, AppState>,
) -> Result<Vec<RecentDictation>, String> {
    let list = {
        let mut guard = state
            .recent_dictations
            .lock()
            .map_err(|_| "Recent dictations lock poisoned".to_string())?;
        if let Some(item) = guard.iter_mut().find(|e| e.id == id) {
            item.pinned = !item.pinned;
        }
        guard.iter().cloned().collect::<Vec<_>>()
    };
    let _ = app.emit(HISTORY_UPDATED_EVENT, ());
    Ok(list)
}

const MAX_TRANSCRIBE_FILE_BYTES: usize = 50 * 1024 * 1024;

async fn transcribe_wav_bytes_internal(app: &AppHandle, wav_bytes: Vec<u8>) -> Result<String, String> {
    if wav_bytes.is_empty() {
        return Err("Audio file is empty.".to_string());
    }
    if wav_bytes.len() > MAX_TRANSCRIBE_FILE_BYTES {
        return Err("Audio file exceeds the 50 MiB limit.".to_string());
    }

    let cfg = app
        .state::<AppState>()
        .config
        .lock()
        .map(|c| c.clone())
        .map_err(|_| "Config state lock poisoned".to_string())?;
    let mut effective_cfg = cfg.clone();

    let stt_key = if cfg.local_whisper_enabled {
        let status = app
            .state::<AppState>()
            .local_whisper
            .status(&cfg.local_whisper_model, cfg.local_whisper_port);
        if !status.binary_installed {
            return Err("Local Whisper binary is not installed yet. Check Settings.".to_string());
        }
        if !status.model_installed {
            return Err(format!(
                "Local Whisper model '{}' is not downloaded yet.",
                cfg.local_whisper_model
            ));
        }
        if !status.running
            || !local_whisper::is_server_reachable(
                cfg.local_whisper_port,
                std::time::Duration::from_millis(250),
            )
        {
            let app_recover = app.clone();
            let model_recover = cfg.local_whisper_model.clone();
            let port_recover = cfg.local_whisper_port;
            tokio::task::spawn_blocking(move || {
                app_recover.state::<AppState>().local_whisper.ensure_running(
                    &model_recover,
                    port_recover,
                    std::time::Duration::from_secs(6),
                )
            })
            .await
            .map_err(|e| format!("Local Whisper startup failed: {e}"))?
            .map_err(|e| e.to_string())?;
        }
        effective_cfg.stt_base_url = status.endpoint_url;
        None
    } else if providers::is_local_endpoint(&cfg.stt_base_url) {
        secrets::get_api_key(ApiKeySlot::Stt).ok().flatten()
    } else {
        secrets::get_api_key(ApiKeySlot::Stt).map_err(|e| e.to_string())?
    };

    let transcript = providers::transcribe_audio(wav_bytes, &effective_cfg, stt_key.as_deref())
        .await
        .map_err(|e| e.to_string())?;
    let trimmed = transcript.trim();
    Ok(providers::apply_replacements(
        trimmed,
        &cfg.custom_replacements,
    ))
}

#[tauri::command]
async fn transcribe_audio_file(app: AppHandle, path: String) -> Result<String, String> {
    let trimmed = path.trim().trim_matches('"');
    if trimmed.is_empty() {
        return Err("Provide a .wav file path.".to_string());
    }
    let file_path = std::path::Path::new(trimmed);
    let is_wav = file_path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("wav"));
    if !is_wav {
        return Err("Only .wav audio files are supported.".to_string());
    }
    if !file_path.exists() {
        return Err(format!("File not found: {trimmed}"));
    }
    let wav_bytes = std::fs::read(file_path).map_err(|e| format!("Failed to read file: {e}"))?;
    transcribe_wav_bytes_internal(&app, wav_bytes).await
}

#[tauri::command]
async fn transcribe_audio_bytes(
    app: AppHandle,
    filename: String,
    bytes: Vec<u8>,
) -> Result<String, String> {
    let is_wav = std::path::Path::new(filename.trim())
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("wav"));
    if !is_wav {
        return Err("Only .wav audio files are supported.".to_string());
    }
    transcribe_wav_bytes_internal(&app, bytes).await
}

#[tauri::command]
fn get_recent_dictations(state: State<'_, AppState>) -> Result<Vec<RecentDictation>, String> {
    state
        .recent_dictations
        .lock()
        .map(|guard| guard.iter().cloned().collect())
        .map_err(|_| "Recent dictations lock poisoned".to_string())
}

#[tauri::command]
fn has_last_audio(state: State<'_, AppState>) -> bool {
    state
        .last_audio_wav
        .lock()
        .map(|g| g.as_ref().is_some_and(|b| !b.is_empty()))
        .unwrap_or(false)
}

#[tauri::command]
async fn retranscribe_last_audio(app: AppHandle) -> Result<String, String> {
    let wav_bytes = {
        let app_state = app.state::<AppState>();
        let guard = app_state
            .last_audio_wav
            .lock()
            .map_err(|_| "Last audio lock poisoned".to_string())?;
        guard
            .clone()
            .filter(|b| !b.is_empty())
            .ok_or_else(|| "No recent audio buffered in RAM.".to_string())?
    };

    let raw = transcribe_wav_bytes_internal(&app, wav_bytes).await?;
    let snippets = app
        .state::<AppState>()
        .config
        .lock()
        .map(|c| c.voice_snippets.clone())
        .unwrap_or_default();
    let expanded = providers::apply_voice_snippets(&raw, &snippets);
    log_diagnostic(&format!(
        "retranscribed_last_audio (chars={})",
        expanded.chars().count()
    ));
    Ok(expanded)
}

pub fn snapshot_and_clear_unpinned(
    entries: &mut VecDeque<RecentDictation>,
    snapshot: &mut Option<Vec<RecentDictation>>,
) -> bool {
    if !entries.iter().any(|e| !e.pinned) {
        return false;
    }
    *snapshot = Some(entries.iter().cloned().collect());
    entries.retain(|e| e.pinned);
    true
}

pub fn restore_history_snapshot(
    entries: &mut VecDeque<RecentDictation>,
    snapshot: &mut Option<Vec<RecentDictation>>,
) -> bool {
    let Some(saved) = snapshot.take() else {
        return false;
    };
    *entries = saved.into_iter().collect();
    true
}

#[tauri::command]
fn clear_unpinned_history(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<RecentDictation>, String> {
    let remaining: Vec<RecentDictation> = {
        let mut entries = state
            .recent_dictations
            .lock()
            .map_err(|_| "Recent dictations lock poisoned".to_string())?;
        let mut snap = state
            .last_cleared_history
            .lock()
            .map_err(|_| "History snapshot lock poisoned".to_string())?;
        snapshot_and_clear_unpinned(&mut entries, &mut snap);
        entries.iter().cloned().collect()
    };
    let _ = app.emit(HISTORY_UPDATED_EVENT, ());
    Ok(remaining)
}

#[tauri::command]
fn undo_clear_history(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<RecentDictation>, String> {
    let restored: Vec<RecentDictation> = {
        let mut entries = state
            .recent_dictations
            .lock()
            .map_err(|_| "Recent dictations lock poisoned".to_string())?;
        let mut snap = state
            .last_cleared_history
            .lock()
            .map_err(|_| "History snapshot lock poisoned".to_string())?;
        if !restore_history_snapshot(&mut entries, &mut snap) {
            return Err("No cleared history snapshot available to restore.".to_string());
        }
        entries.iter().cloned().collect()
    };
    let _ = app.emit(HISTORY_UPDATED_EVENT, ());
    Ok(restored)
}

#[tauri::command]
fn clear_recent_dictations(
    app: AppHandle,
    state: State<'_, AppState>,
    force: Option<bool>,
) -> Result<(), String> {
    let mut guard = state
        .recent_dictations
        .lock()
        .map_err(|_| "Recent dictations lock poisoned".to_string())?;
    retain_pinned_or_clear(&mut guard, force.unwrap_or(false));
    drop(guard);
    if let Ok(mut audio_guard) = state.last_audio_wav.lock() {
        *audio_guard = None;
    }
    if let Ok(mut paste_guard) = state.last_paste_context.lock() {
        *paste_guard = None;
    }
    if let Ok(mut clip_guard) = state.last_clipboard_before_paste.lock() {
        *clip_guard = None;
    }
    let _ = app.emit(HISTORY_UPDATED_EVENT, ());
    Ok(())
}

#[tauri::command]
async fn repaste_last_dictation(app: AppHandle) -> Result<(), String> {
    let text = {
        let app_state = app.state::<AppState>();
        let guard = app_state
            .recent_dictations
            .lock()
            .map_err(|_| "Recent dictations lock poisoned".to_string())?;
        guard
            .front()
            .map(|entry| entry.text.clone())
            .ok_or_else(|| "No recent dictations available to re-paste.".to_string())?
    };

    let text_for_paste = text.clone();
    let action_label = tauri::async_runtime::spawn_blocking(move || {
        clipboard::paste_with_mode(&text_for_paste, config::DEFAULT_PASTE_MODE)
    })
    .await
    .map_err(|e| format!("Clipboard task failed: {e}"))?
    .map_err(|e| e.to_string())?;

    log_diagnostic(&format!(
        "repasted_last_dictation (chars={})",
        text.chars().count()
    ));
    maybe_play_cue(&app, audio::AudioCue::Success);
    let _ = app.emit(PIPELINE_SUCCESS_EVENT, action_label);
    Ok(())
}

#[tauri::command]
fn get_history(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    state
        .history
        .lock()
        .map(|guard| guard.list())
        .map_err(|_| "History state lock poisoned".to_string())
}

#[tauri::command]
fn clear_history(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let mut guard = state
        .history
        .lock()
        .map_err(|_| "History state lock poisoned".to_string())?;
    guard.clear();
    if let Ok(mut audio_guard) = state.last_audio_wav.lock() {
        *audio_guard = None;
    }
    if let Ok(mut paste_guard) = state.last_paste_context.lock() {
        *paste_guard = None;
    }
    if let Ok(mut clip_guard) = state.last_clipboard_before_paste.lock() {
        *clip_guard = None;
    }
    let _ = app.emit(HISTORY_UPDATED_EVENT, ());
    Ok(())
}

#[tauri::command]
fn undo_last_dictation(app: AppHandle) -> Result<String, String> {
    let (removed_recent, prev_clip) = {
        let app_state = app.state::<AppState>();
        if let Ok(mut audio_guard) = app_state.last_audio_wav.lock() {
            *audio_guard = None;
        }
        if let Ok(mut paste_guard) = app_state.last_paste_context.lock() {
            *paste_guard = None;
        }
        let removed = app_state
            .recent_dictations
            .lock()
            .ok()
            .and_then(|mut r| r.pop_front())
            .is_some();
        if let Ok(mut h) = app_state.history.lock() {
            let _ = h.pop_latest();
        }
        let clip = app_state
            .last_clipboard_before_paste
            .lock()
            .ok()
            .and_then(|mut c| c.take());
        (removed, clip)
    };

    let restored_clip = if let Some(prev) = prev_clip {
        clipboard::write_clipboard_text(&prev)
            .map(|()| true)
            .unwrap_or(false)
    } else {
        false
    };

    let _ = app.emit(HISTORY_UPDATED_EVENT, ());
    log_diagnostic(&format!(
        "undid_last_dictation: removed_recent={removed_recent} restored_clip={restored_clip}"
    ));

    if restored_clip {
        Ok("Undid last dictation & restored previous clipboard.".to_string())
    } else if removed_recent {
        Ok("Cleared last dictation from RAM.".to_string())
    } else {
        Ok("RAM dictation context cleared.".to_string())
    }
}

#[tauri::command]
fn export_snippets_json(state: State<'_, AppState>) -> Result<usize, String> {
    let cfg = state
        .config
        .lock()
        .map_err(|_| "Config state lock poisoned".to_string())?;
    let count = cfg.voice_snippets.len();
    let json = serde_json::to_string_pretty(&cfg.voice_snippets)
        .map_err(|e| format!("Failed to serialize voice snippets: {e}"))?;
    drop(cfg);
    clipboard::write_clipboard_text(&json).map_err(|e| e.to_string())?;
    Ok(count)
}

#[tauri::command]
fn import_snippets_json(app: AppHandle, json: String) -> Result<usize, String> {
    let trimmed = json.trim();
    if trimmed.is_empty() {
        return Err("Snippets JSON is empty.".to_string());
    }
    let incoming: Vec<config::Snippet> = serde_json::from_str(trimmed)
        .map_err(|e| format!("Invalid snippets JSON array: {e}"))?;
    let (updated, added) = {
        let app_state = app.state::<AppState>();
        let mut guard = app_state
            .config
            .lock()
            .map_err(|_| "Config state lock poisoned".to_string())?;
        let (merged, added_count) =
            config::merge_imported_snippets(&guard.voice_snippets, &incoming);
        guard.voice_snippets = merged;
        (guard.clone(), added_count)
    };
    if let Ok(path) = config::config_path() {
        if let Err(err) = config::rotate_config_backups(&path, 3) {
            log_diagnostic(&format!("config_backup_rotate_failed: {err}"));
        }
    }
    config::save_config(&updated).map_err(|e| e.to_string())?;
    let _ = app.emit("config-updated", &updated);
    Ok(added)
}

fn apply_prose_polish_pipeline(
    text: &str,
    cfg: &AppConfig,
    apply_prose_polish: bool,
) -> String {
    let commanded = app_context::apply_voice_commands(
        text,
        cfg.enable_voice_commands && apply_prose_polish,
    );
    let custom_commanded = app_context::apply_custom_voice_commands(
        &commanded,
        &cfg.custom_voice_commands,
        cfg.enable_voice_commands && apply_prose_polish,
    );
    let capped = app_context::apply_auto_capitalize_first(
        &custom_commanded,
        cfg.auto_capitalize_first && apply_prose_polish,
    );
    app_context::apply_trailing_period(
        &capped,
        cfg.ensure_trailing_period && apply_prose_polish,
    )
}

#[tauri::command]
fn preview_prose_polish(
    state: State<'_, AppState>,
    text: String,
) -> Result<String, String> {
    let cfg = state
        .config
        .lock()
        .map(|g| g.clone())
        .map_err(|_| "Config state lock poisoned".to_string())?;
    Ok(apply_prose_polish_pipeline(&text, &cfg, true))
}

#[tauri::command]
fn export_voice_commands_json(state: State<'_, AppState>) -> Result<String, String> {
    let cfg = state
        .config
        .lock()
        .map_err(|_| "Config state lock poisoned".to_string())?;
    let json = serde_json::to_string_pretty(&cfg.custom_voice_commands)
        .map_err(|e| format!("Failed to serialize voice commands: {e}"))?;
    drop(cfg);
    let _ = clipboard::write_clipboard_text(&json);
    Ok(json)
}

#[tauri::command]
async fn import_voice_commands_json(
    app: AppHandle,
    raw: String,
) -> Result<Vec<config::VoiceCommandRule>, String> {
    let parsed = config::parse_voice_commands_json(&raw)?;
    let next_cfg = {
        let app_state = app.state::<AppState>();
        let mut cfg = app_state
            .config
            .lock()
            .map(|g| g.clone())
            .map_err(|_| "Config state lock poisoned".to_string())?;
        cfg.custom_voice_commands = parsed.clone();
        cfg
    };
    update_config(app, next_cfg).await?;
    Ok(parsed)
}

#[tauri::command]
fn export_safe_settings(state: State<'_, AppState>) -> Result<String, String> {
    let cfg = state
        .config
        .lock()
        .map(|g| g.clone())
        .map_err(|_| "Config state lock poisoned".to_string())?;
    let json = config::export_safe_config_json(&cfg);
    let _ = clipboard::write_clipboard_text(&json);
    Ok(json)
}

#[tauri::command]
async fn import_safe_settings(app: AppHandle, json: String) -> Result<AppConfig, String> {
    let existing = app
        .state::<AppState>()
        .config
        .lock()
        .map(|g| g.clone())
        .map_err(|_| "Config state lock poisoned".to_string())?;
    let parsed = config::import_safe_config_json(&json, &existing)?;
    update_config(app, parsed).await
}

#[tauri::command]
fn copy_history_item(index: usize, state: State<'_, AppState>) -> Result<(), String> {
    let entry = {
        let guard = state
            .history
            .lock()
            .map_err(|_| "History state lock poisoned".to_string())?;
        guard
            .get(index)
            .ok_or_else(|| "History entry no longer exists".to_string())?
    };
    clipboard::write_clipboard_text(&entry).map_err(|e| e.to_string())?;
    log_diagnostic(&format!("Copied history entry (chars={})", entry.chars().count()));
    Ok(())
}

#[tauri::command]
fn get_local_whisper_status(
    state: State<'_, AppState>,
) -> Result<local_whisper::LocalWhisperStatus, String> {
    let (model, port) = state
        .config
        .lock()
        .map(|c| (c.local_whisper_model.clone(), c.local_whisper_port))
        .map_err(|_| "Config state lock poisoned".to_string())?;
    Ok(state.local_whisper.status(&model, port))
}

#[tauri::command]
async fn install_local_whisper_server(
    app: AppHandle,
    force: Option<bool>,
) -> Result<local_whisper::LocalWhisperStatus, String> {
    let app_for_emit = app.clone();
    local_whisper::install_server_binary_with_progress(force.unwrap_or(false), move |progress| {
        let _ = app_for_emit.emit(
            local_whisper::LOCAL_WHISPER_DOWNLOAD_PROGRESS_EVENT,
            progress,
        );
    })
    .await
    .map_err(|e| e.to_string())?;

    log_diagnostic("local_whisper_server_installed");
    let app_state = app.state::<AppState>();
    let (model, port) = app_state
        .config
        .lock()
        .map(|c| (c.local_whisper_model.clone(), c.local_whisper_port))
        .unwrap_or_else(|_| {
            (
                local_whisper::DEFAULT_LOCAL_WHISPER_MODEL.to_string(),
                local_whisper::DEFAULT_LOCAL_WHISPER_PORT,
            )
        });
    Ok(app_state.local_whisper.status(&model, port))
}

#[tauri::command]
async fn download_local_whisper_model(
    app: AppHandle,
    model: String,
) -> Result<local_whisper::LocalWhisperStatus, String> {
    let app_for_emit = app.clone();
    local_whisper::download_model(&model, move |progress| {
        let _ = app_for_emit.emit(local_whisper::LOCAL_WHISPER_PROGRESS_EVENT, &progress);
        let _ = app_for_emit.emit(
            local_whisper::LOCAL_WHISPER_DOWNLOAD_PROGRESS_EVENT,
            local_whisper::DownloadProgress {
                kind: "model".to_string(),
                id: progress.model.clone(),
                downloaded_bytes: progress.downloaded_bytes,
                total_bytes: if progress.total_bytes > 0 {
                    Some(progress.total_bytes)
                } else {
                    None
                },
                percent: if progress.total_bytes > 0 {
                    Some(progress.percent)
                } else {
                    None
                },
            },
        );
    })
    .await
    .map_err(|e| e.to_string())?;

    log_diagnostic("local_whisper_download_done");
    let app_state = app.state::<AppState>();
    let port = app_state
        .config
        .lock()
        .map(|c| c.local_whisper_port)
        .unwrap_or(local_whisper::DEFAULT_LOCAL_WHISPER_PORT);
    Ok(app_state.local_whisper.status(&model, port))
}

#[tauri::command]
fn start_local_whisper(
    state: State<'_, AppState>,
) -> Result<local_whisper::LocalWhisperStatus, String> {
    let (model, port) = state
        .config
        .lock()
        .map(|c| (c.local_whisper_model.clone(), c.local_whisper_port))
        .map_err(|_| "Config state lock poisoned".to_string())?;
    state
        .local_whisper
        .start(&model, port)
        .map_err(|e| e.to_string())?;
    log_diagnostic("local_whisper_started");
    Ok(state.local_whisper.status(&model, port))
}

#[tauri::command]
fn stop_local_whisper(
    state: State<'_, AppState>,
) -> Result<local_whisper::LocalWhisperStatus, String> {
    let (model, port) = state
        .config
        .lock()
        .map(|c| (c.local_whisper_model.clone(), c.local_whisper_port))
        .map_err(|_| "Config state lock poisoned".to_string())?;
    if state.local_whisper.stop() {
        log_diagnostic("local_whisper_stopped");
    }
    Ok(state.local_whisper.status(&model, port))
}

#[tauri::command]
fn get_last_dictation_metrics(state: State<'_, AppState>) -> Option<LastDictationMetrics> {
    state.last_metrics.lock().ok().and_then(|g| g.clone())
}

#[tauri::command]
async fn check_for_updates() -> Result<UpdateCheckResult, String> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(8))
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {e}"))?;

    let resp = client
        .get("https://api.github.com/repos/mahitss/Flowing_Pen/releases/latest")
        .header("User-Agent", "FlowingPen")
        .send()
        .await
        .map_err(|e| format!("Update check failed: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("GitHub API returned HTTP {}", resp.status()));
    }

    let parsed: GitHubReleaseResponse = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse release response: {e}"))?;

    let latest = parsed.tag_name.trim().trim_start_matches(['v', 'V']).to_string();
    let update_available = is_newer_version(&current, &parsed.tag_name);

    Ok(UpdateCheckResult {
        current_version: current,
        latest_version: latest,
        update_available,
        release_url: parsed.html_url,
    })
}

fn record_and_emit_metrics(app: &AppHandle, metrics: LastDictationMetrics) {
    {
        let app_state = app.state::<AppState>();
        if let Ok(mut guard) = app_state.last_metrics.lock() {
            *guard = Some(metrics.clone());
        };
    }
    let _ = app.emit(DICTATION_METRICS_EVENT, metrics);
}

#[tauri::command]
fn copy_text_to_clipboard(text: String) -> Result<(), String> {
    clipboard::write_clipboard_text(&text).map_err(|e| e.to_string())
}

/// Strictly secret-free diagnostics snapshot (no API keys, no transcript text).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiagnosticsSnapshot {
    pub version: String,
    pub os: String,
    pub input_device: String,
    pub hotkey: String,
    pub edit_mode_hotkey: String,
    pub whisper_binary_installed: bool,
    pub whisper_model_installed: bool,
    pub whisper_running: bool,
    pub active_model: String,
    pub smart_modes_enabled: bool,
    pub autostart_enabled: bool,
    pub custom_rule_count: usize,
    pub replacement_rule_count: usize,
    pub total_dictations: u64,
    pub total_words: u64,
    pub last_metrics: Option<LastDictationMetrics>,
}

pub fn format_diagnostics_snapshot(snapshot: &DiagnosticsSnapshot) -> String {
    serde_json::to_string_pretty(snapshot).unwrap_or_else(|_| "{}".to_string())
}

#[tauri::command]
fn get_diagnostics_snapshot(state: State<'_, AppState>) -> Result<DiagnosticsSnapshot, String> {
    let (
        model,
        port,
        smart_modes_enabled,
        input_device,
        hotkey,
        edit_mode_hotkey,
        custom_rule_count,
        replacement_rule_count,
    ) = state
        .config
        .lock()
        .map(|c| {
            (
                c.local_whisper_model.clone(),
                c.local_whisper_port,
                c.smart_modes_enabled,
                c.input_device_name
                    .clone()
                    .unwrap_or_else(|| "System Default".to_string()),
                c.hotkey.clone(),
                c.edit_mode_hotkey.clone(),
                c.custom_app_rules.len() + c.app_rules.len(),
                c.custom_replacements.len(),
            )
        })
        .map_err(|_| "Config state lock poisoned".to_string())?;
    let status = state.local_whisper.status(&model, port);
    let last_metrics = state.last_metrics.lock().ok().and_then(|g| g.clone());
    let (total_dictations, total_words) = state
        .stats
        .lock()
        .map(|s| (s.total_dictations, s.total_words))
        .unwrap_or((0, 0));

    Ok(DiagnosticsSnapshot {
        version: env!("CARGO_PKG_VERSION").to_string(),
        os: std::env::consts::OS.to_string(),
        input_device,
        hotkey,
        edit_mode_hotkey,
        whisper_binary_installed: status.binary_installed,
        whisper_model_installed: status.model_installed,
        whisper_running: status.running,
        active_model: status.model,
        smart_modes_enabled,
        autostart_enabled: is_autostart_enabled(),
        custom_rule_count,
        replacement_rule_count,
        total_dictations,
        total_words,
        last_metrics,
    })
}

/// Builds a concise, secret-free plain-text diagnostics summary.
/// Never includes API keys, tokens, or raw history text.
pub fn format_diagnostics_summary(
    version: &str,
    os: &str,
    mic: &str,
    paused: bool,
    snippet_count: usize,
    ignored_count: usize,
) -> String {
    let mic_label = if mic.trim().is_empty() {
        "System Default"
    } else {
        mic.trim()
    };
    let hotkey_state = if paused { "Paused" } else { "Active" };
    format!(
        "Flowing Pen v{version} ({os})\nMic: {mic_label}\nHotkeys: {hotkey_state}\nSnippets: {snippet_count} | Ignored apps: {ignored_count}"
    )
}

#[tauri::command]
fn get_diagnostics_summary_text(state: State<'_, AppState>) -> Result<String, String> {
    let cfg = state
        .config
        .lock()
        .map(|g| g.clone())
        .map_err(|_| "Config state lock poisoned".to_string())?;
    let mic = cfg
        .input_device_name
        .as_deref()
        .unwrap_or("System Default");
    let paused = state.hotkeys_paused.load(Ordering::SeqCst);
    Ok(format_diagnostics_summary(
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        mic,
        paused,
        cfg.voice_snippets.len(),
        cfg.ignored_apps.len(),
    ))
}

#[tauri::command]
fn get_diagnostics_summary() -> Result<DiagnosticsSummary, String> {
    let cfg_path = config::config_path().map_err(|e| e.to_string())?;
    let log_path = cfg_path
        .parent()
        .map(|p| p.join("diagnostics.log"))
        .ok_or_else(|| "Unable to resolve diagnostics log path".to_string())?;

    let recent_logs = fs::read_to_string(&log_path)
        .map(|contents| {
            let lines: Vec<&str> = contents.lines().collect();
            let start = lines.len().saturating_sub(30);
            lines[start..].join("\n")
        })
        .unwrap_or_default();

    Ok(DiagnosticsSummary {
        version: env!("CARGO_PKG_VERSION").to_string(),
        config_path: cfg_path.display().to_string(),
        log_path: log_path.display().to_string(),
        recent_logs,
    })
}

#[cfg(windows)]
fn startup_shortcut_path() -> Result<std::path::PathBuf, String> {
    let appdata = std::env::var("APPDATA")
        .map_err(|_| "APPDATA environment variable not found".to_string())?;
    Ok(std::path::PathBuf::from(appdata)
        .join("Microsoft")
        .join("Windows")
        .join("Start Menu")
        .join("Programs")
        .join("Startup")
        .join("Flowing Pen.lnk"))
}

/// Safely quotes the executable path for `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`
/// so paths containing spaces launch silently with `--autostart`.
pub fn format_autostart_run_value(exe_path: &str) -> String {
    let trimmed = exe_path.trim().trim_matches('"');
    format!("\"{trimmed}\" --autostart")
}

#[cfg(windows)]
const AUTOSTART_RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
#[cfg(windows)]
const AUTOSTART_VALUE_NAME: &str = "FlowingPen";

#[cfg(windows)]
pub fn is_autostart_enabled() -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    std::process::Command::new("reg")
        .args(["query", AUTOSTART_RUN_KEY, "/v", AUTOSTART_VALUE_NAME])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

#[cfg(not(windows))]
pub fn is_autostart_enabled() -> bool {
    false
}

#[cfg(windows)]
pub fn set_autostart_enabled(enabled: bool) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    if enabled {
        let exe = std::env::current_exe()
            .map_err(|e| format!("Failed to resolve current executable: {e}"))?;
        let run_val = format_autostart_run_value(&exe.to_string_lossy());
        let output = std::process::Command::new("reg")
            .args([
                "add",
                AUTOSTART_RUN_KEY,
                "/v",
                AUTOSTART_VALUE_NAME,
                "/t",
                "REG_SZ",
                "/d",
                &run_val,
                "/f",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("Failed to invoke reg.exe: {e}"))?;
        if !output.status.success() {
            return Err(format!(
                "Failed to enable autostart: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
    } else {
        let output = std::process::Command::new("reg")
            .args(["delete", AUTOSTART_RUN_KEY, "/v", AUTOSTART_VALUE_NAME, "/f"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("Failed to invoke reg.exe: {e}"))?;
        if !output.status.success() && is_autostart_enabled() {
            return Err(format!(
                "Failed to disable autostart: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
    }

    Ok(())
}

#[cfg(not(windows))]
pub fn set_autostart_enabled(_enabled: bool) -> Result<(), String> {
    Err("Windows Run-key autostart is only supported on Windows.".to_string())
}

#[tauri::command]
fn get_autostart_status() -> bool {
    is_autostart_enabled()
}

#[tauri::command]
fn set_autostart_status(enabled: bool) -> Result<bool, String> {
    set_autostart_enabled(enabled)?;
    log_diagnostic(&format!("autostart_run_key_updated: enabled={enabled}"));
    Ok(is_autostart_enabled())
}

#[tauri::command]
fn get_launch_on_startup() -> bool {
    #[cfg(windows)]
    {
        startup_shortcut_path()
            .map(|p| p.exists())
            .unwrap_or(false)
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[tauri::command]
fn set_launch_on_startup(enabled: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        let lnk = startup_shortcut_path()?;
        if !enabled {
            if lnk.exists() {
                fs::remove_file(&lnk)
                    .map_err(|e| format!("Failed to remove startup shortcut: {e}"))?;
            }
            return Ok(());
        }

        let exe = std::env::current_exe()
            .map_err(|e| format!("Failed to resolve current executable path: {e}"))?;
        let exe_dir = exe
            .parent()
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        let lnk_str = lnk.display().to_string().replace('\'', "''");
        let exe_str = exe.display().to_string().replace('\'', "''");
        let dir_str = exe_dir.replace('\'', "''");

        let script = format!(
            "$ws = New-Object -ComObject WScript.Shell; $s = $ws.CreateShortcut('{lnk_str}'); $s.TargetPath = '{exe_str}'; $s.Arguments = '--autostart'; $s.WorkingDirectory = '{dir_str}'; $s.Save()"
        );
        let status = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
            .status()
            .map_err(|e| format!("Failed to run PowerShell to create startup shortcut: {e}"))?;

        if !status.success() {
            return Err("Failed to create Windows startup shortcut".to_string());
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = enabled;
        Err("Launch on startup is only supported on Windows.".to_string())
    }
}

fn set_cancel_hotkey_enabled(app: &AppHandle, enabled: bool) {
    let _ = app.run_on_main_thread(move || {
        if enabled {
            if let Err(err) = hotkey::register_cancel_hotkey() {
                log_diagnostic(&format!("Failed to register Escape cancel hotkey: {err}"));
            }
        } else {
            hotkey::unregister_cancel_hotkey();
        }
    });
}

fn maybe_duck_audio(app: &AppHandle) {
    let app_state = app.state::<AppState>();
    let enabled = app_state
        .config
        .lock()
        .map(|c| c.duck_audio_while_recording)
        .unwrap_or(false);
    if !enabled {
        return;
    }
    if app_state
        .audio_ducked
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_ok()
    {
        audio::toggle_system_mute();
        log_diagnostic("audio_ducked_on");
    }
}

fn maybe_restore_ducked_audio(app: &AppHandle) {
    let app_state = app.state::<AppState>();
    if app_state
        .audio_ducked
        .compare_exchange(true, false, Ordering::SeqCst, Ordering::SeqCst)
        .is_ok()
    {
        audio::toggle_system_mute();
        log_diagnostic("audio_ducked_off");
    }
}

fn maybe_play_cue(app: &AppHandle, cue: audio::AudioCue) {
    let enabled = app
        .state::<AppState>()
        .config
        .lock()
        .map(|c| c.sound_cues_enabled)
        .unwrap_or(false);
    if enabled {
        audio::play_audio_cue(cue);
    }
}

#[tauri::command]
fn export_non_secret_config(state: State<'_, AppState>) -> Result<String, String> {
    let cfg = state
        .config
        .lock()
        .map(|guard| guard.clone())
        .map_err(|_| "Config state lock poisoned".to_string())?;
    config::serialize_non_secret_config(&cfg).map_err(|e| e.to_string())
}

#[tauri::command]
async fn import_non_secret_config(app: AppHandle, json: String) -> Result<AppConfig, String> {
    let parsed = config::parse_and_validate_backup_json(&json).map_err(|e| e.to_string())?;
    update_config(app, parsed).await
}

fn toggle_dock_pill_visibility(app: &AppHandle) {
    let Some(dock) = app.get_webview_window("dock") else {
        return;
    };
    let visible = dock.is_visible().unwrap_or(false);
    let app_state = app.state::<AppState>();
    if visible {
        app_state.dock_manually_hidden.store(true, Ordering::SeqCst);
        let _ = dock.hide();
        log_diagnostic("dock_toggled_via_hotkey: visible=false");
    } else {
        app_state
            .dock_manually_hidden
            .store(false, Ordering::SeqCst);
        sync_dock_visibility(app, true);
        log_diagnostic("dock_toggled_via_hotkey: visible=true");
    }
}

#[tauri::command]
fn set_dock_pill_visible(app: AppHandle, visible: bool) {
    app.state::<AppState>()
        .dock_manually_hidden
        .store(!visible, Ordering::SeqCst);
    sync_dock_visibility(&app, visible);
}

#[tauri::command]
fn get_dock_position(app: AppHandle) -> Option<(i32, i32)> {
    let dock = app.get_webview_window("dock")?;
    let pos = dock.outer_position().ok()?;
    Some((pos.x, pos.y))
}

#[tauri::command]
fn move_dock_window(app: AppHandle, x: i32, y: i32) {
    if let Some(dock) = app.get_webview_window("dock") {
        let _ = dock.set_position(PhysicalPosition::new(x, y));
    }
}

#[tauri::command]
fn set_dock_position(app: AppHandle, x: i32, y: i32) -> Result<(i32, i32), String> {
    let (snapped_x, snapped_y) = if let Some(dock) = app.get_webview_window("dock") {
        let dock_size = dock.outer_size().unwrap_or(tauri::PhysicalSize {
            width: 76,
            height: 32,
        });
        let cx = x.saturating_add(dock_size.width as i32 / 2);
        let cy = y.saturating_add(dock_size.height as i32 / 2);
        let active_bounds = dock
            .available_monitors()
            .unwrap_or_default()
            .into_iter()
            .map(|m| {
                let bx = m.position().x;
                let by = m.position().y;
                (bx, by, bx + m.size().width as i32, by + m.size().height as i32)
            })
            .find(|&(l, t, r, b)| cx >= l && cx < r && cy >= t && cy < b)
            .or_else(|| {
                dock.primary_monitor().ok().flatten().map(|m| {
                    let bx = m.position().x;
                    let by = m.position().y;
                    (bx, by, bx + m.size().width as i32, by + m.size().height as i32)
                })
            });

        let (sx, sy) = match active_bounds {
            Some(bounds) => snap_dock_position(
                x,
                y,
                dock_size.width as i32,
                dock_size.height as i32,
                bounds,
                DOCK_SNAP_THRESHOLD_PX,
            ),
            None => (x, y),
        };
        let _ = dock.set_position(PhysicalPosition::new(sx, sy));
        (sx, sy)
    } else {
        (x, y)
    };

    let updated = {
        let app_state = app.state::<AppState>();
        let mut guard = app_state
            .config
            .lock()
            .map_err(|_| "Config state lock poisoned".to_string())?;
        guard.dock_pill_x = Some(snapped_x);
        guard.dock_pill_y = Some(snapped_y);
        guard.clone()
    };
    config::save_config(&updated).map_err(|e| e.to_string())?;
    let _ = app.emit("config-updated", &updated);
    Ok((snapped_x, snapped_y))
}

pub fn build_safe_diagnostics_markdown(cfg: &AppConfig, version: &str) -> String {
    let pos_label = match (cfg.dock_pill_x, cfg.dock_pill_y) {
        (Some(_), Some(_)) => "custom",
        _ => "default (bottom-center)",
    };
    format!(
        "### Flowing Pen Diagnostics\n\
         - **Version:** v{version}\n\
         - **Hotkey Mode:** `{}`\n\
         - **Smart App Formatting:** `{}`\n\
         - **Dock Pill:** always_show=`{}`, auto_hide_fullscreen=`{}`, idle_opacity=`{}%`, position=`{pos_label}`\n\
         - **Smart App Count:** {}\n\
         - **Snippets / Dictionary:** {} snippets, {} vocabulary terms, {} replacements",
        cfg.hotkey_mode,
        cfg.smart_app_formatting,
        cfg.always_show_dock_pill,
        cfg.auto_hide_fullscreen,
        config::clamp_dock_idle_opacity(cfg.dock_idle_opacity),
        cfg.smart_app_list.len(),
        cfg.voice_snippets.len(),
        cfg.custom_vocabulary.len(),
        cfg.custom_replacements.len(),
    )
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LastAppContext {
    pub app_name: String,
    pub window_title: String,
    pub filter_hint: String,
}

fn record_last_app_context(app: &AppHandle, app_name: Option<&str>, window_title: Option<&str>) {
    let raw_app = app_name.unwrap_or("").trim();
    if raw_app.eq_ignore_ascii_case("flowing-pen.exe") {
        return;
    }
    let raw_title = window_title.unwrap_or("").trim();
    if raw_app.is_empty() && raw_title.is_empty() {
        return;
    }
    if let Ok(mut guard) = app.state::<AppState>().last_app_context.lock() {
        *guard = (raw_app.to_string(), raw_title.to_string());
    }
}

#[tauri::command]
fn get_last_app_context(state: State<'_, AppState>) -> Result<LastAppContext, String> {
    let (app_name, window_title) = state
        .last_app_context
        .lock()
        .map(|g| g.clone())
        .map_err(|_| "Last app context lock poisoned".to_string())?;
    let filter_hint = app_context::format_app_filter_hint(&app_name, &window_title);
    Ok(LastAppContext {
        app_name,
        window_title,
        filter_hint,
    })
}

#[tauri::command]
fn copy_diagnostics_summary(state: State<'_, AppState>) -> Result<String, String> {
    let cfg = state
        .config
        .lock()
        .map(|g| g.clone())
        .map_err(|_| "Config state lock poisoned".to_string())?;
    let markdown = build_safe_diagnostics_markdown(&cfg, env!("CARGO_PKG_VERSION"));
    clipboard::write_clipboard_text(&markdown).map_err(|e| e.to_string())?;
    Ok(markdown)
}

pub fn build_diagnostics_bundle_json(
    cfg: &AppConfig,
    version: &str,
    os: &str,
    history_count: usize,
    undo_available: bool,
) -> String {
    serde_json::to_string_pretty(&serde_json::json!({
        "version": version,
        "os": os,
        "hotkey_mode": cfg.hotkey_mode,
        "local_whisper_enabled": cfg.local_whisper_enabled,
        "local_whisper_port": crate::local_whisper::clamp_local_whisper_port(cfg.local_whisper_port),
        "dock_idle_opacity": config::clamp_dock_idle_opacity(cfg.dock_idle_opacity),
        "history_count": history_count,
        "undo_available": undo_available,
    }))
    .unwrap_or_else(|_| "{}".to_string())
}

pub fn apply_dictate_to_scratchpad(flag: &AtomicBool, enabled: bool) -> bool {
    flag.store(enabled, Ordering::SeqCst);
    flag.load(Ordering::SeqCst)
}

pub fn should_route_to_scratchpad(dictate_to_scratchpad: bool, is_edit_mode: bool) -> bool {
    dictate_to_scratchpad && !is_edit_mode
}

#[tauri::command]
fn get_dictate_to_scratchpad(state: State<'_, AppState>) -> bool {
    state.dictate_to_scratchpad.load(Ordering::SeqCst)
}

#[tauri::command]
fn set_dictate_to_scratchpad(app: AppHandle, enabled: bool) -> bool {
    let next = {
        let app_state = app.state::<AppState>();
        apply_dictate_to_scratchpad(&app_state.dictate_to_scratchpad, enabled)
    };
    let _ = app.emit(SCRATCHPAD_MODE_EVENT, next);
    log_diagnostic(&format!("scratchpad_mode_changed: enabled={next}"));
    next
}

pub fn append_scratchpad_text(existing: &str, addition: &str) -> String {
    let trimmed = addition.trim();
    if trimmed.is_empty() {
        return existing.to_string();
    }
    if existing.trim().is_empty() {
        return trimmed.to_string();
    }
    if existing.ends_with('\n') {
        format!("{existing}{trimmed}")
    } else {
        format!("{existing}\n{trimmed}")
    }
}

#[tauri::command]
fn get_scratchpad(state: State<'_, AppState>) -> Result<String, String> {
    state
        .scratchpad
        .lock()
        .map(|g| g.clone())
        .map_err(|_| "Scratchpad state lock poisoned".to_string())
}

#[tauri::command]
fn set_scratchpad(state: State<'_, AppState>, text: String) -> Result<String, String> {
    let mut guard = state
        .scratchpad
        .lock()
        .map_err(|_| "Scratchpad state lock poisoned".to_string())?;
    *guard = text;
    Ok(guard.clone())
}

#[tauri::command]
fn append_to_scratchpad(app: AppHandle, text: String) -> Result<String, String> {
    let next = {
        let app_state = app.state::<AppState>();
        let mut guard = app_state
            .scratchpad
            .lock()
            .map_err(|_| "Scratchpad state lock poisoned".to_string())?;
        *guard = append_scratchpad_text(&guard, &text);
        guard.clone()
    };
    let _ = app.emit(SCRATCHPAD_UPDATED_EVENT, &next);
    Ok(next)
}

#[tauri::command]
fn copy_scratchpad(state: State<'_, AppState>) -> Result<usize, String> {
    let text = state
        .scratchpad
        .lock()
        .map(|g| g.clone())
        .map_err(|_| "Scratchpad state lock poisoned".to_string())?;
    if text.is_empty() {
        return Ok(0);
    }
    clipboard::write_clipboard_text(&text).map_err(|e| e.to_string())?;
    Ok(text.chars().count())
}

#[tauri::command]
fn get_config_backup_status() -> Result<config::ConfigBackupStatus, String> {
    let path = config::config_path().map_err(|e| e.to_string())?;
    Ok(config::inspect_config_backups(&path))
}

#[tauri::command]
fn get_config_backups_info() -> Vec<config::BackupFileInfo> {
    config::config_path()
        .map(|p| config::list_config_backups_meta(&p))
        .unwrap_or_default()
}

pub fn restore_scratchpad_snapshot(
    current: &mut String,
    snapshot: &mut Option<String>,
) -> Option<String> {
    let restored = snapshot.take()?;
    *current = restored.clone();
    Some(restored)
}

#[tauri::command]
fn clear_scratchpad(app: AppHandle) -> Result<(), String> {
    let app_state = app.state::<AppState>();
    let previous = {
        let mut guard = app_state
            .scratchpad
            .lock()
            .map_err(|_| "Scratchpad state lock poisoned".to_string())?;
        std::mem::take(&mut *guard)
    };
    if !previous.is_empty() {
        if let Ok(mut snap) = app_state.last_cleared_scratchpad.lock() {
            *snap = Some(previous);
        }
    }
    let _ = app.emit(SCRATCHPAD_UPDATED_EVENT, "");
    Ok(())
}

#[tauri::command]
fn copy_and_clear_scratchpad(app: AppHandle) -> Result<usize, String> {
    let app_state = app.state::<AppState>();
    let text = app_state
        .scratchpad
        .lock()
        .map(|g| g.clone())
        .map_err(|_| "Scratchpad state lock poisoned".to_string())?;
    if text.is_empty() {
        return Ok(0);
    }
    let char_count = text.chars().count();
    clipboard::write_clipboard_text(&text).map_err(|e| e.to_string())?;
    {
        let mut guard = app_state
            .scratchpad
            .lock()
            .map_err(|_| "Scratchpad state lock poisoned".to_string())?;
        guard.clear();
    }
    if let Ok(mut snap) = app_state.last_cleared_scratchpad.lock() {
        *snap = Some(text);
    }
    let _ = app.emit(SCRATCHPAD_UPDATED_EVENT, "");
    Ok(char_count)
}

#[tauri::command]
fn restore_cleared_scratchpad(app: AppHandle) -> Result<String, String> {
    let app_state = app.state::<AppState>();
    let restored = {
        let mut current = app_state
            .scratchpad
            .lock()
            .map_err(|_| "Scratchpad state lock poisoned".to_string())?;
        let mut snap = app_state
            .last_cleared_scratchpad
            .lock()
            .map_err(|_| "Scratchpad snapshot lock poisoned".to_string())?;
        restore_scratchpad_snapshot(&mut current, &mut snap)
            .ok_or_else(|| "No cleared scratchpad content to restore.".to_string())?
    };
    let _ = app.emit(SCRATCHPAD_UPDATED_EVENT, &restored);
    Ok(restored)
}

pub fn format_diagnostics_filename(unix_secs: u64) -> String {
    format!("diagnostics-{unix_secs}.json")
}

fn create_diagnostics_bundle(state: &AppState) -> Result<String, String> {
    let cfg = state
        .config
        .lock()
        .map(|g| g.clone())
        .map_err(|_| "Config state lock poisoned".to_string())?;
    let history_count = state
        .recent_dictations
        .lock()
        .map(|r| r.len())
        .unwrap_or(0);
    let undo_available = state
        .last_clipboard_before_paste
        .lock()
        .ok()
        .and_then(|c| c.as_ref().map(|_| true))
        .unwrap_or(false)
        || history_count > 0;
    Ok(build_diagnostics_bundle_json(
        &cfg,
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        history_count,
        undo_available,
    ))
}

#[tauri::command]
fn export_diagnostics_summary(state: State<'_, AppState>) -> Result<String, String> {
    let bundle = create_diagnostics_bundle(&state)?;
    clipboard::write_clipboard_text(&bundle).map_err(|e| e.to_string())?;
    Ok(bundle)
}

#[tauri::command]
fn save_diagnostics_bundle_to_file(state: State<'_, AppState>) -> Result<String, String> {
    let bundle = create_diagnostics_bundle(&state)?;
    let cfg_path = config::config_path().map_err(|e| e.to_string())?;
    let dir = cfg_path
        .parent()
        .ok_or_else(|| "Unable to resolve parent config directory.".to_string())?;
    fs::create_dir_all(dir)
        .map_err(|e| format!("Failed to create config directory {}: {e}", dir.display()))?;
    let unix_secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let filename = format_diagnostics_filename(unix_secs);
    let out_path = dir.join(&filename);
    fs::write(&out_path, bundle.as_bytes())
        .map_err(|e| format!("Failed to write diagnostics report {}: {e}", out_path.display()))?;
    Ok(filename)
}

#[tauri::command]
fn reset_dock_position(app: AppHandle) -> Result<(), String> {
    let updated = {
        let app_state = app.state::<AppState>();
        let mut guard = app_state
            .config
            .lock()
            .map_err(|_| "Config state lock poisoned".to_string())?;
        guard.dock_pill_x = None;
        guard.dock_pill_y = None;
        guard.clone()
    };
    config::save_config(&updated).map_err(|e| e.to_string())?;
    position_dock_bottom_center(&app);
    let _ = app.emit("config-updated", &updated);
    Ok(())
}

#[tauri::command]
fn reset_dock_visuals(app: AppHandle) -> Result<AppConfig, String> {
    let updated = {
        let app_state = app.state::<AppState>();
        let mut guard = app_state
            .config
            .lock()
            .map_err(|_| "Config state lock poisoned".to_string())?;
        guard.dock_pill_x = None;
        guard.dock_pill_y = None;
        guard.dock_idle_opacity = config::DEFAULT_DOCK_IDLE_OPACITY;
        guard.auto_hide_fullscreen = true;
        guard.always_show_dock_pill = true;
        guard.clone()
    };
    app.state::<AppState>()
        .dock_manually_hidden
        .store(false, Ordering::SeqCst);
    config::save_config(&updated).map_err(|e| e.to_string())?;
    sync_dock_visibility(&app, true);
    let _ = app.emit("config-updated", &updated);
    Ok(updated)
}

fn copy_last_dictation_to_clipboard(app: &AppHandle) {
    let latest = {
        let app_state = app.state::<AppState>();
        app_state
            .recent_dictations
            .lock()
            .ok()
            .and_then(|r| r.front().map(|e| e.text.clone()))
            .or_else(|| app_state.history.lock().ok().and_then(|h| h.latest()))
    };
    match latest {
        Some(text) => match clipboard::write_clipboard_text(&text) {
            Ok(()) => {
                log_diagnostic(&format!(
                    "Copied last dictation to clipboard (chars={})",
                    text.chars().count()
                ));
            }
            Err(err) => {
                emit_pipeline_error(app, err.to_string());
            }
        },
        None => {
            emit_pipeline_error(app, "No dictation history available yet.".to_string());
        }
    }
}

#[tauri::command]
fn show_dock_context_menu(app: AppHandle) -> Result<(), String> {
    let Some(dock) = app.get_webview_window("dock") else {
        return Err("Dock window not found".to_string());
    };
    let app_state = app.state::<AppState>();
    let is_recording = matches!(
        app_state.pipeline_state.lock().map(|g| *g).ok(),
        Some(PipelineState::Recording)
    );
    let hotkeys_paused = app_state.hotkeys_paused.load(Ordering::SeqCst);
    let scratchpad_mode = app_state.dictate_to_scratchpad.load(Ordering::SeqCst);
    let has_scratchpad = app_state
        .scratchpad
        .lock()
        .ok()
        .map(|s| !s.is_empty())
        .unwrap_or(false);
    let has_last_audio = app_state
        .last_audio_wav
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|b| !b.is_empty()))
        .unwrap_or(false);
    let has_last_text = app_state
        .recent_dictations
        .lock()
        .ok()
        .map(|r| !r.is_empty())
        .unwrap_or(false)
        || app_state
            .history
            .lock()
            .ok()
            .and_then(|h| h.latest())
            .is_some();

    let toggle_label = if is_recording {
        "Stop Recording"
    } else {
        "Dictate"
    };
    let pause_label = if hotkeys_paused {
        "Resume Hotkeys"
    } else {
        "Pause Hotkeys"
    };

    let toggle_item =
        MenuItem::with_id(&app, DOCK_MENU_TOGGLE_ID, toggle_label, true, None::<&str>)
            .map_err(|e| e.to_string())?;
    let pause_item = MenuItem::with_id(
        &app,
        DOCK_MENU_PAUSE_HOTKEYS_ID,
        pause_label,
        true,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    let scratchpad_mode_item = CheckMenuItem::with_id(
        &app,
        DOCK_MENU_SCRATCHPAD_MODE_ID,
        "Dictate to Scratchpad",
        true,
        scratchpad_mode,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    let copy_scratchpad_item = MenuItem::with_id(
        &app,
        DOCK_MENU_COPY_SCRATCHPAD_ID,
        "Copy Scratchpad",
        has_scratchpad,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    let sep1 = PredefinedMenuItem::separator(&app).map_err(|e| e.to_string())?;
    let copy_item = MenuItem::with_id(
        &app,
        DOCK_MENU_COPY_LAST_ID,
        "Copy Last Dictation",
        has_last_text,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    let repaste_item = MenuItem::with_id(
        &app,
        DOCK_MENU_REPASTE_LAST_ID,
        "Re-Paste Last Dictation",
        has_last_text,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    let retranscribe_item = MenuItem::with_id(
        &app,
        DOCK_MENU_RETRANSCRIBE_ID,
        "Re-Transcribe Last",
        has_last_audio,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    let undo_item = MenuItem::with_id(
        &app,
        DOCK_MENU_UNDO_LAST_ID,
        "Undo Last Dictation",
        has_last_text || has_last_audio,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    let current_mic = app_state
        .config
        .lock()
        .ok()
        .and_then(|c| c.input_device_name.clone())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let devices = audio::list_input_devices();
    let mut mic_items = Vec::with_capacity(devices.len() + 1);
    mic_items.push(
        CheckMenuItem::with_id(
            &app,
            DOCK_MENU_MIC_DEFAULT_ID,
            "System Default",
            true,
            current_mic.is_none(),
            None::<&str>,
        )
        .map_err(|e| e.to_string())?,
    );
    for dev in &devices {
        mic_items.push(
            CheckMenuItem::with_id(
                &app,
                format!("{DOCK_MENU_MIC_PREFIX}{dev}"),
                dev,
                true,
                current_mic.as_deref() == Some(dev.as_str()),
                None::<&str>,
            )
            .map_err(|e| e.to_string())?,
        );
    }
    let mic_refs: Vec<&dyn tauri::menu::IsMenuItem<_>> = mic_items
        .iter()
        .map(|item| item as &dyn tauri::menu::IsMenuItem<_>)
        .collect();
    let mic_submenu =
        Submenu::with_items(&app, "Microphone", true, &mic_refs).map_err(|e| e.to_string())?;
    let sep2 = PredefinedMenuItem::separator(&app).map_err(|e| e.to_string())?;
    let open_item = MenuItem::with_id(
        &app,
        DOCK_MENU_OPEN_SETTINGS_ID,
        "Open Settings",
        true,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;

    let menu = Menu::with_items(
        &app,
        &[
            &toggle_item,
            &pause_item,
            &scratchpad_mode_item,
            &copy_scratchpad_item,
            &sep1,
            &copy_item,
            &repaste_item,
            &retranscribe_item,
            &undo_item,
            &mic_submenu,
            &sep2,
            &open_item,
        ],
    )
    .map_err(|e| e.to_string())?;

    dock.popup_menu(&menu).map_err(|e| e.to_string())
}

#[tauri::command]
fn toggle_recording(app: AppHandle) {
    handle_hotkey_toggle(app);
}

#[tauri::command]
fn toggle_dictation_from_ui(app: AppHandle) {
    handle_hotkey_toggle(app);
}

#[tauri::command]
fn get_config_dir_path() -> Result<String, String> {
    let cfg_path = config::config_path().map_err(|e| e.to_string())?;
    let dir = cfg_path
        .parent()
        .ok_or_else(|| "Unable to resolve parent config directory.".to_string())?;
    Ok(dir.to_string_lossy().to_string())
}

#[tauri::command]
fn open_config_folder() -> Result<(), String> {
    let cfg_path = config::config_path().map_err(|e| e.to_string())?;
    let dir = cfg_path
        .parent()
        .ok_or_else(|| "Unable to resolve parent config directory.".to_string())?;
    fs::create_dir_all(dir)
        .map_err(|e| format!("Failed to create config directory {}: {e}", dir.display()))?;
    #[cfg(windows)]
    {
        std::process::Command::new("explorer")
            .arg(dir)
            .spawn()
            .map_err(|e| format!("Failed to open config folder: {e}"))?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(dir)
            .spawn()
            .map_err(|e| format!("Failed to open config folder: {e}"))?;
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(dir)
            .spawn()
            .map_err(|e| format!("Failed to open config folder: {e}"))?;
    }
    Ok(())
}

#[tauri::command]
fn open_settings(app: AppHandle) {
    show_main_window(&app);
}

#[tauri::command]
fn list_input_devices() -> Vec<String> {
    audio::list_input_devices()
}

#[tauri::command]
async fn test_microphone_level(
    app: AppHandle,
    duration_ms: Option<u64>,
) -> Result<MicLevelTestResult, String> {
    let clamped_ms = duration_ms.unwrap_or(1400).clamp(300, 5000);
    let preferred_device = {
        let app_state = app.state::<AppState>();
        let current = app_state
            .pipeline_state
            .lock()
            .map(|g| *g)
            .map_err(|_| "Pipeline state lock poisoned".to_string())?;
        if current != PipelineState::Idle {
            return Err("Stop active recording before testing the microphone.".to_string());
        }
        app_state
            .config
            .lock()
            .ok()
            .and_then(|c| c.input_device_name.clone())
    };

    tauri::async_runtime::spawn_blocking(move || {
        let recorder = audio::AudioRecorder::start_with_device_and_level_callback(
            6,
            preferred_device,
            |_| {},
        )
        .map_err(|e| e.to_string())?;
        std::thread::sleep(std::time::Duration::from_millis(clamped_ms));
        let capture = recorder.stop().map_err(|e| e.to_string())?;
        Ok(MicLevelTestResult {
            peak: capture.peak,
            rms: capture.rms,
            samples: capture.captured_samples,
        })
    })
    .await
    .map_err(|e| format!("Mic test task failed: {e}"))?
}

#[tauri::command]
fn start_recording(app: AppHandle) -> Result<(), String> {
    start_recording_internal(&app, None)
}

fn start_recording_internal(app: &AppHandle, selected_text: Option<String>) -> Result<(), String> {
    let app_state = app.state::<AppState>();

    let (max_record_seconds, preferred_device, vad_silence_ms) = {
        let current = *app_state
            .pipeline_state
            .lock()
            .map_err(|_| "Pipeline state lock poisoned".to_string())?;
        if current != PipelineState::Idle {
            return Err(format!("Cannot start recording while state is {current:?}"));
        }
        let cfg = app_state
            .config
            .lock()
            .map_err(|_| "Config state lock poisoned".to_string())?;
        let is_hold = cfg.hotkey_mode.trim().eq_ignore_ascii_case("push_to_talk")
            || cfg.recording_mode.trim().eq_ignore_ascii_case("hold");
        let vad_ms = if cfg.auto_stop_silence_enabled && !is_hold {
            Some(config::clamp_auto_stop_silence_ms(cfg.auto_stop_silence_ms))
        } else {
            None
        };
        (cfg.max_record_seconds, cfg.input_device_name.clone(), vad_ms)
    };

    let app_name = detect_foreground_process().filter(|n| !n.eq_ignore_ascii_case("flowing-pen.exe"));
    let window_title = if app_name.is_some() {
        detect_foreground_window_title()
    } else {
        None
    };
    record_last_app_context(app, app_name.as_deref(), window_title.as_deref());
    let (smart_modes_enabled, custom_app_rules) = app
        .state::<AppState>()
        .config
        .lock()
        .map(|c| (c.smart_modes_enabled, c.custom_app_rules.clone()))
        .unwrap_or((true, Vec::new()));
    let start_category = if smart_modes_enabled {
        app_name
            .as_deref()
            .map(|proc| {
                app_context::classify_window_context_with_rules(
                    proc,
                    window_title.as_deref(),
                    &custom_app_rules,
                )
            })
            .unwrap_or(app_context::AppCategory::General)
    } else {
        app_context::AppCategory::General
    };
    let _ = app.emit(PIPELINE_CONTEXT_EVENT, format!("{start_category:?}"));
    let app_for_levels = app.clone();
    let app_for_vad = app.clone();
    let last_level_emit = std::sync::Mutex::new(None::<Instant>);
    let level_throttle = std::time::Duration::from_millis(65);
    let recorder = AudioRecorder::start_with_options(
        max_record_seconds,
        preferred_device,
        vad_silence_ms,
        move |raw_level| {
            let level = if raw_level.is_finite() {
                raw_level.clamp(0.0, 1.0)
            } else {
                0.0
            };
            let should_emit = if level == 0.0 {
                true
            } else if let Ok(mut guard) = last_level_emit.lock() {
                let now = Instant::now();
                let due = match *guard {
                    None => true,
                    Some(prev) => now.duration_since(prev) >= level_throttle,
                };
                if due {
                    *guard = Some(now);
                }
                due
            } else {
                false
            };
            if should_emit {
                let _ = app_for_levels.emit(AUDIO_LEVEL_EVENT, AudioLevelPayload { level });
            }
        },
        move || {
            let app_clone = app_for_vad.clone();
            tauri::async_runtime::spawn(async move {
                if current_pipeline_state(&app_clone) != Some(PipelineState::Recording) {
                    return;
                }
                log_diagnostic("vad_auto_stop_triggered");
                if let Err(err) = stop_and_process_internal(app_clone.clone(), None).await {
                    emit_pipeline_error(&app_clone, err);
                }
            });
        },
    )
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
    {
        let mut title_guard = app_state
            .pending_window_title
            .lock()
            .map_err(|_| "Window title lock poisoned".to_string())?;
        *title_guard = window_title;
    }

    log_diagnostic("Recording started");
    maybe_play_cue(app, audio::AudioCue::Start);
    maybe_duck_audio(app);
    set_cancel_hotkey_enabled(app, true);
    set_pipeline_state(app, PipelineState::Recording);
    Ok(())
}

#[tauri::command]
fn cancel_recording(app: AppHandle) {
    cancel_recording_via_esc(&app);
}

fn cancel_recording_via_esc(app: &AppHandle) {
    set_cancel_hotkey_enabled(app, false);

    let recorder = {
        let app_state = app.state::<AppState>();
        let Ok(mut state_guard) = app_state.pipeline_state.lock() else {
            return;
        };
        if *state_guard != PipelineState::Recording {
            return;
        }
        *state_guard = PipelineState::Idle;

        if let Ok(mut sel_guard) = app_state.pending_selected_text.lock() {
            *sel_guard = None;
        }
        if let Ok(mut app_guard) = app_state.pending_app_name.lock() {
            *app_guard = None;
        }
        if let Ok(mut title_guard) = app_state.pending_window_title.lock() {
            *title_guard = None;
        }

        app_state
            .recorder
            .lock()
            .ok()
            .and_then(|mut guard| guard.take())
    };

    let _ = app.emit(AUDIO_LEVEL_EVENT, AudioLevelPayload { level: 0.0 });
    sync_pill_visibility(app, PipelineState::Idle);
    let _ = app.emit(PIPELINE_STATE_EVENT, PipelineState::Idle);
    maybe_restore_ducked_audio(app);
    maybe_play_cue(app, audio::AudioCue::Cancel);
    log_diagnostic("recording_cancelled_via_esc");

    if let Some(rec) = recorder {
        let _ = std::thread::Builder::new()
            .name("flowing-pen-cancel".to_string())
            .spawn(move || rec.cancel());
    }
}

#[tauri::command]
async fn stop_and_process(app: AppHandle, selected_text: Option<String>) -> Result<String, String> {
    stop_and_process_internal(app, selected_text).await
}

async fn stop_and_process_internal(
    app: AppHandle,
    explicit_selected_text: Option<String>,
) -> Result<String, String> {
    let (recorder, cfg, pending_selected, pending_app, pending_title) = {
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

        let pending_title = app_state
            .pending_window_title
            .lock()
            .map_err(|_| "Window title lock poisoned".to_string())?
            .take();

        (rec, cfg, pending, pending_app, pending_title)
    };

    set_cancel_hotkey_enabled(&app, false);

    let selected_text = explicit_selected_text.or(pending_selected);
    let current_app_raw = detect_foreground_process();
    let current_is_self = current_app_raw
        .as_deref()
        .is_some_and(|n| n.eq_ignore_ascii_case("flowing-pen.exe"));
    let current_app = current_app_raw
        .filter(|n| !n.eq_ignore_ascii_case("flowing-pen.exe"))
        .or(pending_app);
    let current_window_title = if !current_is_self {
        detect_foreground_window_title().or(pending_title)
    } else {
        pending_title
    };
    let effective_vocab =
        providers::resolve_effective_vocabulary(&cfg, current_window_title.as_deref());
    let mut effective_cfg = cfg.clone();
    effective_cfg.custom_vocabulary = effective_vocab;
    let app_category = if cfg.smart_modes_enabled {
        current_app.as_deref().map(|proc| {
            app_context::classify_window_context_with_rules(
                proc,
                current_window_title.as_deref(),
                &cfg.custom_app_rules,
            )
        })
    } else {
        None
    };
    maybe_restore_ducked_audio(&app);
    maybe_play_cue(&app, audio::AudioCue::Stop);
    set_pipeline_state(&app, PipelineState::Processing);

    let result = async {
        let capture = tauri::async_runtime::spawn_blocking(move || recorder.stop())
            .await
            .map_err(|e| format!("Audio stop task failed: {e}"))?
            .map_err(|e| e.to_string())?;

        log_diagnostic(&format!(
            "Audio captured: device='{}' rate={}Hz ch={} fmt={} samples={} peak={:.4} rms={:.4} peak_rms={:.4} wav_bytes={}",
            capture.device_name,
            capture.input_sample_rate,
            capture.input_channels,
            capture.sample_format,
            capture.captured_samples,
            capture.peak,
            capture.rms,
            capture.peak_rms,
            capture.wav_bytes.len()
        ));

        if audio::is_silent_recording(capture.peak_rms) {
            log_diagnostic("recording_skipped_silence");
            emit_pipeline_warning(&app, "No mic input detected".to_string());
            return Ok::<Option<String>, String>(None);
        }

        let frame_rate = (capture.input_sample_rate as u64)
            .saturating_mul(capture.input_channels.max(1) as u64);
        let audio_ms = if frame_rate > 0 {
            (capture.captured_samples as u64).saturating_mul(1000) / frame_rate
        } else {
            0
        };
        let engine = if cfg.local_whisper_enabled {
            "Local Whisper".to_string()
        } else if providers::is_local_endpoint(&cfg.stt_base_url) {
            "Local STT".to_string()
        } else {
            "Cloud STT".to_string()
        };
        let smart_mode = app_category
            .map(|c| c.as_str().to_string())
            .unwrap_or_else(|| "general".to_string());

        let stt_key = if cfg.local_whisper_enabled {
            let status = app
                .state::<AppState>()
                .local_whisper
                .status(&cfg.local_whisper_model, cfg.local_whisper_port);
            if !status.binary_installed {
                emit_pipeline_warning(
                    &app,
                    "Local Whisper binary missing — check Settings".to_string(),
                );
                return Ok::<Option<String>, String>(None);
            }
            if !status.model_installed {
                emit_pipeline_warning(
                    &app,
                    "Local Whisper model not downloaded — check Settings".to_string(),
                );
                return Ok::<Option<String>, String>(None);
            }
            if !status.running
                || !local_whisper::is_server_reachable(
                    cfg.local_whisper_port,
                    std::time::Duration::from_millis(250),
                )
            {
                let app_recover = app.clone();
                let model_recover = cfg.local_whisper_model.clone();
                let port_recover = cfg.local_whisper_port;
                let recover = tokio::task::spawn_blocking(move || {
                    app_recover.state::<AppState>().local_whisper.ensure_running(
                        &model_recover,
                        port_recover,
                        std::time::Duration::from_secs(6),
                    )
                })
                .await
                .map_err(|e| format!("Local Whisper recovery task failed: {e}"))?;
                match recover {
                    Ok(true) => {
                        log_diagnostic("local_whisper_recovered_restart");
                    }
                    Ok(false) => {}
                    Err(err) => {
                        log_diagnostic(&format!("local_whisper_recovery_failed: {err}"));
                        emit_pipeline_warning(
                            &app,
                            format!("Local Whisper unreachable — {err}"),
                        );
                        return Ok::<Option<String>, String>(None);
                    }
                }
            }
            effective_cfg.stt_base_url = status.endpoint_url;
            None
        } else if providers::is_local_endpoint(&cfg.stt_base_url) {
            secrets::get_api_key(ApiKeySlot::Stt).ok().flatten()
        } else {
            secrets::get_api_key(ApiKeySlot::Stt).map_err(|e| e.to_string())?
        };
        let pipeline_start = Instant::now();
        if let Ok(mut audio_guard) = app.state::<AppState>().last_audio_wav.lock() {
            *audio_guard = Some(capture.wav_bytes.clone());
        }
        let stt_start = Instant::now();
        let raw_transcript =
            providers::transcribe_audio(capture.wav_bytes, &effective_cfg, stt_key.as_deref())
                .await
                .map_err(|e| e.to_string())?;
        let stt_ms = stt_start.elapsed().as_millis() as u64;

        log_diagnostic(&format!(
            "STT succeeded: model='{}' chars={}",
            cfg.stt_model,
            raw_transcript.chars().count()
        ));

        if raw_transcript.trim().is_empty() {
            return Err("No speech detected in recording.".to_string());
        }

        {
            let app_state = app.state::<AppState>();
            if let Ok(mut guard) = app_state.last_raw_transcript.lock() {
                *guard = Some(raw_transcript.clone());
            };
        }

        let is_edit_mode = selected_text
            .as_deref()
            .map(str::trim)
            .is_some_and(|s| !s.is_empty());

        let matched_rule = if is_edit_mode {
            None
        } else {
            providers::find_matching_app_rule(current_app.as_deref(), &cfg.app_rules)
        };
        let paste_mode = matched_rule
            .map(|r| r.paste_mode.trim().to_ascii_lowercase())
            .filter(|m| matches!(m.as_str(), "ctrl_v" | "shift_insert" | "copy_only"))
            .unwrap_or_else(|| config::DEFAULT_PASTE_MODE.to_string());

        if !is_edit_mode {
            if let Some(expansion) =
                providers::match_voice_macro(&raw_transcript, &cfg.voice_macros)
            {
                let expanded = expansion.to_string();
                log_diagnostic("voice_macro_triggered");
                if !expanded.trim().is_empty() {
                    let app_state = app.state::<AppState>();
                    if let Ok(mut guard) = app_state.history.lock() {
                        guard.push(expanded.clone());
                    };
                    if let Ok(mut rguard) = app_state.recent_dictations.lock() {
                        let id = app_state
                            .next_recent_id
                            .fetch_add(1, Ordering::SeqCst);
                        let ts = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .map(|d| d.as_millis() as u64)
                            .unwrap_or(0);
                        push_recent_dictation_entry(
                            &mut rguard,
                            id,
                            expanded.clone(),
                            engine.clone(),
                            smart_mode.clone(),
                            ts,
                        );
                    }
                    let _ = app.emit(HISTORY_UPDATED_EVENT, ());
                    record_stats_for_dictation(&app, &expanded, audio_ms);

                    let auto_scratchpad = app_context::should_auto_scratchpad(
                        current_app.as_deref(),
                        current_window_title.as_deref(),
                        &cfg.scratchpad_apps,
                    );
                    let route_scratchpad = should_route_to_scratchpad(
                        app.state::<AppState>()
                            .dictate_to_scratchpad
                            .load(Ordering::SeqCst)
                            || auto_scratchpad,
                        false,
                    );
                    let action_label = if route_scratchpad {
                        let next_pad = app
                            .state::<AppState>()
                            .scratchpad
                            .lock()
                            .map(|mut g| {
                                *g = append_scratchpad_text(&g, &expanded);
                                g.clone()
                            })
                            .map_err(|_| "Scratchpad state lock poisoned".to_string())?;
                        let _ = app.emit(SCRATCHPAD_UPDATED_EVENT, &next_pad);
                        log_diagnostic("voice_macro_routed_to_scratchpad");
                        maybe_play_cue(&app, audio::AudioCue::Success);
                        "scratchpad"
                    } else {
                        let text_for_paste = expanded.clone();
                        let pm = paste_mode.clone();
                        let label = tauri::async_runtime::spawn_blocking(move || {
                            match clipboard::paste_with_mode(&text_for_paste, &pm) {
                                Ok(label) => Ok(label),
                                Err(paste_err) => {
                                    let _ = clipboard::write_clipboard_text(&text_for_paste);
                                    log_diagnostic(&format!("paste_failed_copied_fallback: {paste_err}"));
                                    Ok("copied_fallback")
                                }
                            }
                        })
                        .await
                        .map_err(|e| format!("Clipboard task failed: {e}"))?
                        .map_err(|e: String| e)?;
                        if label == "copied_fallback" {
                            emit_pipeline_warning(&app, "Copied to clipboard".to_string());
                        } else {
                            log_diagnostic("Clipboard paste & restore succeeded");
                            maybe_play_cue(&app, audio::AudioCue::Success);
                        }
                        label
                    };
                    let _ = app.emit(PIPELINE_SUCCESS_EVENT, action_label);
                    if let Some(pill) = app.get_webview_window("pill") {
                        position_pill_bottom_center(&app);
                        let _ = pill.show();
                    }
                }
                record_and_emit_metrics(
                    &app,
                    LastDictationMetrics {
                        audio_ms,
                        stt_ms,
                        llm_ms: 0,
                        total_ms: pipeline_start.elapsed().as_millis() as u64,
                        route: "voice_macro".to_string(),
                        engine,
                        smart_mode,
                        diff_guard_triggered: false,
                        paste_mode,
                    },
                );
                return Ok::<Option<String>, String>(Some(expanded));
            }
        }

        let skip_llm_by_rule = matched_rule.is_some_and(|r| r.skip_llm_cleanup);
        let mut llm_ms = 0u64;
        let mut diff_guard_triggered = false;
        let route: String;

        let raw_final_text = if skip_llm_by_rule
            || providers::should_use_short_phrase_fast_path(
                &raw_transcript,
                is_edit_mode,
                cfg.fast_path_short_phrases,
            )
        {
            route = "fast_path".to_string();
            let trimmed = raw_transcript.trim();
            let expanded = providers::apply_voice_snippets_for_app(
                trimmed,
                &cfg.voice_snippets,
                current_app.as_deref(),
                current_window_title.as_deref(),
            );
            let words = trimmed.split_whitespace().count();
            log_diagnostic(&format!(
                "LLM skipped ({}): words={} chars={} app='{}' category='{}'",
                if skip_llm_by_rule { "app_rule" } else { "short_phrase_fast_path" },
                words,
                expanded.chars().count(),
                current_app.as_deref().unwrap_or("unknown"),
                app_category
                    .map(|c| c.as_str())
                    .unwrap_or("general")
            ));
            expanded
        } else {
            route = if is_edit_mode {
                "edit_mode".to_string()
            } else {
                "llm".to_string()
            };
            let clipboard_ctx = if !is_edit_mode && cfg.clipboard_context_enabled {
                clipboard::snapshot_clipboard_text()
                    .and_then(|t| providers::sanitize_clipboard_context(&t))
            } else {
                None
            };
            let llm_key = secrets::get_api_key(ApiKeySlot::Llm).map_err(|e| e.to_string())?;
            let llm_start = Instant::now();
            let llm_result = providers::cleanup_transcript_with_rule_and_clipboard(
                &raw_transcript,
                selected_text.as_deref(),
                app_category,
                matched_rule,
                clipboard_ctx.as_deref(),
                &effective_cfg,
                llm_key.as_deref(),
            )
            .await
            .map_err(|e| e.to_string());
            llm_ms = llm_start.elapsed().as_millis() as u64;

            let llm_err_note = llm_result.as_ref().err().cloned();
            let (text, used_fallback) = resolve_dictation_output_for_app(
                &raw_transcript,
                llm_result,
                is_edit_mode,
                &cfg.voice_snippets,
                current_app.as_deref(),
                current_window_title.as_deref(),
            )?;

            if used_fallback {
                if let Some(reason) = llm_err_note {
                    log_diagnostic(&format!(
                        "LLM failed ({reason}); fell back to raw STT transcript (chars={})",
                        text.chars().count()
                    ));
                }
            } else {
                log_diagnostic(&format!(
                    "LLM succeeded: model='{}' chars={} app='{}' category='{}'",
                    cfg.llm_model,
                    text.chars().count(),
                    current_app.as_deref().unwrap_or("unknown"),
                    app_category
                        .map(|c| c.as_str())
                        .unwrap_or("general")
                ));
                if !is_edit_mode {
                    let dropped = providers::detect_dropped_tokens(&raw_transcript, &text);
                    if !dropped.is_empty() {
                        diff_guard_triggered = true;
                        log_diagnostic(&format!(
                            "diff_guard_triggered: dropped_count={}",
                            dropped.len()
                        ));
                        emit_pipeline_warning(
                            &app,
                            "AI edited key tokens — raw saved in tray".to_string(),
                        );
                    }
                }
            }
            text
        };

        let is_terminal = current_app
            .as_deref()
            .map(|app_name| app_context::is_app_in_smart_list(app_name, &cfg.smart_app_list))
            .unwrap_or(false);
        let preserve_raw = app_context::should_preserve_raw(
            current_app.as_deref(),
            current_window_title.as_deref(),
            &cfg.preserve_raw_apps,
        );

        let final_text = if is_edit_mode {
            raw_final_text
        } else if preserve_raw {
            let replaced = providers::apply_replacements(&raw_final_text, &cfg.custom_replacements);
            app_context::normalize_dictation_spacing(&replaced, false, true)
        } else {
            let formatted =
                providers::apply_app_rule_formatting(&raw_final_text, matched_rule);
            let ctx_formatted = if cfg.smart_app_formatting {
                if let Some(app_name) = current_app.as_deref() {
                    app_context::format_for_app_context_with_list(
                        &formatted,
                        app_name,
                        &cfg.smart_app_list,
                    )
                } else {
                    formatted
                }
            } else {
                formatted
            };
            let replaced = providers::apply_replacements(&ctx_formatted, &cfg.custom_replacements);
            let defillered = app_context::strip_filler_words_with_list(
                &replaced,
                cfg.remove_filler_words,
                &cfg.custom_filler_words,
            );
            let spaced = app_context::normalize_dictation_spacing(
                &defillered,
                cfg.smart_app_formatting,
                is_terminal,
            );
            let apply_prose_polish = !(cfg.smart_app_formatting && is_terminal);
            apply_prose_polish_pipeline(&spaced, &cfg, apply_prose_polish)
        };

        if !final_text.trim().is_empty() {
            let app_state = app.state::<AppState>();
            if let Ok(mut guard) = app_state.history.lock() {
                guard.push(final_text.clone());
            }
            if let Ok(mut rguard) = app_state.recent_dictations.lock() {
                let id = app_state
                    .next_recent_id
                    .fetch_add(1, Ordering::SeqCst);
                let ts = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis() as u64)
                    .unwrap_or(0);
                push_recent_dictation_entry(
                    &mut rguard,
                    id,
                    final_text.clone(),
                    engine.clone(),
                    smart_mode.clone(),
                    ts,
                );
            }
            let _ = app.emit(HISTORY_UPDATED_EVENT, ());
            record_stats_for_dictation(&app, &final_text, audio_ms);
        }

        const CONTINUATION_WINDOW_SECS: u64 = 120;
        let prev_char = app
            .state::<AppState>()
            .last_paste_context
            .lock()
            .ok()
            .and_then(|guard| {
                guard.and_then(|(ch, ts)| {
                    if ts.elapsed() <= std::time::Duration::from_secs(CONTINUATION_WINDOW_SECS) {
                        Some(ch)
                    } else {
                        None
                    }
                })
            });
        let text_for_paste = if is_edit_mode || preserve_raw {
            final_text.clone()
        } else {
            app_context::apply_continuation_spacing(&final_text, prev_char, is_terminal)
        };
        let auto_scratchpad = app_context::should_auto_scratchpad(
            current_app.as_deref(),
            current_window_title.as_deref(),
            &cfg.scratchpad_apps,
        );
        let route_scratchpad = should_route_to_scratchpad(
            app.state::<AppState>()
                .dictate_to_scratchpad
                .load(Ordering::SeqCst)
                || auto_scratchpad,
            is_edit_mode,
        );
        let mut effective_paste_mode = paste_mode.clone();
        if !text_for_paste.is_empty() {
            let action_label = if route_scratchpad {
                effective_paste_mode = "scratchpad".to_string();
                let next_pad = app
                    .state::<AppState>()
                    .scratchpad
                    .lock()
                    .map(|mut g| {
                        *g = append_scratchpad_text(&g, &final_text);
                        g.clone()
                    })
                    .map_err(|_| "Scratchpad state lock poisoned".to_string())?;
                let _ = app.emit(SCRATCHPAD_UPDATED_EVENT, &next_pad);
                log_diagnostic("dictation_routed_to_scratchpad");
                maybe_play_cue(&app, audio::AudioCue::Success);
                "scratchpad"
            } else {
                let pm = paste_mode.clone();
                if pm != "copy_only" {
                    let prev_clip = clipboard::snapshot_clipboard_text();
                    if let Ok(mut cguard) = app.state::<AppState>().last_clipboard_before_paste.lock() {
                        *cguard = prev_clip;
                    }
                }
                let last_char_for_ctx = text_for_paste.chars().last();
                let paste_text_owned = text_for_paste.clone();
                let label = tauri::async_runtime::spawn_blocking(move || {
                    match clipboard::paste_with_mode(&paste_text_owned, &pm) {
                        Ok(label) => Ok(label),
                        Err(paste_err) => {
                            let _ = clipboard::write_clipboard_text(&paste_text_owned);
                            log_diagnostic(&format!("paste_failed_copied_fallback: {paste_err}"));
                            Ok("copied_fallback")
                        }
                    }
                })
                .await
                .map_err(|e| format!("Clipboard task failed: {e}"))?
                .map_err(|e: String| e)?;
                if label == "copied_fallback" {
                    emit_pipeline_warning(&app, "Copied to clipboard".to_string());
                } else {
                    log_diagnostic("Clipboard paste & restore succeeded");
                    maybe_play_cue(&app, audio::AudioCue::Success);
                    if paste_mode != "copy_only" {
                        if let Some(ch) = last_char_for_ctx {
                            if let Ok(mut pguard) = app.state::<AppState>().last_paste_context.lock() {
                                *pguard = Some((ch, Instant::now()));
                            }
                        }
                    }
                }
                label
            };
            let _ = app.emit(PIPELINE_SUCCESS_EVENT, action_label);
            if let Some(pill) = app.get_webview_window("pill") {
                position_pill_bottom_center(&app);
                let _ = pill.show();
            }
        }

        record_and_emit_metrics(
            &app,
            LastDictationMetrics {
                audio_ms,
                stt_ms,
                llm_ms,
                total_ms: pipeline_start.elapsed().as_millis() as u64,
                route,
                engine,
                smart_mode,
                diff_guard_triggered,
                paste_mode: effective_paste_mode,
            },
        );

        Ok::<Option<String>, String>(Some(final_text))
    }
    .await;

    match result {
        Ok(Some(final_text)) => {
            if !final_text.trim().is_empty() {
                let app_state = app.state::<AppState>();
                if let Ok(mut guard) = app_state.pipeline_state.lock() {
                    *guard = PipelineState::Idle;
                }
                let _ = app.emit(PIPELINE_STATE_EVENT, PipelineState::Idle);
                let app_clone = app.clone();
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(std::time::Duration::from_millis(750)).await;
                    if current_pipeline_state(&app_clone) == Some(PipelineState::Idle) {
                        if let Some(pill) = app_clone.get_webview_window("pill") {
                            let _ = pill.hide();
                        }
                    }
                });
            } else {
                set_pipeline_state(&app, PipelineState::Idle);
            }
            Ok(final_text)
        }
        Ok(None) => {
            // Skipped due to silence; leave the pill visible briefly for the amber warning timer.
            let app_state = app.state::<AppState>();
            if let Ok(mut guard) = app_state.pipeline_state.lock() {
                *guard = PipelineState::Idle;
            }
            let _ = app.emit(PIPELINE_STATE_EVENT, PipelineState::Idle);
            Ok(String::new())
        }
        Err(err) => {
            set_pipeline_state(&app, PipelineState::Idle);
            log_diagnostic(&format!("Pipeline failed: {err}"));
            Err(err)
        }
    }
}

fn is_hold_mode(app: &AppHandle) -> bool {
    let app_state = app.state::<AppState>();
    app_state
        .config
        .lock()
        .map(|c| {
            c.hotkey_mode.trim().eq_ignore_ascii_case("push_to_talk")
                || c.recording_mode.trim().eq_ignore_ascii_case("hold")
        })
        .unwrap_or(false)
}

fn apply_dock_mic_selection(app: &AppHandle, device: Option<String>) {
    let updated = {
        let app_state = app.state::<AppState>();
        let Ok(mut guard) = app_state.config.lock() else {
            return;
        };
        guard.input_device_name = device.filter(|s| !s.trim().is_empty());
        guard.clone()
    };
    if let Err(err) = config::save_config(&updated) {
        log_diagnostic(&format!("dock_mic_switch_save_failed: {err}"));
        emit_pipeline_error(app, format!("Failed to save microphone selection: {err}"));
        return;
    }
    let _ = app.emit("config-updated", &updated);
    log_diagnostic(&format!(
        "dock_mic_switched: system_default={}",
        updated.input_device_name.is_none()
    ));
}

fn is_foreground_app_ignored(app: &AppHandle) -> bool {
    let ignored_apps = app
        .state::<AppState>()
        .config
        .lock()
        .ok()
        .map(|c| c.ignored_apps.clone())
        .unwrap_or_default();
    if ignored_apps.is_empty() {
        return false;
    }
    let app_name = detect_foreground_process();
    let window_title = detect_foreground_window_title();
    record_last_app_context(app, app_name.as_deref(), window_title.as_deref());
    app_context::should_ignore_app(app_name.as_deref(), window_title.as_deref(), &ignored_apps)
}

fn handle_hotkey_event(app: AppHandle, key_state: HotKeyState) {
    if app
        .state::<AppState>()
        .hotkeys_paused
        .load(Ordering::SeqCst)
    {
        return;
    }
    let Some(current) = current_pipeline_state(&app) else {
        return;
    };
    if current == PipelineState::Idle && key_state == HotKeyState::Pressed && is_foreground_app_ignored(&app) {
        log_diagnostic("hotkey_suppressed_ignored_app");
        return;
    }

    let mode = if is_hold_mode(&app) {
        "push_to_talk"
    } else {
        "toggle"
    };
    let is_recording = current == PipelineState::Recording;
    let is_processing = current == PipelineState::Processing;

    match hotkey::resolve_hotkey_action(mode, key_state, is_recording, is_processing) {
        Some(true) => {
            if let Err(err) = start_recording_internal(&app, None) {
                emit_pipeline_error(&app, err);
            }
        }
        Some(false) => {
            let app_clone = app.clone();
            tauri::async_runtime::spawn(async move {
                if let Err(err) = stop_and_process_internal(app_clone.clone(), None).await {
                    emit_pipeline_error(&app_clone, err);
                }
            });
        }
        None => {}
    }
}

fn handle_edit_mode_event(app: AppHandle, key_state: HotKeyState) {
    if app
        .state::<AppState>()
        .hotkeys_paused
        .load(Ordering::SeqCst)
    {
        return;
    }
    let Some(current) = current_pipeline_state(&app) else {
        return;
    };
    if current == PipelineState::Idle && key_state == HotKeyState::Pressed && is_foreground_app_ignored(&app) {
        log_diagnostic("edit_hotkey_suppressed_ignored_app");
        return;
    }

    if is_hold_mode(&app) {
        match (key_state, current) {
            (HotKeyState::Pressed, PipelineState::Idle) => {
                handle_edit_mode_toggle(app);
            }
            (HotKeyState::Released, PipelineState::Recording) => {
                let app_clone = app.clone();
                tauri::async_runtime::spawn(async move {
                    if let Err(err) = stop_and_process_internal(app_clone.clone(), None).await {
                        emit_pipeline_error(&app_clone, err);
                    }
                });
            }
            _ => {}
        }
        return;
    }

    if key_state == HotKeyState::Pressed {
        handle_edit_mode_toggle(app);
    }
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
            let auto_capture = app
                .state::<AppState>()
                .config
                .lock()
                .map(|c| c.auto_capture_selection)
                .unwrap_or(true);
            let app_clone = app.clone();
            tauri::async_runtime::spawn(async move {
                let captured = tauri::async_runtime::spawn_blocking(move || {
                    if auto_capture {
                        clipboard::capture_selected_text_and_restore()
                    } else {
                        Ok(clipboard::snapshot_clipboard_text()
                            .map(|t| t.trim().to_string())
                            .filter(|t| !t.is_empty()))
                    }
                })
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

fn build_tray_menu(app: &AppHandle, cfg: &AppConfig) -> tauri::Result<Menu<tauri::Wry>> {
    let open_item = MenuItem::with_id(app, TRAY_OPEN_ID, "Open Settings", true, None::<&str>)?;
    let toggle_item =
        MenuItem::with_id(app, TRAY_TOGGLE_ID, "Start/Stop Recording", true, None::<&str>)?;
    let copy_last_item =
        MenuItem::with_id(app, TRAY_COPY_LAST_ID, "Copy Last Dictation", true, None::<&str>)?;
    let repaste_last_item = MenuItem::with_id(
        app,
        TRAY_REPASTE_LAST_ID,
        "Re-paste Last Dictation",
        true,
        None::<&str>,
    )?;
    let copy_raw_item =
        MenuItem::with_id(app, TRAY_COPY_RAW_ID, "Copy Raw Transcript", true, None::<&str>)?;
    let smart_modes_item = CheckMenuItem::with_id(
        app,
        TRAY_SMART_MODES_ID,
        "Per-App Smart Modes",
        true,
        cfg.smart_modes_enabled,
        None::<&str>,
    )?;
    let paused = app
        .state::<AppState>()
        .hotkeys_paused
        .load(Ordering::SeqCst);
    let pause_item = MenuItem::with_id(
        app,
        TRAY_PAUSE_HOTKEYS_ID,
        if paused {
            "Resume Hotkeys"
        } else {
            "Pause Hotkeys"
        },
        true,
        None::<&str>,
    )?;

    let active_lower = cfg
        .active_project_dictionary
        .as_deref()
        .map(|s| s.trim().to_ascii_lowercase());
    let none_label = if active_lower.is_none() {
        "• None (Global Only)"
    } else {
        "None (Global Only)"
    };
    let none_item = MenuItem::with_id(app, TRAY_PROJ_DICT_NONE_ID, none_label, true, None::<&str>)?;
    let proj_submenu = Submenu::with_id(app, "proj-dict-menu", "Project Dictionary", true)?;
    proj_submenu.append(&none_item)?;

    for dict in &cfg.project_dictionaries {
        let name = dict.name.trim();
        if name.is_empty() {
            continue;
        }
        let is_active = active_lower
            .as_deref()
            .is_some_and(|a| a == name.to_ascii_lowercase());
        let label = if is_active {
            format!("• {name}")
        } else {
            name.to_string()
        };
        let item = MenuItem::with_id(
            app,
            format!("{TRAY_PROJ_DICT_PREFIX}{name}"),
            label,
            true,
            None::<&str>,
        )?;
        proj_submenu.append(&item)?;
    }

    let quit_item = MenuItem::with_id(app, TRAY_QUIT_ID, "Quit", true, None::<&str>)?;
    Menu::with_items(
        app,
        &[
            &open_item,
            &toggle_item,
            &pause_item,
            &smart_modes_item,
            &proj_submenu,
            &repaste_last_item,
            &copy_last_item,
            &copy_raw_item,
            &quit_item,
        ],
    )
}

fn rebuild_tray_menu(app: &AppHandle, cfg: &AppConfig) {
    if let Some(tray) = app.tray_by_id("main-tray") {
        if let Ok(menu) = build_tray_menu(app, cfg) {
            let _ = tray.set_menu(Some(menu));
        }
    }
}

fn set_active_project_dictionary_from_tray(app: &AppHandle, next: Option<String>) {
    let updated_cfg = {
        let app_state = app.state::<AppState>();
        let Ok(mut guard) = app_state.config.lock() else {
            return;
        };
        guard.active_project_dictionary = next.clone();
        guard.clone()
    };
    let _ = config::save_config(&updated_cfg);
    rebuild_tray_menu(app, &updated_cfg);
    log_diagnostic(&format!(
        "active_project_dictionary_changed: active={}",
        next.is_some()
    ));
}

fn setup_tray(app: &mut tauri::App, initial_config: &AppConfig) -> tauri::Result<()> {
    let menu = build_tray_menu(app.handle(), initial_config)?;

    let mut builder = TrayIconBuilder::with_id("main-tray")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            let id = event.id().as_ref();
            if id == TRAY_PROJ_DICT_NONE_ID {
                set_active_project_dictionary_from_tray(app, None);
                return;
            }
            if let Some(name) = id.strip_prefix(TRAY_PROJ_DICT_PREFIX) {
                set_active_project_dictionary_from_tray(app, Some(name.to_string()));
                return;
            }
            match id {
                TRAY_OPEN_ID => show_main_window(app),
                TRAY_TOGGLE_ID => handle_hotkey_toggle(app.clone()),
                TRAY_REPASTE_LAST_ID => {
                    let app_clone = app.clone();
                    tauri::async_runtime::spawn(async move {
                        if let Err(err) = repaste_last_dictation(app_clone.clone()).await {
                            emit_pipeline_error(&app_clone, err);
                        }
                    });
                }
                TRAY_PAUSE_HOTKEYS_ID => {
                    let current_paused = app
                        .state::<AppState>()
                        .hotkeys_paused
                        .load(Ordering::SeqCst);
                    set_hotkeys_paused(app.clone(), !current_paused);
                }
                TRAY_SMART_MODES_ID => {
                    let updated_cfg = {
                        let app_state = app.state::<AppState>();
                        let Ok(mut guard) = app_state.config.lock() else {
                            return;
                        };
                        guard.smart_modes_enabled = !guard.smart_modes_enabled;
                        guard.clone()
                    };
                    let _ = config::save_config(&updated_cfg);
                    rebuild_tray_menu(app, &updated_cfg);
                    log_diagnostic(&format!(
                        "smart_modes_toggled: enabled={}",
                        updated_cfg.smart_modes_enabled
                    ));
                }
                TRAY_COPY_LAST_ID => {
                    copy_last_dictation_to_clipboard(app);
                }
                TRAY_COPY_RAW_ID => {
                    let raw = {
                        let app_state = app.state::<AppState>();
                        let guard = app_state.last_raw_transcript.lock().ok();
                        guard.and_then(|r| r.clone())
                    };
                    if let Some(text) = raw {
                        match clipboard::write_clipboard_text(&text) {
                            Ok(()) => {
                                log_diagnostic(&format!(
                                    "Copied raw transcript to clipboard (chars={})",
                                    text.chars().count()
                                ));
                            }
                            Err(err) => {
                                emit_pipeline_error(app, err.to_string());
                            }
                        }
                    }
                }
                TRAY_QUIT_ID => {
                    let app_state = app.state::<AppState>();
                    app_state.user_requested_quit.store(true, Ordering::SeqCst);
                    log_diagnostic("tray_quit_requested");
                    app.exit(0);
                }
                _ => {}
            }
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

fn should_start_hidden_from_args<I, S>(args: I) -> bool
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    args.into_iter().any(|arg| arg.as_ref() == "--autostart")
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let (initial_config, recovered_from_backup) = match config::config_path() {
        Ok(path) => config::load_config_with_backup_fallback(&path),
        Err(_) => (AppConfig::default(), false),
    };
    if recovered_from_backup {
        log_diagnostic(
            "WARNING: config.json was corrupt or unreadable; auto-recovered from rolling backup.",
        );
    }
    let initial_hotkey = initial_config.hotkey.clone();
    let initial_edit_hotkey = initial_config.edit_mode_hotkey.clone();
    let initial_toggle_dock_hotkey = initial_config.toggle_dock_hotkey.trim().to_string();
    let initial_pause_hotkey = initial_config.pause_hotkey.trim().to_string();
    let initial_undo_hotkey = initial_config.undo_hotkey.trim().to_string();
    let initial_copy_last_hotkey = initial_config.copy_last_hotkey.trim().to_string();
    let initial_retranscribe_hotkey = initial_config.retranscribe_hotkey.trim().to_string();
    let initial_scratchpad_hotkey = initial_config.scratchpad_hotkey.trim().to_string();
    let initial_dock_enabled =
        initial_config.always_show_dock_pill || initial_config.dock_pill_enabled;
    let initial_whisper_auto =
        initial_config.local_whisper_enabled && initial_config.local_whisper_auto_start;
    let initial_whisper_model = initial_config.local_whisper_model.clone();
    let initial_whisper_port = initial_config.local_whisper_port;
    let tray_config = initial_config.clone();
    let start_hidden = should_start_hidden_from_args(std::env::args());

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if should_start_hidden_from_args(args) {
                log_diagnostic("single_instance_ignored_autostart");
                return;
            }
            log_diagnostic("single_instance_focus_existing");
            show_main_window(app);
        }))
        .manage(AppState::new(initial_config))
        .on_menu_event(|app, event| match event.id().as_ref() {
            DOCK_MENU_TOGGLE_ID => handle_hotkey_toggle(app.clone()),
            DOCK_MENU_PAUSE_HOTKEYS_ID => {
                let current_paused = app
                    .state::<AppState>()
                    .hotkeys_paused
                    .load(Ordering::SeqCst);
                set_hotkeys_paused(app.clone(), !current_paused);
            }
            DOCK_MENU_SCRATCHPAD_MODE_ID => {
                let current = app
                    .state::<AppState>()
                    .dictate_to_scratchpad
                    .load(Ordering::SeqCst);
                set_dictate_to_scratchpad(app.clone(), !current);
            }
            DOCK_MENU_COPY_SCRATCHPAD_ID => {
                let text = app
                    .state::<AppState>()
                    .scratchpad
                    .lock()
                    .ok()
                    .map(|g| g.clone())
                    .unwrap_or_default();
                if text.is_empty() {
                    emit_pipeline_error(app, "Scratchpad is empty.".to_string());
                } else if let Err(err) = clipboard::write_clipboard_text(&text) {
                    emit_pipeline_error(app, err.to_string());
                } else {
                    let _ = app.emit(PIPELINE_SUCCESS_EVENT, "copied_fallback");
                }
            }
            DOCK_MENU_COPY_LAST_ID => {
                copy_last_dictation_to_clipboard(app);
            }
            DOCK_MENU_REPASTE_LAST_ID => {
                let app_clone = app.clone();
                tauri::async_runtime::spawn(async move {
                    if let Err(err) = repaste_last_dictation(app_clone.clone()).await {
                        emit_pipeline_error(&app_clone, err);
                    }
                });
            }
            DOCK_MENU_RETRANSCRIBE_ID => {
                let app_clone = app.clone();
                tauri::async_runtime::spawn(async move {
                    match retranscribe_last_audio(app_clone.clone()).await {
                        Ok(text) => {
                            if let Err(err) = clipboard::write_clipboard_text(&text) {
                                emit_pipeline_error(&app_clone, err.to_string());
                            } else {
                                let _ = app_clone.emit(PIPELINE_SUCCESS_EVENT, "copied_fallback");
                            }
                        }
                        Err(err) => emit_pipeline_error(&app_clone, err),
                    }
                });
            }
            DOCK_MENU_UNDO_LAST_ID => {
                if let Err(err) = undo_last_dictation(app.clone()) {
                    emit_pipeline_error(app, err);
                }
            }
            DOCK_MENU_MIC_DEFAULT_ID => {
                apply_dock_mic_selection(app, None);
            }
            id if id.starts_with(DOCK_MENU_MIC_PREFIX) => {
                let dev = id[DOCK_MENU_MIC_PREFIX.len()..].to_string();
                apply_dock_mic_selection(app, Some(dev));
            }
            DOCK_MENU_OPEN_SETTINGS_ID => show_main_window(app),
            _ => {}
        })
        .on_window_event(|window, event| {
            if window.label() == "main" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                    log_diagnostic("main_window_hidden_to_tray");
                }
            }
        })
        .setup(move |app| {
            setup_tray(app, &tray_config)?;

            if start_hidden {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.hide();
                }
                log_diagnostic("Started silently in system tray (--autostart)");
            }

            sync_dock_visibility(app.handle(), initial_dock_enabled);

            {
                let fs_handle = app.handle().clone();
                std::thread::spawn(move || {
                    let mut hidden_for_fullscreen = false;
                    let mut paused_for_fullscreen = false;
                    loop {
                        std::thread::sleep(std::time::Duration::from_millis(1200));
                        let (dock_enabled, auto_hide, quiet_hotkeys_fs, manually_hidden, is_busy, currently_paused) = {
                            let st = fs_handle.state::<AppState>();
                            let cfg_triple = st
                                .config
                                .lock()
                                .ok()
                                .map(|c| {
                                    (
                                        c.always_show_dock_pill || c.dock_pill_enabled,
                                        c.auto_hide_fullscreen,
                                        c.pause_hotkeys_in_fullscreen,
                                    )
                                })
                                .unwrap_or((false, false, false));
                            let manual_hide = st.dock_manually_hidden.load(Ordering::SeqCst);
                            let busy = !matches!(
                                st.pipeline_state.lock().map(|g| *g).ok(),
                                Some(PipelineState::Idle)
                            );
                            let paused = st.hotkeys_paused.load(Ordering::SeqCst);
                            (cfg_triple.0, cfg_triple.1, cfg_triple.2, manual_hide, busy, paused)
                        };

                        if !quiet_hotkeys_fs && paused_for_fullscreen {
                            paused_for_fullscreen = false;
                            set_hotkeys_paused(fs_handle.clone(), false);
                        }

                        if is_busy {
                            continue;
                        }

                        let Some(dock) = fs_handle.get_webview_window("dock") else {
                            continue;
                        };
                        let bounds: Vec<(i32, i32, i32, i32)> = dock
                            .available_monitors()
                            .unwrap_or_default()
                            .into_iter()
                            .map(|m| {
                                let bx = m.position().x;
                                let by = m.position().y;
                                (bx, by, bx + m.size().width as i32, by + m.size().height as i32)
                            })
                            .collect();

                        let fullscreen = if (dock_enabled && auto_hide && !manually_hidden)
                            || quiet_hotkeys_fs
                            || paused_for_fullscreen
                            || hidden_for_fullscreen
                        {
                            is_foreground_window_fullscreen(&bounds)
                        } else {
                            false
                        };

                        if quiet_hotkeys_fs {
                            if fullscreen && !paused_for_fullscreen && !currently_paused {
                                paused_for_fullscreen = true;
                                set_hotkeys_paused(fs_handle.clone(), true);
                            } else if !fullscreen && paused_for_fullscreen {
                                paused_for_fullscreen = false;
                                set_hotkeys_paused(fs_handle.clone(), false);
                            }
                        }

                        if manually_hidden {
                            continue;
                        }

                        if !dock_enabled || !auto_hide {
                            if hidden_for_fullscreen {
                                hidden_for_fullscreen = false;
                                if dock_enabled {
                                    sync_dock_visibility(&fs_handle, true);
                                }
                            }
                            continue;
                        }

                        if fullscreen && !hidden_for_fullscreen {
                            hidden_for_fullscreen = true;
                            let _ = dock.hide();
                        } else if !fullscreen && hidden_for_fullscreen {
                            hidden_for_fullscreen = false;
                            sync_dock_visibility(&fs_handle, true);
                        }
                    }
                });
            }

            if initial_whisper_auto {
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    let st = handle.state::<AppState>();
                    let status = st
                        .local_whisper
                        .status(&initial_whisper_model, initial_whisper_port);
                    if status.binary_installed && status.model_installed {
                        match st
                            .local_whisper
                            .start(&initial_whisper_model, initial_whisper_port)
                        {
                            Ok(()) => log_diagnostic(&format!(
                                "local_whisper_auto_started: model='{initial_whisper_model}' port={initial_whisper_port}"
                            )),
                            Err(err) => log_diagnostic(&format!(
                                "local_whisper_auto_start_failed: {err}"
                            )),
                        }
                    }
                });
            }

            let dictate_handle = app.handle().clone();
            let edit_handle = app.handle().clone();
            let dock_toggle_handle = app.handle().clone();
            let pause_handle = app.handle().clone();
            let undo_handle = app.handle().clone();
            let copy_handle = app.handle().clone();
            let retranscribe_handle = app.handle().clone();
            let scratchpad_handle = app.handle().clone();
            let cancel_handle = app.handle().clone();
            match hotkey::register_hotkeys(
                &initial_hotkey,
                &initial_edit_hotkey,
                &initial_toggle_dock_hotkey,
                &initial_pause_hotkey,
                &initial_undo_hotkey,
                &initial_copy_last_hotkey,
                &initial_retranscribe_hotkey,
                &initial_scratchpad_hotkey,
                move |key_state| handle_hotkey_event(dictate_handle.clone(), key_state),
                move |key_state| handle_edit_mode_event(edit_handle.clone(), key_state),
                move || toggle_dock_pill_visibility(&dock_toggle_handle),
                move || {
                    let current_paused = pause_handle
                        .state::<AppState>()
                        .hotkeys_paused
                        .load(Ordering::SeqCst);
                    set_hotkeys_paused(pause_handle.clone(), !current_paused);
                },
                move || {
                    if let Err(err) = undo_last_dictation(undo_handle.clone()) {
                        log_diagnostic(&format!("undo_hotkey_noop: {err}"));
                    }
                },
                move || {
                    copy_last_dictation_to_clipboard(&copy_handle);
                },
                move || {
                    let app_clone = retranscribe_handle.clone();
                    tauri::async_runtime::spawn(async move {
                        match retranscribe_last_audio(app_clone.clone()).await {
                            Ok(text) => {
                                if let Err(err) = clipboard::write_clipboard_text(&text) {
                                    emit_pipeline_error(&app_clone, err.to_string());
                                } else {
                                    let _ = app_clone.emit(PIPELINE_SUCCESS_EVENT, "copied_fallback");
                                }
                            }
                            Err(err) => log_diagnostic(&format!("retranscribe_hotkey_noop: {err}")),
                        }
                    });
                },
                move || {
                    let current = scratchpad_handle
                        .state::<AppState>()
                        .dictate_to_scratchpad
                        .load(Ordering::SeqCst);
                    set_dictate_to_scratchpad(scratchpad_handle.clone(), !current);
                },
                move || cancel_recording_via_esc(&cancel_handle),
            ) {
                Ok(()) => {
                    log_diagnostic(&format!(
                        "hotkey_registered: dictate='{initial_hotkey}' edit='{initial_edit_hotkey}' toggle_dock='{initial_toggle_dock_hotkey}' pause='{initial_pause_hotkey}' undo='{initial_undo_hotkey}' copy_last='{initial_copy_last_hotkey}' retranscribe='{initial_retranscribe_hotkey}' scratchpad='{initial_scratchpad_hotkey}'"
                    ));
                }
                Err(err) => {
                    let msg = format!(
                        "Hotkey registration failed (dictate='{initial_hotkey}', edit='{initial_edit_hotkey}', toggle_dock='{initial_toggle_dock_hotkey}', pause='{initial_pause_hotkey}', undo='{initial_undo_hotkey}', copy_last='{initial_copy_last_hotkey}', retranscribe='{initial_retranscribe_hotkey}', scratchpad='{initial_scratchpad_hotkey}'): {err}"
                    );
                    log_diagnostic(&format!("hotkey_registration_failed: {msg}"));
                    emit_pipeline_error(app.handle(), msg);
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            update_config,
            export_non_secret_config,
            import_non_secret_config,
            export_safe_settings,
            import_safe_settings,
            export_snippets_json,
            import_snippets_json,
            preview_prose_polish,
            export_voice_commands_json,
            import_voice_commands_json,
            undo_last_dictation,
            secrets::save_api_key,
            secrets::delete_api_key,
            secrets::has_api_key,
            get_pipeline_state,
            get_history,
            clear_history,
            copy_history_item,
            get_recent_dictations,
            clear_recent_dictations,
            clear_unpinned_history,
            undo_clear_history,
            toggle_pin_recent_dictation,
            copy_pinned_dictations,
            copy_history_export,
            export_history_markdown,
            play_sound_cue_preview,
            get_hotkey_health,
            repaste_last_dictation,
            get_stats,
            get_session_stats,
            reset_session_stats,
            reset_stats,
            restore_previous_config_backup,
            restore_config_backup,
            get_config_backup_status,
            get_config_backups_info,
            transcribe_audio_file,
            transcribe_audio_bytes,
            has_last_audio,
            retranscribe_last_audio,
            copy_text_to_clipboard,
            get_last_dictation_metrics,
            check_for_updates,
            get_local_whisper_status,
            install_local_whisper_server,
            download_local_whisper_model,
            start_local_whisper,
            stop_local_whisper,
            get_diagnostics_summary,
            get_diagnostics_summary_text,
            get_diagnostics_snapshot,
            get_launch_on_startup,
            set_launch_on_startup,
            get_autostart_status,
            set_autostart_status,
            list_input_devices,
            test_microphone_level,
            set_dock_pill_visible,
            get_dock_position,
            move_dock_window,
            set_dock_position,
            reset_dock_position,
            reset_dock_visuals,
            copy_diagnostics_summary,
            get_last_app_context,
            export_diagnostics_summary,
            save_diagnostics_bundle_to_file,
            get_dictate_to_scratchpad,
            set_dictate_to_scratchpad,
            get_scratchpad,
            set_scratchpad,
            append_to_scratchpad,
            copy_scratchpad,
            clear_scratchpad,
            copy_and_clear_scratchpad,
            restore_cleared_scratchpad,
            show_dock_context_menu,
            toggle_recording,
            toggle_dictation_from_ui,
            cancel_recording,
            get_hotkeys_paused,
            set_hotkeys_paused,
            open_settings,
            get_config_dir_path,
            open_config_folder,
            start_recording,
            stop_and_process,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|app_handle, event| {
        if let tauri::RunEvent::ExitRequested { api, .. } = event {
            let allow_exit = app_handle
                .state::<AppState>()
                .user_requested_quit
                .load(Ordering::SeqCst);
            if !allow_exit {
                api.prevent_exit();
                log_diagnostic("prevented_unexpected_exit");
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recent_dictations_ring_buffer_caps_at_10_newest_first_and_clears() {
        let mut buf: VecDeque<RecentDictation> = VecDeque::new();
        push_recent_dictation_entry(
            &mut buf,
            1,
            "   ".to_string(),
            "Local Whisper".to_string(),
            "general".to_string(),
            100,
        );
        assert!(buf.is_empty());

        for i in 1..=14u64 {
            push_recent_dictation_entry(
                &mut buf,
                i,
                format!("dictation-{i}"),
                "Local Whisper".to_string(),
                "code_terminal".to_string(),
                1000 + i,
            );
        }

        assert_eq!(buf.len(), RECENT_DICTATIONS_CAPACITY);
        assert_eq!(buf.front().map(|e| e.text.as_str()), Some("dictation-14"));
        assert_eq!(buf.back().map(|e| e.text.as_str()), Some("dictation-5"));
        assert_eq!(buf.front().map(|e| e.id), Some(14));

        // Pin the oldest entry and ensure pushing a new entry keeps it alive.
        if let Some(oldest) = buf.back_mut() {
            oldest.pinned = true;
        }
        push_recent_dictation_entry(
            &mut buf,
            15,
            "dictation-15".to_string(),
            "Local Whisper".to_string(),
            "code_terminal".to_string(),
            1015,
        );
        assert_eq!(buf.len(), RECENT_DICTATIONS_CAPACITY);
        assert!(buf.iter().any(|e| e.id == 5 && e.pinned));
        assert!(!buf.iter().any(|e| e.id == 6));

        buf.clear();
        assert!(buf.is_empty());
    }

    #[test]
    fn history_buffer_evicts_oldest_newest_first_and_clears() {
        let mut history = HistoryBuffer::default();
        history.push("   ".to_string());
        assert!(history.list().is_empty());

        for i in 1..=18 {
            history.push(format!("entry-{i}"));
        }

        let items = history.list();
        assert_eq!(items.len(), HISTORY_CAPACITY);
        assert_eq!(items[0], "entry-18");
        assert_eq!(items[HISTORY_CAPACITY - 1], "entry-4");
        assert_eq!(history.latest().as_deref(), Some("entry-18"));

        history.clear();
        assert!(history.list().is_empty());
        assert!(history.latest().is_none());
    }

    #[test]
    fn resolve_dictation_output_falls_back_on_llm_error_only_in_dictation() {
        let snippets = vec![config::Snippet {
            trigger: "sig".to_string(),
            replacement: "Best regards".to_string(),
            app_filter: String::new(),
        }];

        // Dictation LLM failure falls back to raw transcript + snippet expansion.
        let (text, fallback) = resolve_dictation_output(
            "  sig.  ",
            Err("LLM timeout".to_string()),
            false,
            &snippets,
        )
        .expect("dictation fallback should succeed");
        assert_eq!(text, "Best regards");
        assert!(fallback);

        // Dictation LLM success expands snippets with fallback = false.
        let (text_ok, fallback_ok) = resolve_dictation_output(
            "raw",
            Ok("Hello world.".to_string()),
            false,
            &snippets,
        )
        .expect("dictation ok should succeed");
        assert_eq!(text_ok, "Hello world.");
        assert!(!fallback_ok);

        // Edit Mode must propagate LLM errors instead of replacing selection with instruction.
        let edit_err = resolve_dictation_output(
            "make it shorter",
            Err("LLM timeout".to_string()),
            true,
            &snippets,
        );
        assert!(edit_err.is_err());

        // Edit Mode must NOT run snippet expansion.
        let (edit_ok, edit_fb) =
            resolve_dictation_output("make it sig", Ok("sig".to_string()), true, &snippets)
                .expect("edit mode ok should succeed");
        assert_eq!(edit_ok, "sig");
        assert!(!edit_fb);
    }

    #[test]
    fn diagnostics_snapshot_omits_secrets_and_formats_cleanly() {
        let snap = DiagnosticsSnapshot {
            version: "2.1.0".to_string(),
            os: "windows".to_string(),
            input_device: "System Default".to_string(),
            hotkey: "Ctrl+Shift+Space".to_string(),
            edit_mode_hotkey: "Ctrl+Shift+E".to_string(),
            whisper_binary_installed: true,
            whisper_model_installed: true,
            whisper_running: false,
            active_model: "base.en".to_string(),
            smart_modes_enabled: true,
            autostart_enabled: false,
            custom_rule_count: 2,
            replacement_rule_count: 3,
            total_dictations: 42,
            total_words: 512,
            last_metrics: Some(LastDictationMetrics {
                audio_ms: 1200,
                stt_ms: 180,
                llm_ms: 90,
                total_ms: 290,
                route: "llm".to_string(),
                engine: "Local Whisper".to_string(),
                smart_mode: "code_terminal".to_string(),
                diff_guard_triggered: false,
                paste_mode: "ctrl_v".to_string(),
            }),
        };
        let json = format_diagnostics_snapshot(&snap);
        assert!(json.contains("\"version\": \"2.1.0\""));
        assert!(json.contains("\"os\": \"windows\""));
        assert!(json.contains("\"active_model\": \"base.en\""));
        assert!(json.contains("\"total_words\": 512"));
        assert!(!json.to_ascii_lowercase().contains("api_key"));
        assert!(!json.to_ascii_lowercase().contains("secret"));
        assert!(!json.to_ascii_lowercase().contains("token"));
        assert!(!json.to_ascii_lowercase().contains("transcript"));
    }

    #[test]
    fn hotkeys_paused_toggle_state_transition() {
        let flag = AtomicBool::new(false);
        assert!(!flag.load(Ordering::SeqCst));
        assert!(apply_hotkeys_paused(&flag, true));
        assert!(flag.load(Ordering::SeqCst));
        assert!(!apply_hotkeys_paused(&flag, false));
        assert!(!flag.load(Ordering::SeqCst));
    }

    #[test]
    fn dock_bounds_check_handles_multi_monitor_and_offscreen() {
        let monitors = vec![(0, 0, 1920, 1080), (1920, 0, 1920, 1080)];
        assert!(is_point_visible_on_bounds(922, 1036, 76, 32, &monitors));
        assert!(is_point_visible_on_bounds(2400, 500, 76, 32, &monitors));
        assert!(!is_point_visible_on_bounds(4200, 500, 76, 32, &monitors));
        assert!(!is_point_visible_on_bounds(-500, 200, 76, 32, &monitors));
        assert!(!is_point_visible_on_bounds(100, 100, 76, 32, &[]));
    }

    #[test]
    fn snap_dock_position_snaps_edges_center_and_leaves_free() {
        let bounds = (0, 0, 1920, 1080);
        // Horizontal center (922) + bottom margin (1036)
        assert_eq!(snap_dock_position(935, 1020, 76, 32, bounds, 24), (922, 1036));
        // Left edge + top edge
        assert_eq!(snap_dock_position(20, 18, 76, 32, bounds, 24), (12, 12));
        // Right edge (1920 - 76 - 12 = 1832)
        assert_eq!(snap_dock_position(1820, 400, 76, 32, bounds, 24), (1832, 400));
        // Free placement untouched
        assert_eq!(snap_dock_position(450, 520, 76, 32, bounds, 24), (450, 520));
    }

    #[test]
    fn rect_covering_bounds_distinguishes_fullscreen_from_maximized() {
        let monitors = vec![(0, 0, 1920, 1080)];
        // Exact fullscreen & borderless 1px tolerance
        assert!(is_rect_covering_bounds((0, 0, 1920, 1080), &monitors));
        assert!(is_rect_covering_bounds((-1, -1, 1921, 1081), &monitors));
        // Maximized window stopping above taskbar
        assert!(!is_rect_covering_bounds((0, 0, 1920, 1032), &monitors));
        // Normal window
        assert!(!is_rect_covering_bounds((100, 100, 900, 700), &monitors));
    }

    #[test]
    fn safe_diagnostics_markdown_includes_summary_and_omits_secrets() {
        let mut cfg = AppConfig::default();
        cfg.hotkey_mode = "push_to_talk".to_string();
        cfg.smart_app_formatting = true;
        cfg.always_show_dock_pill = true;
        cfg.auto_hide_fullscreen = false;
        cfg.dock_idle_opacity = 75;
        cfg.voice_snippets.push(config::Snippet {
            trigger: "sig".to_string(),
            replacement: "SECRET_SHOULD_NOT_APPEAR".to_string(),
            app_filter: String::new(),
        });
        cfg.custom_vocabulary.push("Tauri".to_string());

        let md = build_safe_diagnostics_markdown(&cfg, "2.6.0");
        assert!(md.contains("v2.6.0"));
        assert!(md.contains("push_to_talk"));
        assert!(md.contains("idle_opacity=`75%`"));
        assert!(md.contains("1 snippets, 1 vocabulary terms, 0 replacements"));
        assert!(!md.contains("SECRET_SHOULD_NOT_APPEAR"));
        assert!(!md.to_ascii_lowercase().contains("api_key"));
        assert!(!md.to_ascii_lowercase().contains("token"));
        assert!(!md.contains("C:\\"));
    }

    #[test]
    fn diagnostics_bundle_json_includes_fields_and_omits_secrets() {
        let mut cfg = AppConfig::default();
        cfg.hotkey_mode = "push_to_talk".to_string();
        cfg.local_whisper_enabled = true;
        cfg.local_whisper_port = 8199;
        cfg.dock_idle_opacity = 55;
        cfg.voice_snippets.push(config::Snippet {
            trigger: "secret trigger".to_string(),
            replacement: "DO_NOT_LEAK".to_string(),
            app_filter: String::new(),
        });

        let json_str = build_diagnostics_bundle_json(&cfg, "2.6.0", "windows", 4, true);
        let parsed: serde_json::Value = serde_json::from_str(&json_str).expect("valid json");
        assert_eq!(parsed["version"], "2.6.0");
        assert_eq!(parsed["os"], "windows");
        assert_eq!(parsed["hotkey_mode"], "push_to_talk");
        assert_eq!(parsed["local_whisper_enabled"], true);
        assert_eq!(parsed["local_whisper_port"], 8199);
        assert_eq!(parsed["dock_idle_opacity"], 55);
        assert_eq!(parsed["history_count"], 4);
        assert_eq!(parsed["undo_available"], true);
        let lower = json_str.to_ascii_lowercase();
        assert!(!lower.contains("api_key"));
        assert!(!lower.contains("token"));
        assert!(!lower.contains("do_not_leak"));
        assert!(!lower.contains("secret trigger"));
    }

    #[test]
    fn format_diagnostics_summary_is_secret_free_and_complete() {
        let summary = format_diagnostics_summary("3.7.0", "windows", "USB Mic", true, 5, 2);
        assert!(summary.contains("Flowing Pen v3.7.0 (windows)"));
        assert!(summary.contains("Mic: USB Mic"));
        assert!(summary.contains("Hotkeys: Paused"));
        assert!(summary.contains("Snippets: 5 | Ignored apps: 2"));
        let lower = summary.to_ascii_lowercase();
        assert!(!lower.contains("api_key"));
        assert!(!lower.contains("token"));
        assert!(!lower.contains("secret"));
        assert!(!lower.contains("password"));

        let default_mic = format_diagnostics_summary("3.7.0", "windows", "  ", false, 0, 0);
        assert!(default_mic.contains("Mic: System Default"));
        assert!(default_mic.contains("Hotkeys: Active"));
    }

    #[test]
    fn format_diagnostics_filename_uses_expected_json_pattern() {
        let name = format_diagnostics_filename(1_700_000_000);
        assert_eq!(name, "diagnostics-1700000000.json");
        assert!(name.starts_with("diagnostics-"));
        assert!(name.ends_with(".json"));
        assert!(!name.contains([':', '/', '\\', '*', '?', '"', '<', '>', '|']));
    }

    #[test]
    fn append_scratchpad_text_handles_empty_newlines_and_blanks() {
        assert_eq!(append_scratchpad_text("", "  first line  "), "first line");
        assert_eq!(append_scratchpad_text("first line", "   "), "first line");
        assert_eq!(
            append_scratchpad_text("first line", "second line"),
            "first line\nsecond line"
        );
        assert_eq!(
            append_scratchpad_text("first line\n", "second line"),
            "first line\nsecond line"
        );
    }

    #[test]
    fn scratchpad_mode_toggle_and_routing_rules() {
        let flag = AtomicBool::new(false);
        assert!(!should_route_to_scratchpad(flag.load(Ordering::SeqCst), false));
        assert!(apply_dictate_to_scratchpad(&flag, true));
        assert!(should_route_to_scratchpad(flag.load(Ordering::SeqCst), false));
        assert!(!should_route_to_scratchpad(flag.load(Ordering::SeqCst), true));
        assert!(!apply_dictate_to_scratchpad(&flag, false));
        assert!(!should_route_to_scratchpad(flag.load(Ordering::SeqCst), false));
    }

    #[test]
    fn restore_scratchpad_snapshot_restores_once_and_clears_slot() {
        let mut current = String::new();
        let mut snap = Some("saved note paragraph".to_string());
        assert_eq!(
            restore_scratchpad_snapshot(&mut current, &mut snap),
            Some("saved note paragraph".to_string())
        );
        assert_eq!(current, "saved note paragraph");
        assert!(snap.is_none());
        assert_eq!(restore_scratchpad_snapshot(&mut current, &mut snap), None);
    }

    #[test]
    fn compute_avg_wpm_handles_zero_and_normal_rates() {
        assert_eq!(compute_avg_wpm(0, 60_000), 0);
        assert_eq!(compute_avg_wpm(100, 0), 0);
        assert_eq!(compute_avg_wpm(150, 60_000), 150);
        assert_eq!(compute_avg_wpm(30, 15_000), 120);
    }

    #[test]
    fn reset_session_metrics_zeroes_counters_only() {
        let dictations = std::sync::atomic::AtomicU64::new(7);
        let words = std::sync::atomic::AtomicU64::new(142);
        let recording_ms = std::sync::atomic::AtomicU64::new(58_000);
        let zeroed = reset_session_metrics(&dictations, &words, &recording_ms);
        assert_eq!(
            zeroed,
            SessionStats {
                dictations: 0,
                words: 0,
                recording_ms: 0,
                avg_wpm: 0,
            }
        );
        assert_eq!(dictations.load(Ordering::SeqCst), 0);
        assert_eq!(words.load(Ordering::SeqCst), 0);
        assert_eq!(recording_ms.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn clear_recent_dictations_preserves_pinned_entries() {
        let mut entries = VecDeque::new();
        entries.push_back(RecentDictation {
            id: 1,
            text: "pinned".to_string(),
            engine: "local".to_string(),
            smart_mode: "general".to_string(),
            timestamp_ms: 1,
            pinned: true,
        });
        entries.push_back(RecentDictation {
            id: 2,
            text: "ephemeral".to_string(),
            engine: "local".to_string(),
            smart_mode: "general".to_string(),
            timestamp_ms: 2,
            pinned: false,
        });

        retain_pinned_or_clear(&mut entries, false);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, 1);

        retain_pinned_or_clear(&mut entries, true);
        assert!(entries.is_empty());
    }

    #[test]
    fn format_pinned_dictations_joins_only_pinned_entries() {
        let mut entries = VecDeque::new();
        assert_eq!(format_pinned_dictations(&entries), None);

        entries.push_back(RecentDictation {
            id: 1,
            text: "first pinned".to_string(),
            engine: "local".to_string(),
            smart_mode: "general".to_string(),
            timestamp_ms: 1,
            pinned: true,
        });
        entries.push_back(RecentDictation {
            id: 2,
            text: "not pinned".to_string(),
            engine: "local".to_string(),
            smart_mode: "general".to_string(),
            timestamp_ms: 2,
            pinned: false,
        });
        entries.push_back(RecentDictation {
            id: 3,
            text: "second pinned".to_string(),
            engine: "local".to_string(),
            smart_mode: "general".to_string(),
            timestamp_ms: 3,
            pinned: true,
        });

        assert_eq!(
            format_pinned_dictations(&entries),
            Some(("first pinned\n\nsecond pinned".to_string(), 2))
        );
    }

    #[test]
    fn format_pinned_plain_text_joins_pinned_only() {
        assert_eq!(format_pinned_plain_text(&[]), "");
        let entries = vec![
            RecentDictation {
                id: 1,
                text: "alpha".to_string(),
                engine: "Local Whisper".to_string(),
                smart_mode: "General".to_string(),
                timestamp_ms: 1,
                pinned: false,
            },
            RecentDictation {
                id: 2,
                text: "beta".to_string(),
                engine: "Local Whisper".to_string(),
                smart_mode: "General".to_string(),
                timestamp_ms: 2,
                pinned: true,
            },
            RecentDictation {
                id: 3,
                text: "gamma".to_string(),
                engine: "Groq".to_string(),
                smart_mode: "Chat".to_string(),
                timestamp_ms: 3,
                pinned: true,
            },
        ];
        assert_eq!(format_pinned_plain_text(&entries), "beta\n\ngamma");
    }

    #[test]
    fn format_history_export_handles_empty_markdown_and_plain_text() {
        let mut entries = VecDeque::new();
        assert_eq!(format_history_export(&entries, true), "");
        assert_eq!(format_history_export(&entries, false), "");

        entries.push_back(RecentDictation {
            id: 1,
            text: "Shipped v2.6.0".to_string(),
            engine: "local".to_string(),
            smart_mode: "code_terminal".to_string(),
            timestamp_ms: 1,
            pinned: true,
        });
        entries.push_back(RecentDictation {
            id: 2,
            text: "Hello team".to_string(),
            engine: "groq".to_string(),
            smart_mode: "chat".to_string(),
            timestamp_ms: 2,
            pinned: false,
        });

        let md = format_history_export(&entries, true);
        assert!(md.starts_with("## Flowing Pen — Recent Dictations"));
        assert!(md.contains("### 1. [Pinned] code_terminal · local"));
        assert!(md.contains("Shipped v2.6.0"));
        assert!(md.contains("### 2. chat · groq"));
        assert!(md.contains("\n\n---\n\n"));

        let txt = format_history_export(&entries, false);
        assert!(txt.contains("[PINNED] [code_terminal | local]\nShipped v2.6.0"));
        assert!(txt.contains("[chat | groq]\nHello team"));
        assert!(!txt.contains("## "));
    }

    #[test]
    fn clear_unpinned_history_retains_pinned_and_restores_snapshot() {
        let mut entries = VecDeque::new();
        entries.push_back(RecentDictation {
            id: 1,
            text: "keep me".to_string(),
            engine: "Local Whisper".to_string(),
            smart_mode: "General".to_string(),
            timestamp_ms: 10,
            pinned: true,
        });
        entries.push_back(RecentDictation {
            id: 2,
            text: "clear me".to_string(),
            engine: "Local Whisper".to_string(),
            smart_mode: "General".to_string(),
            timestamp_ms: 20,
            pinned: false,
        });
        let mut snap = None;

        assert!(snapshot_and_clear_unpinned(&mut entries, &mut snap));
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, 1);
        assert!(snap.is_some());

        // No-op clear when only pinned items remain must preserve existing snapshot.
        assert!(!snapshot_and_clear_unpinned(&mut entries, &mut snap));
        assert!(snap.is_some());

        assert!(restore_history_snapshot(&mut entries, &mut snap));
        assert_eq!(entries.len(), 2);
        assert!(snap.is_none());
        assert!(!restore_history_snapshot(&mut entries, &mut snap));
    }

    #[test]
    fn format_history_markdown_renders_entries_and_empty() {
        assert_eq!(format_history_markdown(&[]), "");
        let entries = vec![
            RecentDictation {
                id: 1,
                text: "ship release notes".to_string(),
                engine: "Local Whisper".to_string(),
                smart_mode: "CodeTerminal".to_string(),
                timestamp_ms: 1_700_000_000_000,
                pinned: true,
            },
            RecentDictation {
                id: 2,
                text: "line one\nline two".to_string(),
                engine: "Groq".to_string(),
                smart_mode: "General".to_string(),
                timestamp_ms: 1_700_000_005_000,
                pinned: false,
            },
        ];
        let md = format_history_markdown(&entries);
        assert!(md.starts_with("## Flowing Pen — Recent Dictations"));
        assert!(md.contains("[Pinned]"));
        assert!(md.contains("CodeTerminal"));
        assert!(md.contains("Local Whisper"));
        assert!(md.contains("1700000000000"));
        assert!(md.contains("ship release notes"));
        assert!(md.contains("line one\n  > line two"));
        assert_eq!(format_history_filename_utc(0), "history-19700101-000000.md");
        assert_eq!(
            format_history_filename_utc(1_700_000_000),
            "history-20231114-221320.md"
        );
    }

    #[test]
    fn format_autostart_run_value_quotes_paths_with_spaces() {
        assert_eq!(
            format_autostart_run_value(r"C:\Program Files\Flowing Pen\flowing-pen.exe"),
            r#""C:\Program Files\Flowing Pen\flowing-pen.exe" --autostart"#
        );
        assert_eq!(
            format_autostart_run_value(r#""C:\Apps\Flowing Pen\flowing-pen.exe""#),
            r#""C:\Apps\Flowing Pen\flowing-pen.exe" --autostart"#
        );
    }

    #[test]
    fn autostart_flag_controls_silent_tray_boot() {
        assert!(!should_start_hidden_from_args(["flowing-pen.exe"]));
        assert!(should_start_hidden_from_args([
            "flowing-pen.exe",
            "--autostart",
        ]));
        assert!(!should_start_hidden_from_args([
            "flowing-pen.exe",
            "--other",
        ]));
    }

    #[test]
    fn is_newer_version_compares_semver_safely() {
        assert!(is_newer_version("1.3.0", "1.3.1"));
        assert!(is_newer_version("1.3.0", "v1.4.0"));
        assert!(is_newer_version("v1.3.0", "V2.0.0"));
        assert!(!is_newer_version("1.3.0", "1.3.0"));
        assert!(!is_newer_version("1.3.0", "v1.3.0"));
        assert!(!is_newer_version("1.4.0", "1.3.9"));
        assert!(!is_newer_version("1.3.0", "invalid"));
        assert!(!is_newer_version("1.3.0", "1.3"));
        assert!(!is_newer_version("", "1.4.0"));
        assert!(!is_newer_version("1.10.0", "1.10.0"));
        assert!(is_newer_version("1.10.0", "1.11.0"));
        assert!(is_newer_version("v1.9.0", "1.10.0"));
    }
}
