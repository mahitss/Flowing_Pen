import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type PipelineState = "Idle" | "Recording" | "Processing";
export type ApiKeySlot = "stt_api_key" | "llm_api_key";
export type SttLanguage = "en" | "auto" | "hi";
export type HinglishMode = "off" | "preserve" | "translate_en" | "multilingual_preserve";
export type OutputTemplate = "plain" | "bullets" | "commit_message" | "pr_summary";
export type RecordingMode = "toggle" | "hold";
export type HotkeyMode = "toggle" | "push_to_talk";
export type AppContextCategory = "CodeTerminal" | "Chat" | "EmailPro" | "General";

export interface DiagnosticsSnapshot {
  version: string;
  os?: string;
  input_device?: string;
  hotkey?: string;
  edit_mode_hotkey?: string;
  whisper_binary_installed: boolean;
  whisper_model_installed: boolean;
  whisper_running: boolean;
  active_model: string;
  smart_modes_enabled: boolean;
  autostart_enabled: boolean;
  custom_rule_count?: number;
  replacement_rule_count?: number;
  total_dictations?: number;
  total_words?: number;
  last_metrics: LastDictationMetrics | null;
}

export interface DiagnosticsSummary {
  version: string;
  config_path: string;
  log_path: string;
  recent_logs: string;
}

export interface ReplacementRule {
  from: string;
  to: string;
}

export interface VoiceCommandRule {
  phrase: string;
  replacement: string;
}

export interface VoiceSnippet {
  trigger: string;
  replacement: string;
  app_filter?: string;
}

export interface VoiceMacro {
  trigger: string;
  expansion: string;
}

export interface ProjectDictionary {
  name: string;
  window_title_match: string | null;
  terms: string[];
}

export type PasteMode = "ctrl_v" | "shift_insert" | "copy_only";
export type LocalWhisperModel = "tiny.en" | "base.en" | "small.en" | "base" | "small";

export interface LocalWhisperModelInfo {
  id: LocalWhisperModel;
  filename: string;
  installed: boolean;
}

export interface LocalWhisperStatus {
  binary_installed: boolean;
  model_installed: boolean;
  running: boolean;
  model: string;
  port: number;
  endpoint_url: string;
  install_dir: string;
  models: LocalWhisperModelInfo[];
}

export interface LocalWhisperProgress {
  model: string;
  downloaded_bytes: number;
  total_bytes: number;
  percent: number;
}

export interface DownloadProgress {
  kind: "binary" | "model";
  id: string;
  downloaded_bytes: number;
  total_bytes: number | null;
  percent: number | null;
}

export interface CustomAppRule {
  process_name: string;
  category: "code_terminal" | "chat" | "email_pro" | "general";
}

export interface AppRule {
  exe_name: string;
  no_trailing_period: boolean;
  force_lowercase: boolean;
  skip_llm_cleanup: boolean;
  style_hint: string | null;
  paste_mode: PasteMode;
}

export interface RecentDictation {
  id: number;
  text: string;
  engine: string;
  smart_mode: string;
  timestamp_ms: number;
  pinned?: boolean;
}

export interface LastAppContext {
  app_name: string;
  window_title: string;
  filter_hint: string;
}

export interface DictationStats {
  total_dictations: number;
  total_words: number;
  last_dictation_date: string | null;
  streak_days: number;
}

export interface SessionStats {
  dictations: number;
  words: number;
  recording_ms: number;
  avg_wpm: number;
}

export interface LastDictationMetrics {
  audio_ms?: number;
  stt_ms: number;
  llm_ms: number;
  total_ms: number;
  route: string;
  engine?: string;
  smart_mode?: string;
  diff_guard_triggered: boolean;
  paste_mode: string;
}

export interface UpdateCheckResult {
  current_version: string;
  latest_version: string;
  update_available: boolean;
  release_url: string;
}

export const DEFAULT_SMART_APP_LIST = [
  "WindowsTerminal.exe",
  "cmd.exe",
  "powershell.exe",
  "pwsh.exe",
  "Code.exe",
  "Cursor.exe",
  "Antigravity.exe",
] as const;

export interface AppConfig {
  stt_base_url: string;
  stt_model: string;
  llm_base_url: string;
  llm_model: string;
  hotkey: string;
  edit_mode_hotkey: string;
  stt_language: SttLanguage;
  hinglish_mode: HinglishMode;
  output_template: OutputTemplate;
  recording_mode: RecordingMode;
  hotkey_mode: HotkeyMode;
  fast_path_short_phrases: boolean;
  sound_cues_enabled: boolean;
  duck_audio_while_recording: boolean;
  dock_pill_enabled: boolean;
  always_show_dock_pill: boolean;
  auto_hide_fullscreen: boolean;
  pause_hotkeys_in_fullscreen: boolean;
  dock_idle_opacity: number;
  toggle_dock_hotkey: string;
  pause_hotkey: string;
  undo_hotkey: string;
  copy_last_hotkey: string;
  retranscribe_hotkey: string;
  scratchpad_hotkey: string;
  dock_pill_x: number | null;
  dock_pill_y: number | null;
  input_device_name: string | null;
  custom_vocabulary: string[];
  project_dictionaries: ProjectDictionary[];
  active_project_dictionary: string | null;
  voice_snippets: VoiceSnippet[];
  custom_replacements: ReplacementRule[];
  voice_macros: VoiceMacro[];
  clipboard_context_enabled: boolean;
  auto_capture_selection: boolean;
  auto_stop_silence_enabled: boolean;
  auto_stop_silence_ms: number;
  local_whisper_enabled: boolean;
  local_whisper_auto_start: boolean;
  local_whisper_model: LocalWhisperModel;
  local_whisper_port: number;
  smart_modes_enabled: boolean;
  smart_app_formatting: boolean;
  remove_filler_words: boolean;
  ensure_trailing_period: boolean;
  auto_capitalize_first: boolean;
  enable_voice_commands: boolean;
  custom_voice_commands: VoiceCommandRule[];
  custom_filler_words: string[];
  smart_app_list: string[];
  preserve_raw_apps: string[];
  scratchpad_apps: string[];
  ignored_apps: string[];
  custom_app_rules: CustomAppRule[];
  app_rules: AppRule[];
  cleanup_prompt: string;
  max_record_seconds: number;
}

export const PIPELINE_STATE_EVENT = "pipeline-state-changed";
export const PIPELINE_ERROR_EVENT = "pipeline-error";
export const PIPELINE_WARNING_EVENT = "pipeline-warning";
export const PIPELINE_CONTEXT_EVENT = "pipeline-context";
export const PIPELINE_SUCCESS_EVENT = "pipeline-success";
export const AUDIO_LEVEL_EVENT = "audio-level";
export const HISTORY_UPDATED_EVENT = "history-updated";
export const DICTATION_METRICS_EVENT = "dictation-metrics";
export const LOCAL_WHISPER_PROGRESS_EVENT = "local-whisper-progress";
export const LOCAL_WHISPER_DOWNLOAD_PROGRESS_EVENT = "local-whisper-download-progress";
export const HOTKEYS_PAUSED_EVENT = "hotkeys-paused-changed";
export const SCRATCHPAD_MODE_EVENT = "scratchpad-mode-changed";
export const SCRATCHPAD_UPDATED_EVENT = "scratchpad-updated";
export const CONFIG_UPDATED_EVENT = "config-updated";

export interface AudioLevelPayload {
  level: number;
}

export interface MicLevelTestResult {
  peak: number;
  rms: number;
  samples: number;
}

export const GROQ_PRESET = {
  stt_base_url: "https://api.groq.com/openai/v1",
  stt_model: "whisper-large-v3-turbo",
  llm_base_url: "https://api.groq.com/openai/v1",
  llm_model: "llama-3.1-8b-instant",
} as const;

export const OLLAMA_PRESET = {
  base_url: "http://localhost:11434/v1",
  llm_model: "llama3.2",
} as const;

export const LOCAL_WHISPER_PRESET = {
  stt_base_url: "http://127.0.0.1:8080/v1",
  stt_model: "whisper-1",
} as const;

export const DEFAULT_CONFIG: AppConfig = {
  stt_base_url: GROQ_PRESET.stt_base_url,
  stt_model: GROQ_PRESET.stt_model,
  llm_base_url: GROQ_PRESET.llm_base_url,
  llm_model: GROQ_PRESET.llm_model,
  hotkey: "Ctrl+Shift+Space",
  edit_mode_hotkey: "Ctrl+Shift+E",
  stt_language: "en",
  hinglish_mode: "off",
  output_template: "plain",
  recording_mode: "toggle",
  hotkey_mode: "toggle",
  fast_path_short_phrases: true,
  sound_cues_enabled: true,
  duck_audio_while_recording: false,
  dock_pill_enabled: false,
  always_show_dock_pill: true,
  auto_hide_fullscreen: true,
  pause_hotkeys_in_fullscreen: false,
  dock_idle_opacity: 65,
  toggle_dock_hotkey: "",
  pause_hotkey: "",
  undo_hotkey: "",
  copy_last_hotkey: "",
  retranscribe_hotkey: "",
  scratchpad_hotkey: "",
  dock_pill_x: null,
  dock_pill_y: null,
  input_device_name: null,
  custom_vocabulary: [],
  project_dictionaries: [],
  active_project_dictionary: null,
  voice_snippets: [],
  custom_replacements: [],
  voice_macros: [],
  clipboard_context_enabled: false,
  auto_capture_selection: true,
  auto_stop_silence_enabled: false,
  auto_stop_silence_ms: 1800,
  local_whisper_enabled: false,
  local_whisper_auto_start: true,
  local_whisper_model: "base.en",
  local_whisper_port: 8178,
  smart_modes_enabled: true,
  smart_app_formatting: true,
  remove_filler_words: true,
  ensure_trailing_period: false,
  auto_capitalize_first: false,
  enable_voice_commands: false,
  custom_voice_commands: [],
  custom_filler_words: [],
  smart_app_list: [...DEFAULT_SMART_APP_LIST],
  preserve_raw_apps: [],
  scratchpad_apps: [],
  ignored_apps: [],
  custom_app_rules: [],
  app_rules: [],
  cleanup_prompt:
    "Clean up the transcribed speech. Remove filler words (um, uh, like, you know), fix grammar, spelling, and punctuation, and preserve the speaker's original meaning and tone. Return only the cleaned text with no extra commentary.",
  max_record_seconds: 120,
};

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

/**
 * Mirrors Rust `config::validate_endpoint_url`:
 * - `https://` allowed for any host
 * - `http://` allowed ONLY for loopback (`localhost`, `127.0.0.1`, `::1`)
 */
export function validateEndpointUrl(raw: string): string | null {
  const trimmed = raw.trim();
  if (!trimmed) {
    return "Endpoint URL is required.";
  }

  let parsed: URL;
  try {
    parsed = new URL(trimmed);
  } catch {
    return "Enter a valid URL (e.g., https://api.groq.com/openai/v1).";
  }

  const host = parsed.hostname.toLowerCase();
  const isLoopback = host === "localhost" || host === "127.0.0.1" || host === "::1" || host === "[::1]";

  if (parsed.protocol === "https:") {
    return null;
  }
  if (parsed.protocol === "http:" && isLoopback) {
    return null;
  }
  if (parsed.protocol === "http:") {
    return "Plain http:// is only allowed for loopback hosts (localhost, 127.0.0.1, ::1). Use https:// for remote endpoints.";
  }
  return `Unsupported scheme "${parsed.protocol}". Use https:// (or http:// for loopback).`;
}

export function formatIpcError(err: unknown): string {
  if (err instanceof Error) {
    return err.message;
  }
  if (typeof err === "string") {
    return err;
  }
  return "Unexpected IPC error.";
}

export async function getConfig(): Promise<AppConfig> {
  return invoke<AppConfig>("get_config");
}

export async function updateConfig(newConfig: AppConfig): Promise<AppConfig> {
  return invoke<AppConfig>("update_config", { newConfig });
}

export async function exportNonSecretConfig(): Promise<string> {
  return invoke<string>("export_non_secret_config");
}

export async function importNonSecretConfig(json: string): Promise<AppConfig> {
  return invoke<AppConfig>("import_non_secret_config", { json });
}

export async function exportSafeSettings(): Promise<string> {
  return invoke<string>("export_safe_settings");
}

export async function importSafeSettings(json: string): Promise<AppConfig> {
  return invoke<AppConfig>("import_safe_settings", { json });
}

export async function exportSnippetsJson(): Promise<number> {
  return invoke<number>("export_snippets_json");
}

export async function importSnippetsJson(json: string): Promise<number> {
  return invoke<number>("import_snippets_json", { json });
}

export async function previewProsePolish(text: string): Promise<string> {
  return invoke<string>("preview_prose_polish", { text });
}

export async function exportVoiceCommandsJson(): Promise<string> {
  return invoke<string>("export_voice_commands_json");
}

export async function importVoiceCommandsJson(
  raw: string,
): Promise<VoiceCommandRule[]> {
  return invoke<VoiceCommandRule[]>("import_voice_commands_json", { raw });
}

export async function undoLastDictation(): Promise<string> {
  return invoke<string>("undo_last_dictation");
}

export async function saveApiKey(slot: ApiKeySlot, key: string): Promise<void> {
  return invoke<void>("save_api_key", { slot, key });
}

export async function deleteApiKey(slot: ApiKeySlot): Promise<void> {
  return invoke<void>("delete_api_key", { slot });
}

export async function hasApiKey(slot: ApiKeySlot): Promise<boolean> {
  return invoke<boolean>("has_api_key", { slot });
}

export async function getPipelineState(): Promise<PipelineState> {
  return invoke<PipelineState>("get_pipeline_state");
}

export async function getHistory(): Promise<string[]> {
  return invoke<string[]>("get_history");
}

export async function clearHistory(): Promise<void> {
  return invoke<void>("clear_history");
}

export async function copyHistoryItem(index: number): Promise<void> {
  return invoke<void>("copy_history_item", { index });
}

export async function getRecentDictations(): Promise<RecentDictation[]> {
  return invoke<RecentDictation[]>("get_recent_dictations");
}

export async function clearRecentDictations(force = false): Promise<void> {
  return invoke<void>("clear_recent_dictations", { force });
}

export async function clearUnpinnedHistory(): Promise<RecentDictation[]> {
  return invoke<RecentDictation[]>("clear_unpinned_history");
}

export async function undoClearHistory(): Promise<RecentDictation[]> {
  return invoke<RecentDictation[]>("undo_clear_history");
}

export async function repasteLastDictation(): Promise<void> {
  return invoke<void>("repaste_last_dictation");
}

export async function togglePinRecentDictation(
  id: number,
): Promise<RecentDictation[]> {
  return invoke<RecentDictation[]>("toggle_pin_recent_dictation", { id });
}

export async function copyPinnedDictations(): Promise<number> {
  return invoke<number>("copy_pinned_dictations");
}

export async function copyHistoryExport(format: "md" | "txt"): Promise<number> {
  return invoke<number>("copy_history_export", { format });
}

export async function exportHistoryMarkdown(): Promise<string> {
  return invoke<string>("export_history_markdown");
}

export async function playSoundCuePreview(
  kind: "start" | "stop" | "cancel" | "success",
): Promise<void> {
  return invoke<void>("play_sound_cue_preview", { kind });
}

export async function getHotkeyHealth(): Promise<string[]> {
  return invoke<string[]>("get_hotkey_health");
}

export async function getStats(): Promise<DictationStats> {
  return invoke<DictationStats>("get_stats");
}

export async function getSessionStats(): Promise<SessionStats> {
  return invoke<SessionStats>("get_session_stats");
}

export async function resetSessionStats(): Promise<SessionStats> {
  return invoke<SessionStats>("reset_session_stats");
}

export interface ConfigBackupStatus {
  count: number;
  latest_modified_unix_secs: number | null;
}

export interface BackupFileInfo {
  name: string;
  size_bytes: number;
  modified_epoch_secs: number;
}

export async function restorePreviousConfigBackup(): Promise<AppConfig> {
  return invoke<AppConfig>("restore_previous_config_backup");
}

export async function restoreConfigBackup(slotName: string): Promise<AppConfig> {
  return invoke<AppConfig>("restore_config_backup", { slotName });
}

export async function getConfigBackupStatus(): Promise<ConfigBackupStatus> {
  return invoke<ConfigBackupStatus>("get_config_backup_status");
}

export async function getConfigBackupsInfo(): Promise<BackupFileInfo[]> {
  return invoke<BackupFileInfo[]>("get_config_backups_info");
}

export async function resetStats(): Promise<DictationStats> {
  return invoke<DictationStats>("reset_stats");
}

export async function transcribeAudioFile(path: string): Promise<string> {
  return invoke<string>("transcribe_audio_file", { path });
}

export async function transcribeAudioBytes(
  filename: string,
  bytes: number[],
): Promise<string> {
  return invoke<string>("transcribe_audio_bytes", { filename, bytes });
}

export async function hasLastAudio(): Promise<boolean> {
  return invoke<boolean>("has_last_audio");
}

export async function retranscribeLastAudio(): Promise<string> {
  return invoke<string>("retranscribe_last_audio");
}

export async function copyTextToClipboard(text: string): Promise<void> {
  return invoke<void>("copy_text_to_clipboard", { text });
}

export async function getLastDictationMetrics(): Promise<LastDictationMetrics | null> {
  return invoke<LastDictationMetrics | null>("get_last_dictation_metrics");
}

export async function checkForUpdates(): Promise<UpdateCheckResult> {
  return invoke<UpdateCheckResult>("check_for_updates");
}

export async function getLocalWhisperStatus(): Promise<LocalWhisperStatus> {
  return invoke<LocalWhisperStatus>("get_local_whisper_status");
}

export async function installLocalWhisperServer(
  force = false,
): Promise<LocalWhisperStatus> {
  return invoke<LocalWhisperStatus>("install_local_whisper_server", { force });
}

export async function downloadLocalWhisperModel(
  model: LocalWhisperModel,
): Promise<LocalWhisperStatus> {
  return invoke<LocalWhisperStatus>("download_local_whisper_model", { model });
}

export async function startLocalWhisper(): Promise<LocalWhisperStatus> {
  return invoke<LocalWhisperStatus>("start_local_whisper");
}

export async function stopLocalWhisper(): Promise<LocalWhisperStatus> {
  return invoke<LocalWhisperStatus>("stop_local_whisper");
}

export async function onLocalWhisperProgress(
  handler: (progress: LocalWhisperProgress) => void,
): Promise<UnlistenFn> {
  return listen<LocalWhisperProgress>(LOCAL_WHISPER_PROGRESS_EVENT, (event) => {
    handler(event.payload);
  });
}

export async function onLocalWhisperDownloadProgress(
  handler: (progress: DownloadProgress) => void,
): Promise<UnlistenFn> {
  return listen<DownloadProgress>(
    LOCAL_WHISPER_DOWNLOAD_PROGRESS_EVENT,
    (event) => {
      handler(event.payload);
    },
  );
}

export async function onDictationMetrics(
  handler: (metrics: LastDictationMetrics) => void,
): Promise<UnlistenFn> {
  return listen<LastDictationMetrics>(DICTATION_METRICS_EVENT, (event) => {
    handler(event.payload);
  });
}

export async function getDiagnosticsSummary(): Promise<DiagnosticsSummary> {
  return invoke<DiagnosticsSummary>("get_diagnostics_summary");
}

export async function getDiagnosticsSummaryText(): Promise<string> {
  return invoke<string>("get_diagnostics_summary_text");
}

export async function getDiagnosticsSnapshot(): Promise<DiagnosticsSnapshot> {
  return invoke<DiagnosticsSnapshot>("get_diagnostics_snapshot");
}

export async function getLaunchOnStartup(): Promise<boolean> {
  return invoke<boolean>("get_launch_on_startup");
}

export async function setLaunchOnStartup(enabled: boolean): Promise<void> {
  return invoke<void>("set_launch_on_startup", { enabled });
}

export async function getAutostartStatus(): Promise<boolean> {
  return invoke<boolean>("get_autostart_status");
}

export async function setAutostartStatus(enabled: boolean): Promise<boolean> {
  return invoke<boolean>("set_autostart_status", { enabled });
}

export async function listInputDevices(): Promise<string[]> {
  return invoke<string[]>("list_input_devices");
}

export async function testMicrophoneLevel(
  durationMs?: number,
): Promise<MicLevelTestResult> {
  return invoke<MicLevelTestResult>("test_microphone_level", {
    durationMs: durationMs ?? null,
  });
}

export async function setDockPillVisible(visible: boolean): Promise<void> {
  return invoke<void>("set_dock_pill_visible", { visible });
}

export async function getDockPosition(): Promise<[number, number] | null> {
  return invoke<[number, number] | null>("get_dock_position");
}

export async function moveDockWindow(x: number, y: number): Promise<void> {
  return invoke<void>("move_dock_window", { x, y });
}

export async function setDockPosition(x: number, y: number): Promise<void> {
  return invoke<void>("set_dock_position", { x, y });
}

export async function resetDockPosition(): Promise<void> {
  return invoke<void>("reset_dock_position");
}

export async function resetDockVisuals(): Promise<AppConfig> {
  return invoke<AppConfig>("reset_dock_visuals");
}

export async function copyDiagnosticsSummary(): Promise<string> {
  return invoke<string>("copy_diagnostics_summary");
}

export async function getLastAppContext(): Promise<LastAppContext> {
  return invoke<LastAppContext>("get_last_app_context");
}

export async function exportDiagnosticsSummary(): Promise<string> {
  return invoke<string>("export_diagnostics_summary");
}

export async function saveDiagnosticsBundleToFile(): Promise<string> {
  return invoke<string>("save_diagnostics_bundle_to_file");
}

export async function getDictateToScratchpad(): Promise<boolean> {
  return invoke<boolean>("get_dictate_to_scratchpad");
}

export async function setDictateToScratchpad(enabled: boolean): Promise<boolean> {
  return invoke<boolean>("set_dictate_to_scratchpad", { enabled });
}

export async function onScratchpadModeChanged(
  handler: (enabled: boolean) => void,
): Promise<UnlistenFn> {
  return listen<boolean>(SCRATCHPAD_MODE_EVENT, (event) => {
    handler(Boolean(event.payload));
  });
}

export async function onScratchpadUpdated(
  handler: (text: string) => void,
): Promise<UnlistenFn> {
  return listen<string>(SCRATCHPAD_UPDATED_EVENT, (event) => {
    handler(typeof event.payload === "string" ? event.payload : "");
  });
}

export async function getScratchpad(): Promise<string> {
  return invoke<string>("get_scratchpad");
}

export async function setScratchpad(text: string): Promise<string> {
  return invoke<string>("set_scratchpad", { text });
}

export async function appendToScratchpad(text: string): Promise<string> {
  return invoke<string>("append_to_scratchpad", { text });
}

export async function copyScratchpad(): Promise<number> {
  return invoke<number>("copy_scratchpad");
}

export async function clearScratchpad(): Promise<void> {
  return invoke<void>("clear_scratchpad");
}

export async function copyAndClearScratchpad(): Promise<number> {
  return invoke<number>("copy_and_clear_scratchpad");
}

export async function restoreClearedScratchpad(): Promise<string> {
  return invoke<string>("restore_cleared_scratchpad");
}

export async function showDockContextMenu(): Promise<void> {
  return invoke<void>("show_dock_context_menu");
}

export async function toggleRecording(): Promise<void> {
  return invoke<void>("toggle_recording");
}

export async function toggleDictationFromUi(): Promise<void> {
  return invoke<void>("toggle_dictation_from_ui");
}

export async function onConfigUpdated(
  handler: (config: AppConfig) => void,
): Promise<UnlistenFn> {
  return listen<AppConfig>(CONFIG_UPDATED_EVENT, (event) => {
    handler(event.payload);
  });
}

export async function cancelRecording(): Promise<void> {
  return invoke<void>("cancel_recording");
}

export async function getHotkeysPaused(): Promise<boolean> {
  return invoke<boolean>("get_hotkeys_paused");
}

export async function setHotkeysPaused(paused: boolean): Promise<boolean> {
  return invoke<boolean>("set_hotkeys_paused", { paused });
}

export async function onHotkeysPausedChanged(
  handler: (paused: boolean) => void,
): Promise<UnlistenFn> {
  return listen<boolean>(HOTKEYS_PAUSED_EVENT, (event) => {
    handler(Boolean(event.payload));
  });
}

export async function openSettings(): Promise<void> {
  return invoke<void>("open_settings");
}

export async function openConfigFolder(): Promise<void> {
  return invoke<void>("open_config_folder");
}

export async function getConfigDirPath(): Promise<string> {
  return invoke<string>("get_config_dir_path");
}

export async function startRecording(): Promise<void> {
  return invoke<void>("start_recording");
}

export async function stopAndProcess(selectedText?: string | null): Promise<string> {
  return invoke<string>("stop_and_process", { selectedText: selectedText ?? null });
}

export async function onPipelineStateChanged(
  handler: (state: PipelineState) => void,
): Promise<UnlistenFn> {
  return listen<PipelineState>(PIPELINE_STATE_EVENT, (event) => {
    handler(event.payload);
  });
}

export async function onPipelineError(
  handler: (message: string) => void,
): Promise<UnlistenFn> {
  return listen<string>(PIPELINE_ERROR_EVENT, (event) => {
    handler(event.payload);
  });
}

export async function onPipelineWarning(
  handler: (message: string) => void,
): Promise<UnlistenFn> {
  return listen<string>(PIPELINE_WARNING_EVENT, (event) => {
    handler(event.payload);
  });
}

export async function onAudioLevel(
  handler: (level: number) => void,
): Promise<UnlistenFn> {
  return listen<AudioLevelPayload>(AUDIO_LEVEL_EVENT, (event) => {
    const raw = event.payload?.level;
    const clamped = Number.isFinite(raw) ? Math.min(1, Math.max(0, raw)) : 0;
    handler(clamped);
  });
}

export async function onHistoryUpdated(handler: () => void): Promise<UnlistenFn> {
  return listen<void>(HISTORY_UPDATED_EVENT, () => {
    handler();
  });
}

export async function onPipelineContext(
  handler: (category: AppContextCategory) => void,
): Promise<UnlistenFn> {
  return listen<AppContextCategory>(PIPELINE_CONTEXT_EVENT, (event) => {
    handler(event.payload);
  });
}

export async function onPipelineSuccess(
  handler: (label?: string) => void,
): Promise<UnlistenFn> {
  return listen<string | null>(PIPELINE_SUCCESS_EVENT, (event) => {
    handler(typeof event.payload === "string" && event.payload ? event.payload : "Pasted");
  });
}
