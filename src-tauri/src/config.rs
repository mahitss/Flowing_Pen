use anyhow::{bail, Context, Result};
use directories::BaseDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use url::{Host, Url};

pub const DEFAULT_STT_BASE_URL: &str = "https://api.groq.com/openai/v1";
pub const DEFAULT_STT_MODEL: &str = "whisper-large-v3-turbo";
pub const DEFAULT_LLM_BASE_URL: &str = "https://api.groq.com/openai/v1";
pub const DEFAULT_LLM_MODEL: &str = "llama-3.1-8b-instant";
pub const DEFAULT_HOTKEY: &str = "Ctrl+Shift+Space";
pub const DEFAULT_EDIT_MODE_HOTKEY: &str = "Ctrl+Shift+E";
pub const DEFAULT_STT_LANGUAGE: &str = "en";
pub const DEFAULT_RECORDING_MODE: &str = "toggle";
pub const DEFAULT_HOTKEY_MODE: &str = "toggle";
pub const DEFAULT_HINGLISH_MODE: &str = "off";
pub const DEFAULT_OUTPUT_TEMPLATE: &str = "plain";
pub const DEFAULT_MAX_RECORD_SECONDS: u64 = 120;
pub const DEFAULT_AUTO_STOP_SILENCE_MS: u64 = 1800;
pub const MIN_AUTO_STOP_SILENCE_MS: u64 = 800;
pub const MAX_AUTO_STOP_SILENCE_MS: u64 = 5000;
pub const DEFAULT_PASTE_MODE: &str = "ctrl_v";
pub const DEFAULT_DOCK_IDLE_OPACITY: u8 = 65;
pub const MIN_DOCK_IDLE_OPACITY: u8 = 30;
pub const MAX_DOCK_IDLE_OPACITY: u8 = 100;

fn default_dock_idle_opacity() -> u8 {
    DEFAULT_DOCK_IDLE_OPACITY
}

/// Clamps idle DockPill opacity percentage into `30..=100`.
pub fn clamp_dock_idle_opacity(opacity: u8) -> u8 {
    opacity.clamp(MIN_DOCK_IDLE_OPACITY, MAX_DOCK_IDLE_OPACITY)
}
pub const DEFAULT_LOCAL_WHISPER_MODEL: &str = "base.en";
pub const DEFAULT_LOCAL_WHISPER_PORT: u16 = 8178;
pub const DEFAULT_SMART_APP_LIST: &[&str] = &[
    "WindowsTerminal.exe",
    "cmd.exe",
    "powershell.exe",
    "pwsh.exe",
    "Code.exe",
    "Cursor.exe",
    "Antigravity.exe",
];

fn default_smart_app_list() -> Vec<String> {
    DEFAULT_SMART_APP_LIST
        .iter()
        .map(|s| (*s).to_string())
        .collect()
}

fn default_true() -> bool {
    true
}

fn default_paste_mode() -> String {
    DEFAULT_PASTE_MODE.to_string()
}

fn default_local_whisper_model() -> String {
    DEFAULT_LOCAL_WHISPER_MODEL.to_string()
}

fn default_local_whisper_port() -> u16 {
    DEFAULT_LOCAL_WHISPER_PORT
}

fn default_auto_stop_silence_ms() -> u64 {
    DEFAULT_AUTO_STOP_SILENCE_MS
}

/// Clamps the Toggle-mode silence auto-stop timeout into `800..=5000` ms.
pub fn clamp_auto_stop_silence_ms(ms: u64) -> u64 {
    ms.clamp(MIN_AUTO_STOP_SILENCE_MS, MAX_AUTO_STOP_SILENCE_MS)
}

fn default_stt_language() -> String {
    DEFAULT_STT_LANGUAGE.to_string()
}

fn default_recording_mode() -> String {
    DEFAULT_RECORDING_MODE.to_string()
}

fn default_hotkey_mode() -> String {
    DEFAULT_HOTKEY_MODE.to_string()
}

fn default_hinglish_mode() -> String {
    DEFAULT_HINGLISH_MODE.to_string()
}

fn default_output_template() -> String {
    DEFAULT_OUTPUT_TEMPLATE.to_string()
}
pub const MAX_ALLOWED_RECORD_SECONDS: u64 = 600;
pub const DEFAULT_CLEANUP_PROMPT: &str =
    "Clean up the transcribed speech. Remove filler words (um, uh, like, you know), fix grammar, spelling, and punctuation, and preserve the speaker's original meaning and tone. Return only the cleaned text with no extra commentary.";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReplacementRule {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VoiceCommandRule {
    pub phrase: String,
    pub replacement: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Snippet {
    pub trigger: String,
    pub replacement: String,
    #[serde(default)]
    pub app_filter: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VoiceMacro {
    pub trigger: String,
    pub expansion: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectDictionary {
    pub name: String,
    #[serde(default)]
    pub window_title_match: Option<String>,
    #[serde(default)]
    pub terms: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CustomAppRule {
    pub process_name: String,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppRule {
    pub exe_name: String,
    #[serde(default)]
    pub no_trailing_period: bool,
    #[serde(default)]
    pub force_lowercase: bool,
    #[serde(default)]
    pub skip_llm_cleanup: bool,
    #[serde(default)]
    pub style_hint: Option<String>,
    #[serde(default = "default_paste_mode")]
    pub paste_mode: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct AppConfig {
    pub stt_base_url: String,
    pub stt_model: String,
    pub llm_base_url: String,
    pub llm_model: String,
    pub hotkey: String,
    pub edit_mode_hotkey: String,
    #[serde(default = "default_stt_language")]
    pub stt_language: String,
    #[serde(default = "default_hinglish_mode")]
    pub hinglish_mode: String,
    #[serde(default = "default_output_template")]
    pub output_template: String,
    #[serde(default = "default_recording_mode")]
    pub recording_mode: String,
    #[serde(default = "default_hotkey_mode")]
    pub hotkey_mode: String,
    #[serde(default = "default_true")]
    pub fast_path_short_phrases: bool,
    #[serde(default = "default_true")]
    pub sound_cues_enabled: bool,
    #[serde(default)]
    pub duck_audio_while_recording: bool,
    #[serde(default)]
    pub dock_pill_enabled: bool,
    #[serde(default = "default_true")]
    pub always_show_dock_pill: bool,
    #[serde(default = "default_true")]
    pub auto_hide_fullscreen: bool,
    #[serde(default)]
    pub pause_hotkeys_in_fullscreen: bool,
    #[serde(default = "default_dock_idle_opacity")]
    pub dock_idle_opacity: u8,
    #[serde(default)]
    pub toggle_dock_hotkey: String,
    #[serde(default)]
    pub pause_hotkey: String,
    #[serde(default)]
    pub undo_hotkey: String,
    #[serde(default)]
    pub copy_last_hotkey: String,
    #[serde(default)]
    pub retranscribe_hotkey: String,
    #[serde(default)]
    pub scratchpad_hotkey: String,
    #[serde(default)]
    pub dock_pill_x: Option<i32>,
    #[serde(default)]
    pub dock_pill_y: Option<i32>,
    #[serde(default)]
    pub input_device_name: Option<String>,
    pub custom_vocabulary: Vec<String>,
    #[serde(default)]
    pub project_dictionaries: Vec<ProjectDictionary>,
    #[serde(default)]
    pub active_project_dictionary: Option<String>,
    pub voice_snippets: Vec<Snippet>,
    #[serde(default)]
    pub custom_replacements: Vec<ReplacementRule>,
    #[serde(default)]
    pub voice_macros: Vec<VoiceMacro>,
    #[serde(default)]
    pub clipboard_context_enabled: bool,
    #[serde(default = "default_true")]
    pub auto_capture_selection: bool,
    #[serde(default)]
    pub auto_stop_silence_enabled: bool,
    #[serde(default = "default_auto_stop_silence_ms")]
    pub auto_stop_silence_ms: u64,
    #[serde(default)]
    pub local_whisper_enabled: bool,
    #[serde(default = "default_true")]
    pub local_whisper_auto_start: bool,
    #[serde(default = "default_local_whisper_model")]
    pub local_whisper_model: String,
    #[serde(default = "default_local_whisper_port")]
    pub local_whisper_port: u16,
    #[serde(default = "default_true")]
    pub smart_modes_enabled: bool,
    #[serde(default = "default_true")]
    pub smart_app_formatting: bool,
    #[serde(default = "default_true")]
    pub remove_filler_words: bool,
    #[serde(default)]
    pub ensure_trailing_period: bool,
    #[serde(default)]
    pub auto_capitalize_first: bool,
    #[serde(default)]
    pub enable_voice_commands: bool,
    #[serde(default)]
    pub custom_voice_commands: Vec<VoiceCommandRule>,
    #[serde(default)]
    pub custom_filler_words: Vec<String>,
    #[serde(default = "default_smart_app_list")]
    pub smart_app_list: Vec<String>,
    #[serde(default)]
    pub preserve_raw_apps: Vec<String>,
    #[serde(default)]
    pub scratchpad_apps: Vec<String>,
    #[serde(default)]
    pub ignored_apps: Vec<String>,
    #[serde(default)]
    pub custom_app_rules: Vec<CustomAppRule>,
    #[serde(default)]
    pub app_rules: Vec<AppRule>,
    pub cleanup_prompt: String,
    pub max_record_seconds: u64,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            stt_base_url: DEFAULT_STT_BASE_URL.to_string(),
            stt_model: DEFAULT_STT_MODEL.to_string(),
            llm_base_url: DEFAULT_LLM_BASE_URL.to_string(),
            llm_model: DEFAULT_LLM_MODEL.to_string(),
            hotkey: DEFAULT_HOTKEY.to_string(),
            edit_mode_hotkey: DEFAULT_EDIT_MODE_HOTKEY.to_string(),
            stt_language: default_stt_language(),
            hinglish_mode: default_hinglish_mode(),
            output_template: default_output_template(),
            recording_mode: default_recording_mode(),
            hotkey_mode: default_hotkey_mode(),
            fast_path_short_phrases: true,
            sound_cues_enabled: true,
            duck_audio_while_recording: false,
            dock_pill_enabled: false,
            always_show_dock_pill: true,
            auto_hide_fullscreen: true,
            pause_hotkeys_in_fullscreen: false,
            dock_idle_opacity: DEFAULT_DOCK_IDLE_OPACITY,
            toggle_dock_hotkey: String::new(),
            pause_hotkey: String::new(),
            undo_hotkey: String::new(),
            copy_last_hotkey: String::new(),
            retranscribe_hotkey: String::new(),
            scratchpad_hotkey: String::new(),
            dock_pill_x: None,
            dock_pill_y: None,
            input_device_name: None,
            custom_vocabulary: Vec::new(),
            project_dictionaries: Vec::new(),
            active_project_dictionary: None,
            voice_snippets: Vec::new(),
            custom_replacements: Vec::new(),
            voice_macros: Vec::new(),
            clipboard_context_enabled: false,
            auto_capture_selection: true,
            auto_stop_silence_enabled: false,
            auto_stop_silence_ms: DEFAULT_AUTO_STOP_SILENCE_MS,
            local_whisper_enabled: false,
            local_whisper_auto_start: true,
            local_whisper_model: default_local_whisper_model(),
            local_whisper_port: default_local_whisper_port(),
            smart_modes_enabled: true,
            smart_app_formatting: true,
            remove_filler_words: true,
            ensure_trailing_period: false,
            auto_capitalize_first: false,
            enable_voice_commands: false,
            custom_voice_commands: Vec::new(),
            custom_filler_words: Vec::new(),
            smart_app_list: default_smart_app_list(),
            preserve_raw_apps: Vec::new(),
            scratchpad_apps: Vec::new(),
            ignored_apps: Vec::new(),
            custom_app_rules: Vec::new(),
            app_rules: Vec::new(),
            cleanup_prompt: DEFAULT_CLEANUP_PROMPT.to_string(),
            max_record_seconds: DEFAULT_MAX_RECORD_SECONDS,
        }
    }
}

impl AppConfig {
    /// Validate all user-configurable fields before saving or making network requests.
    pub fn validate(&self) -> Result<()> {
        validate_endpoint_url(&self.stt_base_url)
            .with_context(|| format!("Invalid stt_base_url: {}", self.stt_base_url))?;
        validate_endpoint_url(&self.llm_base_url)
            .with_context(|| format!("Invalid llm_base_url: {}", self.llm_base_url))?;

        if self.stt_model.trim().is_empty() {
            bail!("stt_model cannot be empty");
        }
        if self.llm_model.trim().is_empty() {
            bail!("llm_model cannot be empty");
        }
        if self.hotkey.trim().is_empty() {
            bail!("hotkey cannot be empty");
        }
        if self.edit_mode_hotkey.trim().is_empty() {
            bail!("edit_mode_hotkey cannot be empty");
        }
        if self
            .hotkey
            .trim()
            .eq_ignore_ascii_case(self.edit_mode_hotkey.trim())
        {
            bail!("hotkey and edit_mode_hotkey must be different shortcuts");
        }
        let toggle_dock = self.toggle_dock_hotkey.trim();
        if !toggle_dock.is_empty()
            && (toggle_dock.eq_ignore_ascii_case(self.hotkey.trim())
                || toggle_dock.eq_ignore_ascii_case(self.edit_mode_hotkey.trim()))
        {
            bail!("toggle_dock_hotkey must differ from hotkey and edit_mode_hotkey");
        }
        let pause_hk = self.pause_hotkey.trim();
        if !pause_hk.is_empty()
            && (pause_hk.eq_ignore_ascii_case(self.hotkey.trim())
                || pause_hk.eq_ignore_ascii_case(self.edit_mode_hotkey.trim())
                || (!toggle_dock.is_empty() && pause_hk.eq_ignore_ascii_case(toggle_dock)))
        {
            bail!("pause_hotkey must differ from hotkey, edit_mode_hotkey, and toggle_dock_hotkey");
        }
        let undo_hk = self.undo_hotkey.trim();
        let copy_last_hk = self.copy_last_hotkey.trim();
        let retranscribe_hk = self.retranscribe_hotkey.trim();
        let scratchpad_hk = self.scratchpad_hotkey.trim();
        let hotkey_entries = [
            ("hotkey", self.hotkey.trim()),
            ("edit_mode_hotkey", self.edit_mode_hotkey.trim()),
            ("toggle_dock_hotkey", toggle_dock),
            ("pause_hotkey", pause_hk),
            ("undo_hotkey", undo_hk),
            ("copy_last_hotkey", copy_last_hk),
            ("retranscribe_hotkey", retranscribe_hk),
            ("scratchpad_hotkey", scratchpad_hk),
        ];
        for i in 0..hotkey_entries.len() {
            let (label_a, val_a) = hotkey_entries[i];
            if val_a.is_empty() {
                continue;
            }
            for &(label_b, val_b) in &hotkey_entries[(i + 1)..] {
                if !val_b.is_empty() && val_a.eq_ignore_ascii_case(val_b) {
                    bail!("{label_a} and {label_b} must be different shortcuts");
                }
            }
        }
        if !matches!(
            self.stt_language.trim().to_ascii_lowercase().as_str(),
            "en" | "auto" | "hi"
        ) {
            bail!(
                "Invalid stt_language '{}'; expected 'en', 'auto', or 'hi'",
                self.stt_language
            );
        }
        if !matches!(
            self.hinglish_mode.trim().to_ascii_lowercase().as_str(),
            "off" | "preserve" | "translate_en" | "multilingual_preserve"
        ) {
            bail!(
                "Invalid hinglish_mode '{}'; expected 'off', 'preserve', 'translate_en', or 'multilingual_preserve'",
                self.hinglish_mode
            );
        }
        if !matches!(
            self.output_template.trim().to_ascii_lowercase().as_str(),
            "plain" | "bullets" | "commit_message" | "pr_summary"
        ) {
            bail!(
                "Invalid output_template '{}'; expected 'plain', 'bullets', 'commit_message', or 'pr_summary'",
                self.output_template
            );
        }
        if !matches!(
            self.recording_mode.trim().to_ascii_lowercase().as_str(),
            "toggle" | "hold"
        ) {
            bail!(
                "Invalid recording_mode '{}'; expected 'toggle' or 'hold'",
                self.recording_mode
            );
        }
        if !matches!(
            self.hotkey_mode.trim().to_ascii_lowercase().as_str(),
            "toggle" | "push_to_talk"
        ) {
            bail!(
                "Invalid hotkey_mode '{}'; expected 'toggle' or 'push_to_talk'",
                self.hotkey_mode
            );
        }
        if self.max_record_seconds == 0 || self.max_record_seconds > MAX_ALLOWED_RECORD_SECONDS {
            bail!(
                "max_record_seconds must be between 1 and {}",
                MAX_ALLOWED_RECORD_SECONDS
            );
        }
        if !crate::local_whisper::validate_local_whisper_model(&self.local_whisper_model) {
            bail!(
                "Invalid local_whisper_model '{}'; expected 'tiny.en', 'base.en', 'small.en', 'base', or 'small'",
                self.local_whisper_model
            );
        }
        for rule in &self.app_rules {
            if !matches!(
                rule.paste_mode.trim().to_ascii_lowercase().as_str(),
                "ctrl_v" | "shift_insert" | "copy_only"
            ) {
                bail!(
                    "Invalid paste_mode '{}' for rule '{}'; expected 'ctrl_v', 'shift_insert', or 'copy_only'",
                    rule.paste_mode,
                    rule.exe_name
                );
            }
        }

        Ok(())
    }
}

/// Validates an API endpoint base URL.
///
/// Security policy:
/// - `https://` is accepted for any host with a valid host component.
/// - `http://` is accepted **only** for loopback hosts (`localhost`, `127.0.0.1`, `::1`).
/// - All other schemes and remote `http://` URLs are rejected.
pub fn validate_endpoint_url(raw: &str) -> Result<Url> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        bail!("Endpoint URL cannot be empty");
    }

    let parsed = Url::parse(trimmed).context("Failed to parse endpoint URL")?;

    let is_loopback = match parsed.host() {
        Some(Host::Domain(domain)) => domain.eq_ignore_ascii_case("localhost"),
        Some(Host::Ipv4(ip)) => ip.is_loopback(),
        Some(Host::Ipv6(ip)) => ip.is_loopback(),
        None => bail!("Endpoint URL must include a host"),
    };

    match parsed.scheme() {
        "https" => Ok(parsed),
        "http" if is_loopback => Ok(parsed),
        "http" => bail!("Plain http:// is only allowed for loopback hosts (localhost, 127.0.0.1, ::1)"),
        other => bail!("Unsupported URL scheme '{other}'; use https:// (or http:// for loopback)"),
    }
}

/// Returns `%APPDATA%\FlowingPen\config.json` on Windows (and platform config dir elsewhere).
pub fn config_path() -> Result<PathBuf> {
    let base_dirs = BaseDirs::new().context("Unable to resolve platform config directory")?;
    Ok(base_dirs.config_dir().join("FlowingPen").join("config.json"))
}

/// Loads `config.json` from disk, auto-creating it with safe defaults if it does not exist.
pub fn load_or_create_config() -> Result<AppConfig> {
    let path = config_path()?;
    load_or_create_config_at(&path)
}

/// Loads `config.json` from an explicit path, auto-creating it with defaults if missing.
pub fn load_or_create_config_at(path: &Path) -> Result<AppConfig> {
    if !path.exists() {
        let default_cfg = AppConfig::default();
        save_config_at(path, &default_cfg)?;
        return Ok(default_cfg);
    }

    let contents = fs::read_to_string(path)
        .with_context(|| format!("Failed to read config file at {}", path.display()))?;
    let mut cfg: AppConfig = serde_json::from_str(&contents)
        .with_context(|| format!("Failed to parse config file at {}", path.display()))?;
    cfg.auto_stop_silence_ms = clamp_auto_stop_silence_ms(cfg.auto_stop_silence_ms);
    cfg.dock_idle_opacity = clamp_dock_idle_opacity(cfg.dock_idle_opacity);
    cfg.local_whisper_port = crate::local_whisper::clamp_local_whisper_port(cfg.local_whisper_port);
    cfg.validate()?;
    Ok(cfg)
}

/// Validates and persists `config.json` to the default config path.
pub fn save_config(cfg: &AppConfig) -> Result<()> {
    let path = config_path()?;
    save_config_at(&path, cfg)
}

const FORBIDDEN_SECRET_SUBSTRINGS: &[&str] = &[
    "api_key",
    "apikey",
    "secret",
    "password",
    "token",
    "bearer",
    "authorization",
];

/// Recursively inspects JSON object keys for secret-like field names (case-insensitive).
pub fn contains_secret_key_names(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Object(map) => map.iter().any(|(key, val)| {
            let lowered = key.to_ascii_lowercase();
            let forbidden = FORBIDDEN_SECRET_SUBSTRINGS
                .iter()
                .any(|needle| lowered.contains(needle));
            forbidden || contains_secret_key_names(val)
        }),
        serde_json::Value::Array(items) => items.iter().any(contains_secret_key_names),
        _ => false,
    }
}

/// Recursively strips secret-like object keys (API keys, tokens, passwords, etc.)
/// from a JSON value before exporting or importing configuration backups.
fn strip_secret_keys(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            map.retain(|key, _| {
                let lowered = key.to_ascii_lowercase();
                !FORBIDDEN_SECRET_SUBSTRINGS
                    .iter()
                    .any(|needle| lowered.contains(needle))
            });
            for val in map.values_mut() {
                strip_secret_keys(val);
            }
        }
        serde_json::Value::Array(items) => {
            for item in items.iter_mut() {
                strip_secret_keys(item);
            }
        }
        _ => {}
    }
}

/// Serializes `AppConfig` to pretty-printed JSON with any secret-like keys stripped.
pub fn export_safe_config_json(cfg: &AppConfig) -> String {
    let mut normalized = cfg.clone();
    normalized.auto_stop_silence_ms = clamp_auto_stop_silence_ms(normalized.auto_stop_silence_ms);
    normalized.local_whisper_port =
        crate::local_whisper::clamp_local_whisper_port(normalized.local_whisper_port);
    normalized.dock_idle_opacity = clamp_dock_idle_opacity(normalized.dock_idle_opacity);
    let mut value =
        serde_json::to_value(&normalized).unwrap_or_else(|_| serde_json::json!({}));
    strip_secret_keys(&mut value);
    serde_json::to_string_pretty(&value).unwrap_or_else(|_| "{}".to_string())
}

/// Parses, strips any untrusted secret-like keys, clamps numeric ranges, and validates
/// an imported settings JSON string while preserving existing Credential Manager secrets.
pub fn import_safe_config_json(json: &str, _existing: &AppConfig) -> Result<AppConfig, String> {
    let trimmed = json.trim();
    if trimmed.is_empty() {
        return Err("Backup JSON is empty".to_string());
    }
    let mut value: serde_json::Value =
        serde_json::from_str(trimmed).map_err(|e| format!("Invalid JSON: {e}"))?;
    if !value.is_object() {
        return Err("Settings backup must be a JSON object".to_string());
    }
    strip_secret_keys(&mut value);
    let mut cfg: AppConfig =
        serde_json::from_value(value).map_err(|e| format!("Invalid settings schema: {e}"))?;
    cfg.auto_stop_silence_ms = clamp_auto_stop_silence_ms(cfg.auto_stop_silence_ms);
    cfg.local_whisper_port = crate::local_whisper::clamp_local_whisper_port(cfg.local_whisper_port);
    cfg.dock_idle_opacity = clamp_dock_idle_opacity(cfg.dock_idle_opacity);
    cfg.validate().map_err(|e| e.to_string())?;
    Ok(cfg)
}

/// Serializes `AppConfig` to pretty-printed JSON and guarantees zero secret key names exist.
pub fn serialize_non_secret_config(cfg: &AppConfig) -> Result<String> {
    cfg.validate()?;
    let value = serde_json::to_value(cfg).context("Failed to convert config to JSON value")?;
    if contains_secret_key_names(&value) {
        bail!("Refusing to export config containing secret-like field names");
    }
    serde_json::to_string_pretty(&value).context("Failed to serialize config backup JSON")
}

/// Parses and validates an imported non-secret config backup JSON string.
/// Rejects malformed JSON, non-object roots, and any secret-like key names.
pub fn parse_and_validate_backup_json(json: &str) -> Result<AppConfig> {
    let trimmed = json.trim();
    if trimmed.is_empty() {
        bail!("Backup JSON is empty");
    }
    let value: serde_json::Value =
        serde_json::from_str(trimmed).context("Invalid JSON in config backup")?;
    if !value.is_object() {
        bail!("Config backup must be a JSON object");
    }
    if contains_secret_key_names(&value) {
        bail!("Config backup rejected: secret or API key fields are not allowed");
    }
    let mut cfg: AppConfig =
        serde_json::from_value(value).context("Backup JSON does not match AppConfig schema")?;
    cfg.auto_stop_silence_ms = clamp_auto_stop_silence_ms(cfg.auto_stop_silence_ms);
    cfg.dock_idle_opacity = clamp_dock_idle_opacity(cfg.dock_idle_opacity);
    cfg.local_whisper_port = crate::local_whisper::clamp_local_whisper_port(cfg.local_whisper_port);
    cfg.validate()?;
    Ok(cfg)
}

/// Returns sibling rolling backup path `config.bak.<index>.json` beside `config_path`.
fn config_backup_path(config_path: &Path, index: usize) -> PathBuf {
    let parent = config_path.parent().unwrap_or_else(|| Path::new("."));
    parent.join(format!("config.bak.{index}.json"))
}

/// Rotates rolling config backups: `config.bak.(n-1).json` -> `config.bak.n.json`
/// down to `config.json` -> `config.bak.1.json` (capped at `max_backups`).
pub fn rotate_config_backups(config_path: &Path, max_backups: usize) -> Result<(), String> {
    if max_backups == 0 || !config_path.exists() {
        return Ok(());
    }
    for i in (2..=max_backups).rev() {
        let src = config_backup_path(config_path, i - 1);
        let dst = config_backup_path(config_path, i);
        if src.exists() {
            fs::copy(&src, &dst).map_err(|e| {
                format!(
                    "Failed to rotate backup {} -> {}: {e}",
                    src.display(),
                    dst.display()
                )
            })?;
        }
    }
    let first = config_backup_path(config_path, 1);
    fs::copy(config_path, &first).map_err(|e| {
        format!(
            "Failed to copy config {} -> {}: {e}",
            config_path.display(),
            first.display()
        )
    })?;
    Ok(())
}

/// Summary of rolling `config.bak.1..3.json` snapshots in the config directory.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConfigBackupStatus {
    pub count: usize,
    pub latest_modified_unix_secs: Option<u64>,
}

/// Metadata for a single rolling `config.bak.N.json` backup slot.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BackupFileInfo {
    pub name: String,
    pub size_bytes: u64,
    pub modified_epoch_secs: u64,
}

/// Returns metadata for each existing rolling backup slot (`config.bak.1..3.json`).
pub fn list_config_backups_meta(config_path: &Path) -> Vec<BackupFileInfo> {
    let mut items = Vec::new();
    for slot in 1..=3 {
        let path = config_backup_path(config_path, slot);
        if !path.exists() {
            continue;
        }
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| format!("config.bak.{slot}.json"));
        let Ok(meta) = fs::metadata(&path) else {
            continue;
        };
        let size_bytes = meta.len();
        let modified_epoch_secs = meta
            .modified()
            .ok()
            .and_then(|m| m.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        items.push(BackupFileInfo {
            name,
            size_bytes,
            modified_epoch_secs,
        });
    }
    items
}

/// Inspects up to 3 rolling config backup slots (`config.bak.1..3.json`).
pub fn inspect_config_backups(config_path: &Path) -> ConfigBackupStatus {
    let mut count = 0usize;
    let mut latest: Option<u64> = None;
    for slot in 1..=3 {
        let path = config_backup_path(config_path, slot);
        if path.exists() {
            count += 1;
            if let Ok(meta) = fs::metadata(&path) {
                if let Ok(modified) = meta.modified() {
                    if let Ok(secs) = modified.duration_since(std::time::UNIX_EPOCH) {
                        let s = secs.as_secs();
                        latest = Some(latest.map_or(s, |prev| prev.max(s)));
                    }
                }
            }
        }
    }
    ConfigBackupStatus {
        count,
        latest_modified_unix_secs: latest,
    }
}

/// Loads `config.json` from `config_path`, auto-recovering from rolling `config.bak.1..3.json`
/// if `config.json` is corrupt or unparseable. Returns `(config, recovered_from_backup)`.
pub fn load_config_with_backup_fallback(config_path: &Path) -> (AppConfig, bool) {
    if let Ok(cfg) = load_or_create_config_at(config_path) {
        return (cfg, false);
    }
    for slot in 1..=3 {
        let backup = config_backup_path(config_path, slot);
        if !backup.exists() {
            continue;
        }
        if let Ok(contents) = fs::read_to_string(&backup) {
            if let Ok(cfg) = import_safe_config_json(&contents, &AppConfig::default()) {
                return (cfg, true);
            }
        }
    }
    (AppConfig::default(), false)
}

/// Validates that `name` is strictly one of the 3 rolling backup slot filenames (no path traversal).
pub fn validate_backup_slot_name(name: &str) -> bool {
    matches!(
        name,
        "config.bak.1.json" | "config.bak.2.json" | "config.bak.3.json"
    )
}

/// Parses and validates a JSON array of `VoiceCommandRule` entries, trimming fields,
/// skipping blank phrases, and deduplicating phrases case-insensitively (first wins).
pub fn parse_voice_commands_json(raw: &str) -> Result<Vec<VoiceCommandRule>, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Voice commands JSON is empty.".to_string());
    }
    let parsed: Vec<VoiceCommandRule> = serde_json::from_str(trimmed)
        .map_err(|e| format!("Invalid voice commands JSON array: {e}"))?;
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for rule in parsed {
        let phrase = rule.phrase.trim().to_string();
        if phrase.is_empty() {
            continue;
        }
        let key = phrase.to_lowercase();
        if !seen.insert(key) {
            continue;
        }
        out.push(VoiceCommandRule {
            phrase,
            replacement: rule.replacement.trim().to_string(),
        });
    }
    Ok(out)
}

/// Reads, strips untrusted secret keys, clamps, and validates `config.bak.1.json`.
pub fn load_latest_config_backup(config_path: &Path) -> Result<AppConfig, String> {
    let backup = config_backup_path(config_path, 1);
    if !backup.exists() {
        return Err("No previous config backup found (config.bak.1.json).".to_string());
    }
    let contents = fs::read_to_string(&backup)
        .map_err(|e| format!("Failed to read config backup {}: {e}", backup.display()))?;
    import_safe_config_json(&contents, &AppConfig::default())
}

/// Checks all 8 configured hotkey fields for blank required entries, invalid syntax,
/// and duplicate bindings. Returns an empty `Vec` when all hotkeys are healthy.
pub fn check_hotkey_health(cfg: &AppConfig) -> Vec<String> {
    let mut warnings = Vec::new();
    let fields = [
        ("Dictation", cfg.hotkey.as_str(), true),
        ("Edit Mode", cfg.edit_mode_hotkey.as_str(), true),
        ("Toggle Pill", cfg.toggle_dock_hotkey.as_str(), false),
        ("Pause / Resume", cfg.pause_hotkey.as_str(), false),
        ("Quick-Undo", cfg.undo_hotkey.as_str(), false),
        ("Copy Last", cfg.copy_last_hotkey.as_str(), false),
        ("Re-Transcribe", cfg.retranscribe_hotkey.as_str(), false),
        ("Scratchpad", cfg.scratchpad_hotkey.as_str(), false),
    ];

    let mut seen: Vec<(u32, &str, String)> = Vec::new();
    for (label, raw, required) in fields {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            if required {
                warnings.push(format!("{label} hotkey is empty."));
            }
            continue;
        }
        match crate::hotkey::parse_hotkey(trimmed) {
            Ok(hk) => {
                if let Some((_, existing_label, _)) = seen.iter().find(|(id, _, _)| *id == hk.id()) {
                    warnings.push(format!(
                        "{label} hotkey '{trimmed}' conflicts with {existing_label}."
                    ));
                } else {
                    seen.push((hk.id(), label, trimmed.to_string()));
                }
            }
            Err(_) => {
                warnings.push(format!("{label} hotkey '{trimmed}' is invalid."));
            }
        }
    }
    warnings
}

/// Checks `snippets` for duplicate `(trigger, app_filter)` pairs (case-insensitive, trimmed).
/// Returns human-readable warnings (empty when all entries are unique).
pub fn find_duplicate_snippets(snippets: &[Snippet]) -> Vec<String> {
    let mut warnings = Vec::new();
    let mut seen: Vec<(String, String)> = Vec::new();

    for snippet in snippets {
        let trigger = snippet.trigger.trim();
        if trigger.is_empty() {
            continue;
        }
        let scope = snippet.app_filter.trim();
        let key = (trigger.to_ascii_lowercase(), scope.to_ascii_lowercase());
        if seen.contains(&key) {
            if scope.is_empty() {
                warnings.push(format!("Duplicate global snippet trigger '{trigger}'."));
            } else {
                warnings.push(format!(
                    "Duplicate snippet trigger '{trigger}' for app '{scope}'."
                ));
            }
        } else {
            seen.push(key);
        }
    }
    warnings
}

/// Merges `incoming` snippets onto `existing`, skipping blank triggers/replacements
/// and duplicate `(trigger, app_filter)` pairs (case-insensitive, trimmed).
/// Returns `(merged_list, added_count)`.
pub fn merge_imported_snippets(existing: &[Snippet], incoming: &[Snippet]) -> (Vec<Snippet>, usize) {
    let mut merged = existing.to_vec();
    let mut seen: std::collections::HashSet<(String, String)> = existing
        .iter()
        .map(|s| {
            (
                s.trigger.trim().to_ascii_lowercase(),
                s.app_filter.trim().to_ascii_lowercase(),
            )
        })
        .collect();

    let mut added = 0usize;
    for snippet in incoming {
        let trigger = snippet.trigger.trim();
        let replacement = snippet.replacement.clone();
        if trigger.is_empty() || replacement.trim().is_empty() {
            continue;
        }
        let app_filter = snippet.app_filter.trim();
        let key = (
            trigger.to_ascii_lowercase(),
            app_filter.to_ascii_lowercase(),
        );
        if seen.insert(key) {
            merged.push(Snippet {
                trigger: trigger.to_string(),
                replacement,
                app_filter: app_filter.to_string(),
            });
            added += 1;
        }
    }

    (merged, added)
}

/// Validates and persists `config.json` to an explicit path.
pub fn save_config_at(path: &Path, cfg: &AppConfig) -> Result<()> {
    let mut normalized = cfg.clone();
    normalized.auto_stop_silence_ms = clamp_auto_stop_silence_ms(normalized.auto_stop_silence_ms);
    normalized.dock_idle_opacity = clamp_dock_idle_opacity(normalized.dock_idle_opacity);
    normalized.local_whisper_port =
        crate::local_whisper::clamp_local_whisper_port(normalized.local_whisper_port);
    normalized.validate()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create config directory {}", parent.display()))?;
    }
    let json = serde_json::to_string_pretty(&normalized).context("Failed to serialize config JSON")?;
    fs::write(path, json)
        .with_context(|| format!("Failed to write config file at {}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn url_validation_accepts_https() {
        assert!(validate_endpoint_url("https://api.groq.com/openai/v1").is_ok());
        assert!(validate_endpoint_url("https://api.openai.com/v1").is_ok());
    }

    #[test]
    fn url_validation_rejects_remote_http_and_bad_schemes() {
        assert!(validate_endpoint_url("http://api.groq.com/openai/v1").is_err());
        assert!(validate_endpoint_url("http://example.com/v1").is_err());
        assert!(validate_endpoint_url("ftp://localhost/v1").is_err());
        assert!(validate_endpoint_url("file:///etc/passwd").is_err());
        assert!(validate_endpoint_url("").is_err());
    }

    #[test]
    fn url_validation_accepts_loopback_http() {
        assert!(validate_endpoint_url("http://localhost:11434/v1").is_ok());
        assert!(validate_endpoint_url("http://127.0.0.1:11434/v1").is_ok());
        assert!(validate_endpoint_url("http://[::1]:11434/v1").is_ok());
    }

    #[test]
    fn config_default_round_trip() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("flowing_pen_cfg_test_{unique}"));
        let path = dir.join("config.json");

        let created = load_or_create_config_at(&path).expect("should auto-create default config");
        assert_eq!(created, AppConfig::default());
        assert_eq!(created.edit_mode_hotkey, DEFAULT_EDIT_MODE_HOTKEY);
        assert_eq!(created.stt_language, DEFAULT_STT_LANGUAGE);
        assert_eq!(created.hinglish_mode, DEFAULT_HINGLISH_MODE);
        assert_eq!(created.output_template, DEFAULT_OUTPUT_TEMPLATE);
        assert_eq!(created.recording_mode, DEFAULT_RECORDING_MODE);
        assert_eq!(created.hotkey_mode, DEFAULT_HOTKEY_MODE);
        assert!(created.fast_path_short_phrases);
        assert!(created.sound_cues_enabled);
        assert!(!created.duck_audio_while_recording);
        assert!(!created.dock_pill_enabled);
        assert!(created.always_show_dock_pill);
        assert!(created.auto_hide_fullscreen);
        assert!(!created.pause_hotkeys_in_fullscreen);
        assert_eq!(created.dock_idle_opacity, DEFAULT_DOCK_IDLE_OPACITY);
        assert_eq!(created.toggle_dock_hotkey, "");
        assert_eq!(created.pause_hotkey, "");
        assert_eq!(created.undo_hotkey, "");
        assert_eq!(created.copy_last_hotkey, "");
        assert_eq!(created.retranscribe_hotkey, "");
        assert_eq!(created.scratchpad_hotkey, "");
        assert!(created.app_rules.is_empty());
        assert!(created.project_dictionaries.is_empty());
        assert_eq!(created.active_project_dictionary, None);
        assert!(created.voice_macros.is_empty());
        assert!(!created.clipboard_context_enabled);
        assert!(created.auto_capture_selection);
        assert!(!created.auto_stop_silence_enabled);
        assert_eq!(created.auto_stop_silence_ms, DEFAULT_AUTO_STOP_SILENCE_MS);
        assert!(!created.local_whisper_enabled);
        assert!(created.local_whisper_auto_start);
        assert_eq!(created.local_whisper_model, DEFAULT_LOCAL_WHISPER_MODEL);
        assert_eq!(created.local_whisper_port, DEFAULT_LOCAL_WHISPER_PORT);
        assert!(created.smart_modes_enabled);
        assert!(created.smart_app_formatting);
        assert!(created.remove_filler_words);
        assert!(!created.ensure_trailing_period);
        assert!(!created.auto_capitalize_first);
        assert!(!created.enable_voice_commands);
        assert!(created.custom_voice_commands.is_empty());
        assert!(created.custom_filler_words.is_empty());
        assert_eq!(created.smart_app_list, default_smart_app_list());
        assert!(created.preserve_raw_apps.is_empty());
        assert!(created.scratchpad_apps.is_empty());
        assert!(created.ignored_apps.is_empty());
        assert!(created.custom_app_rules.is_empty());
        assert!(created.custom_replacements.is_empty());
        assert_eq!(created.input_device_name, None);
        assert!(path.exists());

        let loaded = load_or_create_config_at(&path).expect("should load existing config");
        assert_eq!(loaded, created);

        let mut updated = loaded.clone();
        updated.llm_base_url = "http://localhost:11434/v1".to_string();
        updated.edit_mode_hotkey = "Ctrl+Alt+E".to_string();
        updated.stt_language = "auto".to_string();
        updated.hinglish_mode = "preserve".to_string();
        updated.output_template = "commit_message".to_string();
        updated.recording_mode = "hold".to_string();
        updated.hotkey_mode = "push_to_talk".to_string();
        updated.fast_path_short_phrases = false;
        updated.sound_cues_enabled = false;
        updated.duck_audio_while_recording = true;
        updated.dock_pill_enabled = true;
        updated.always_show_dock_pill = false;
        updated.auto_hide_fullscreen = false;
        updated.pause_hotkeys_in_fullscreen = true;
        updated.dock_idle_opacity = 80;
        updated.toggle_dock_hotkey = "Ctrl+Shift+D".to_string();
        updated.pause_hotkey = "Ctrl+Shift+P".to_string();
        updated.undo_hotkey = "Ctrl+Shift+Z".to_string();
        updated.copy_last_hotkey = "Ctrl+Shift+C".to_string();
        updated.retranscribe_hotkey = "Ctrl+Shift+R".to_string();
        updated.scratchpad_hotkey = "Ctrl+Shift+S".to_string();
        updated.input_device_name = Some("USB Microphone".to_string());
        updated.custom_vocabulary = vec!["Flowing Pen".to_string(), "Tauri".to_string()];
        updated.project_dictionaries = vec![ProjectDictionary {
            name: "Veil402".to_string(),
            window_title_match: Some("veil402".to_string()),
            terms: vec!["x402".to_string(), "Facilitator".to_string()],
        }];
        updated.active_project_dictionary = Some("Veil402".to_string());
        updated.voice_snippets = vec![Snippet {
            trigger: "my email".to_string(),
            replacement: "user@example.com".to_string(),
            app_filter: "outlook.exe".to_string(),
        }];
        updated.voice_macros = vec![VoiceMacro {
            trigger: "my github".to_string(),
            expansion: "https://github.com/mahitss".to_string(),
        }];
        updated.clipboard_context_enabled = true;
        updated.auto_capture_selection = false;
        updated.auto_stop_silence_enabled = true;
        updated.auto_stop_silence_ms = 2400;
        updated.local_whisper_enabled = true;
        updated.local_whisper_auto_start = false;
        updated.local_whisper_model = "small.en".to_string();
        updated.local_whisper_port = 8199;
        updated.smart_modes_enabled = false;
        updated.remove_filler_words = false;
        updated.ensure_trailing_period = true;
        updated.auto_capitalize_first = true;
        updated.enable_voice_commands = true;
        updated.custom_voice_commands = vec![VoiceCommandRule {
            phrase: "arrow sign".to_string(),
            replacement: "=>".to_string(),
        }];
        updated.custom_filler_words = vec!["like".to_string(), "actually".to_string()];
        updated.preserve_raw_apps = vec!["WindowsTerminal.exe".to_string()];
        updated.scratchpad_apps = vec!["SumatraPDF.exe".to_string(), "YouTube".to_string()];
        updated.ignored_apps = vec!["mstsc.exe".to_string(), "VMware".to_string()];
        updated.custom_app_rules = vec![CustomAppRule {
            process_name: "obsidian.exe".to_string(),
            category: "email_pro".to_string(),
        }];
        updated.app_rules = vec![
            AppRule {
                exe_name: "Code.exe".to_string(),
                no_trailing_period: true,
                force_lowercase: true,
                skip_llm_cleanup: false,
                style_hint: Some("Keep git flags verbatim.".to_string()),
                paste_mode: "shift_insert".to_string(),
            },
            AppRule {
                exe_name: "WindowsTerminal.exe".to_string(),
                no_trailing_period: true,
                force_lowercase: false,
                skip_llm_cleanup: true,
                style_hint: None,
                paste_mode: "copy_only".to_string(),
            },
        ];
        save_config_at(&path, &updated).expect("should save updated config");

        let reloaded = load_or_create_config_at(&path).expect("should reload updated config");
        assert_eq!(reloaded, updated);
        assert_eq!(reloaded.hinglish_mode, "preserve");
        assert_eq!(reloaded.output_template, "commit_message");
        assert_eq!(reloaded.recording_mode, "hold");
        assert_eq!(reloaded.hotkey_mode, "push_to_talk");
        assert!(!reloaded.fast_path_short_phrases);
        assert!(!reloaded.sound_cues_enabled);
        assert!(reloaded.duck_audio_while_recording);
        assert!(reloaded.dock_pill_enabled);
        assert!(!reloaded.always_show_dock_pill);
        assert!(!reloaded.auto_hide_fullscreen);
        assert!(reloaded.pause_hotkeys_in_fullscreen);
        assert_eq!(reloaded.dock_idle_opacity, 80);
        assert_eq!(reloaded.toggle_dock_hotkey, "Ctrl+Shift+D");
        assert_eq!(reloaded.pause_hotkey, "Ctrl+Shift+P");
        assert_eq!(reloaded.undo_hotkey, "Ctrl+Shift+Z");
        assert_eq!(reloaded.copy_last_hotkey, "Ctrl+Shift+C");
        assert_eq!(reloaded.retranscribe_hotkey, "Ctrl+Shift+R");
        assert_eq!(reloaded.scratchpad_hotkey, "Ctrl+Shift+S");
        assert_eq!(reloaded.app_rules.len(), 2);
        assert_eq!(reloaded.app_rules[0].exe_name, "Code.exe");
        assert_eq!(reloaded.app_rules[0].paste_mode, "shift_insert");
        assert_eq!(reloaded.app_rules[1].paste_mode, "copy_only");

        // Legacy AppRule without paste_mode defaults to "ctrl_v".
        let legacy_rule: AppRule =
            serde_json::from_str(r#"{"exe_name":"Notepad.exe"}"#).expect("legacy AppRule");
        assert_eq!(legacy_rule.paste_mode, DEFAULT_PASTE_MODE);
        assert_eq!(reloaded.project_dictionaries.len(), 1);
        assert_eq!(reloaded.project_dictionaries[0].name, "Veil402");
        assert_eq!(reloaded.active_project_dictionary.as_deref(), Some("Veil402"));
        assert_eq!(reloaded.voice_macros.len(), 1);
        assert_eq!(reloaded.voice_macros[0].trigger, "my github");
        assert!(reloaded.clipboard_context_enabled);
        assert!(!reloaded.auto_capture_selection);
        assert!(reloaded.auto_stop_silence_enabled);
        assert_eq!(reloaded.auto_stop_silence_ms, 2400);
        assert!(reloaded.local_whisper_enabled);
        assert!(!reloaded.local_whisper_auto_start);
        assert_eq!(reloaded.local_whisper_model, "small.en");
        assert_eq!(reloaded.local_whisper_port, 8199);
        assert!(!reloaded.smart_modes_enabled);
        assert!(!reloaded.remove_filler_words);
        assert!(reloaded.ensure_trailing_period);
        assert!(reloaded.auto_capitalize_first);
        assert!(reloaded.enable_voice_commands);
        assert_eq!(reloaded.custom_voice_commands.len(), 1);
        assert_eq!(reloaded.custom_voice_commands[0].phrase, "arrow sign");
        assert_eq!(reloaded.custom_voice_commands[0].replacement, "=>");
        assert_eq!(reloaded.custom_filler_words, vec!["like", "actually"]);
        assert_eq!(reloaded.preserve_raw_apps, vec!["WindowsTerminal.exe"]);
        assert_eq!(
            reloaded.scratchpad_apps,
            vec!["SumatraPDF.exe", "YouTube"]
        );
        assert_eq!(reloaded.ignored_apps, vec!["mstsc.exe", "VMware"]);
        assert_eq!(reloaded.custom_app_rules.len(), 1);
        assert_eq!(reloaded.custom_app_rules[0].process_name, "obsidian.exe");
        assert_eq!(reloaded.input_device_name.as_deref(), Some("USB Microphone"));

        // Out-of-range auto_stop_silence_ms is clamped into 800..=5000.
        updated.auto_stop_silence_ms = 100;
        save_config_at(&path, &updated).expect("clamp low");
        assert_eq!(
            load_or_create_config_at(&path).expect("reload low").auto_stop_silence_ms,
            MIN_AUTO_STOP_SILENCE_MS
        );
        updated.auto_stop_silence_ms = 99_999;
        save_config_at(&path, &updated).expect("clamp high");
        assert_eq!(
            load_or_create_config_at(&path).expect("reload high").auto_stop_silence_ms,
            MAX_AUTO_STOP_SILENCE_MS
        );

        updated.stt_language = "hi".to_string();
        updated.hinglish_mode = "multilingual_preserve".to_string();
        updated.output_template = "pr_summary".to_string();
        save_config_at(&path, &updated).expect("should save hi language");
        let reloaded_hi = load_or_create_config_at(&path).expect("reload hi");
        assert_eq!(reloaded_hi.stt_language, "hi");
        assert_eq!(reloaded_hi.hinglish_mode, "multilingual_preserve");
        assert_eq!(reloaded_hi.output_template, "pr_summary");

        // Backwards compatibility: older config.json without new fields loads defaults.
        fs::write(&path, r#"{"hotkey":"Ctrl+Shift+Space"}"#).expect("write legacy config");
        let legacy = load_or_create_config_at(&path).expect("should load legacy config");
        assert_eq!(legacy.edit_mode_hotkey, DEFAULT_EDIT_MODE_HOTKEY);
        assert_eq!(legacy.stt_language, DEFAULT_STT_LANGUAGE);
        assert_eq!(legacy.hinglish_mode, DEFAULT_HINGLISH_MODE);
        assert_eq!(legacy.output_template, DEFAULT_OUTPUT_TEMPLATE);
        assert_eq!(legacy.recording_mode, DEFAULT_RECORDING_MODE);
        assert_eq!(legacy.hotkey_mode, DEFAULT_HOTKEY_MODE);
        assert!(legacy.fast_path_short_phrases);
        assert!(legacy.sound_cues_enabled);
        assert!(!legacy.duck_audio_while_recording);
        assert!(!legacy.dock_pill_enabled);
        assert!(legacy.always_show_dock_pill);
        assert!(legacy.auto_hide_fullscreen);
        assert!(!legacy.pause_hotkeys_in_fullscreen);
        assert_eq!(legacy.dock_idle_opacity, DEFAULT_DOCK_IDLE_OPACITY);
        assert_eq!(legacy.toggle_dock_hotkey, "");
        assert_eq!(legacy.pause_hotkey, "");
        assert_eq!(legacy.undo_hotkey, "");
        assert_eq!(legacy.copy_last_hotkey, "");
        assert_eq!(legacy.retranscribe_hotkey, "");
        assert_eq!(legacy.scratchpad_hotkey, "");
        assert!(legacy.app_rules.is_empty());
        assert!(legacy.project_dictionaries.is_empty());
        assert_eq!(legacy.active_project_dictionary, None);
        assert!(legacy.voice_macros.is_empty());
        assert!(!legacy.clipboard_context_enabled);
        assert!(legacy.auto_capture_selection);
        assert!(!legacy.auto_stop_silence_enabled);
        assert_eq!(legacy.auto_stop_silence_ms, DEFAULT_AUTO_STOP_SILENCE_MS);
        assert!(!legacy.local_whisper_enabled);
        assert!(legacy.local_whisper_auto_start);
        assert_eq!(legacy.local_whisper_model, DEFAULT_LOCAL_WHISPER_MODEL);
        assert_eq!(legacy.local_whisper_port, DEFAULT_LOCAL_WHISPER_PORT);
        assert!(legacy.smart_modes_enabled);
        assert!(legacy.smart_app_formatting);
        assert!(legacy.remove_filler_words);
        assert!(!legacy.ensure_trailing_period);
        assert!(!legacy.auto_capitalize_first);
        assert!(!legacy.enable_voice_commands);
        assert!(legacy.custom_voice_commands.is_empty());
        assert!(legacy.custom_filler_words.is_empty());
        assert_eq!(legacy.smart_app_list, default_smart_app_list());
        assert!(legacy.preserve_raw_apps.is_empty());
        assert!(legacy.scratchpad_apps.is_empty());
        assert!(legacy.ignored_apps.is_empty());
        assert!(legacy.custom_app_rules.is_empty());
        assert_eq!(legacy.input_device_name, None);
        assert!(legacy.custom_vocabulary.is_empty());
        assert!(legacy.voice_snippets.is_empty());
        assert!(legacy.custom_replacements.is_empty());

        // Reject invalid enum-like fields.
        let mut bad_mode = AppConfig::default();
        bad_mode.recording_mode = "invalid".to_string();
        assert!(bad_mode.validate().is_err());

        let mut bad_hotkey_mode = AppConfig::default();
        bad_hotkey_mode.hotkey_mode = "invalid".to_string();
        assert!(bad_hotkey_mode.validate().is_err());

        let mut bad_hinglish = AppConfig::default();
        bad_hinglish.hinglish_mode = "invalid".to_string();
        assert!(bad_hinglish.validate().is_err());

        let mut bad_template = AppConfig::default();
        bad_template.output_template = "invalid".to_string();
        assert!(bad_template.validate().is_err());

        // Reject duplicate dictate and edit_mode hotkeys.
        let mut duplicate = AppConfig::default();
        duplicate.edit_mode_hotkey = duplicate.hotkey.clone();
        assert!(duplicate.validate().is_err());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn dock_pill_position_round_trip_and_defaults() {
        let mut cfg = AppConfig::default();
        assert_eq!(cfg.dock_pill_x, None);
        assert_eq!(cfg.dock_pill_y, None);

        cfg.dock_pill_x = Some(1240);
        cfg.dock_pill_y = Some(980);
        let json = serde_json::to_string(&cfg).expect("serialize config with dock position");
        let parsed: AppConfig =
            serde_json::from_str(&json).expect("deserialize config with dock position");
        assert_eq!(parsed.dock_pill_x, Some(1240));
        assert_eq!(parsed.dock_pill_y, Some(980));

        let legacy: AppConfig =
            serde_json::from_str(r#"{"hotkey":"Ctrl+Shift+Space"}"#).expect("legacy config");
        assert_eq!(legacy.dock_pill_x, None);
        assert_eq!(legacy.dock_pill_y, None);
    }

    #[test]
    fn dock_opacity_clamps_and_toggle_hotkey_validates() {
        assert_eq!(clamp_dock_idle_opacity(0), MIN_DOCK_IDLE_OPACITY);
        assert_eq!(clamp_dock_idle_opacity(29), MIN_DOCK_IDLE_OPACITY);
        assert_eq!(clamp_dock_idle_opacity(65), 65);
        assert_eq!(clamp_dock_idle_opacity(150), MAX_DOCK_IDLE_OPACITY);

        let mut cfg = AppConfig::default();
        cfg.toggle_dock_hotkey = "Ctrl+Shift+D".to_string();
        assert!(cfg.validate().is_ok());

        cfg.toggle_dock_hotkey = cfg.hotkey.clone();
        assert!(cfg.validate().is_err());

        cfg.toggle_dock_hotkey = cfg.edit_mode_hotkey.clone();
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn pause_hotkey_validates_against_other_hotkeys() {
        let mut cfg = AppConfig::default();
        cfg.toggle_dock_hotkey = "Ctrl+Shift+D".to_string();
        cfg.pause_hotkey = "Ctrl+Shift+P".to_string();
        assert!(cfg.validate().is_ok());

        cfg.pause_hotkey = cfg.hotkey.clone();
        assert!(cfg.validate().is_err());

        cfg.pause_hotkey = cfg.edit_mode_hotkey.clone();
        assert!(cfg.validate().is_err());

        cfg.pause_hotkey = "ctrl+shift+d".to_string();
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn export_and_import_safe_config_json_strips_secrets_clamps_and_validates() {
        let mut existing = AppConfig::default();
        existing.custom_vocabulary = vec!["Flowing Pen".to_string()];
        existing.dock_idle_opacity = 80;
        existing.remove_filler_words = false;

        let exported = export_safe_config_json(&existing);
        let lower = exported.to_ascii_lowercase();
        assert!(!lower.contains("api_key"));
        assert!(!lower.contains("secret"));
        assert!(!lower.contains("token"));

        let imported =
            import_safe_config_json(&exported, &existing).expect("valid safe backup should import");
        assert_eq!(imported.dock_idle_opacity, 80);
        assert!(!imported.remove_filler_words);

        // Strips untrusted secret keys and clamps dock_idle_opacity into 30..=100.
        let noisy = r#"{
            "hotkey": "Ctrl+Shift+Space",
            "edit_mode_hotkey": "Ctrl+Shift+E",
            "dock_idle_opacity": 12,
            "stt_api_key": "gsk_should_be_stripped",
            "nested": { "token": "abc" }
        }"#;
        let clamped =
            import_safe_config_json(noisy, &existing).expect("should strip secrets and clamp");
        assert_eq!(clamped.dock_idle_opacity, MIN_DOCK_IDLE_OPACITY);

        // Rejects invalid hotkey_mode, hotkey collisions, malformed JSON, and non-objects.
        assert!(import_safe_config_json("", &existing).is_err());
        assert!(import_safe_config_json("not json", &existing).is_err());
        assert!(import_safe_config_json("[]", &existing).is_err());
        assert!(import_safe_config_json(r#"{"hotkey_mode":"invalid"}"#, &existing).is_err());
        assert!(import_safe_config_json(
            r#"{"hotkey":"Ctrl+Shift+Space","edit_mode_hotkey":"Ctrl+Shift+Space"}"#,
            &existing
        )
        .is_err());
        assert!(import_safe_config_json(
            r#"{"hotkey":"Ctrl+Shift+Space","pause_hotkey":"Ctrl+Shift+Space"}"#,
            &existing
        )
        .is_err());
        assert!(import_safe_config_json(
            r#"{"hotkey":"Ctrl+Shift+Space","undo_hotkey":"Ctrl+Shift+Space"}"#,
            &existing
        )
        .is_err());
        assert!(import_safe_config_json(
            r#"{"hotkey":"Ctrl+Shift+Space","pause_hotkey":"Ctrl+Shift+P","undo_hotkey":"ctrl+shift+p"}"#,
            &existing
        )
        .is_err());
    }

    #[test]
    fn rotate_config_backups_orders_caps_and_loads_latest() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("flowing_pen_bak_test_{unique}"));
        fs::create_dir_all(&dir).expect("create temp dir");
        let cfg_path = dir.join("config.json");

        for opacity in [40u8, 55, 70, 85] {
            let mut cfg = AppConfig::default();
            cfg.dock_idle_opacity = opacity;
            rotate_config_backups(&cfg_path, 3).expect("rotate backup");
            save_config_at(&cfg_path, &cfg).expect("save config");
        }

        let b1 = load_latest_config_backup(&cfg_path).expect("load bak 1");
        assert_eq!(b1.dock_idle_opacity, 70);
        let b2_raw = fs::read_to_string(config_backup_path(&cfg_path, 2)).expect("read bak 2");
        let b2: AppConfig = serde_json::from_str(&b2_raw).expect("parse bak 2");
        assert_eq!(b2.dock_idle_opacity, 55);
        let b3_raw = fs::read_to_string(config_backup_path(&cfg_path, 3)).expect("read bak 3");
        let b3: AppConfig = serde_json::from_str(&b3_raw).expect("parse bak 3");
        assert_eq!(b3.dock_idle_opacity, 40);
        assert!(!config_backup_path(&cfg_path, 4).exists());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn inspect_config_backups_reports_zero_one_and_three() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("flowing_pen_bak_status_{unique}"));
        fs::create_dir_all(&dir).expect("create temp dir");
        let cfg_path = dir.join("config.json");

        let s0 = inspect_config_backups(&cfg_path);
        assert_eq!(s0.count, 0);
        assert_eq!(s0.latest_modified_unix_secs, None);

        save_config_at(&cfg_path, &AppConfig::default()).expect("save config");
        rotate_config_backups(&cfg_path, 3).expect("rotate 1");
        let s1 = inspect_config_backups(&cfg_path);
        assert_eq!(s1.count, 1);
        assert!(s1.latest_modified_unix_secs.is_some());

        rotate_config_backups(&cfg_path, 3).expect("rotate 2");
        rotate_config_backups(&cfg_path, 3).expect("rotate 3");
        let s3 = inspect_config_backups(&cfg_path);
        assert_eq!(s3.count, 3);
        assert!(s3.latest_modified_unix_secs.is_some());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn list_config_backups_meta_reports_existing_slots() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("flowing_pen_bak_meta_{unique}"));
        fs::create_dir_all(&dir).expect("create temp dir");
        let cfg_path = dir.join("config.json");

        assert!(list_config_backups_meta(&cfg_path).is_empty());

        save_config_at(&cfg_path, &AppConfig::default()).expect("save config");
        rotate_config_backups(&cfg_path, 3).expect("rotate 1");
        let one = list_config_backups_meta(&cfg_path);
        assert_eq!(one.len(), 1);
        assert_eq!(one[0].name, "config.bak.1.json");
        assert!(one[0].size_bytes > 0);
        assert!(one[0].modified_epoch_secs > 0);

        rotate_config_backups(&cfg_path, 3).expect("rotate 2");
        rotate_config_backups(&cfg_path, 3).expect("rotate 3");
        let three = list_config_backups_meta(&cfg_path);
        assert_eq!(three.len(), 3);
        assert_eq!(three[0].name, "config.bak.1.json");
        assert_eq!(three[1].name, "config.bak.2.json");
        assert_eq!(three[2].name, "config.bak.3.json");
        assert!(three.iter().all(|b| b.size_bytes > 0));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn validate_backup_slot_name_rejects_traversal() {
        assert!(validate_backup_slot_name("config.bak.1.json"));
        assert!(validate_backup_slot_name("config.bak.2.json"));
        assert!(validate_backup_slot_name("config.bak.3.json"));
        assert!(!validate_backup_slot_name("config.bak.4.json"));
        assert!(!validate_backup_slot_name("config.json"));
        assert!(!validate_backup_slot_name("../config.bak.1.json"));
        assert!(!validate_backup_slot_name(r"sub\config.bak.1.json"));
        assert!(!validate_backup_slot_name("config.bak.1.json "));
        assert!(!validate_backup_slot_name(""));
    }

    #[test]
    fn load_config_with_backup_fallback_recovers_and_falls_back() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("flowing_pen_recover_test_{unique}"));
        fs::create_dir_all(&dir).expect("create temp dir");
        let cfg_path = dir.join("config.json");

        // 1. Valid config loads normally without backup recovery.
        let mut valid_cfg = AppConfig::default();
        valid_cfg.dock_idle_opacity = 45;
        save_config_at(&cfg_path, &valid_cfg).expect("save valid");
        let (loaded, recovered) = load_config_with_backup_fallback(&cfg_path);
        assert!(!recovered);
        assert_eq!(loaded.dock_idle_opacity, 45);

        // 2. Corrupt config with valid backup recovers from backup.
        rotate_config_backups(&cfg_path, 3).expect("create backup");
        fs::write(&cfg_path, "{ truncated json").expect("write corrupt");
        let (rec_cfg, was_recovered) = load_config_with_backup_fallback(&cfg_path);
        assert!(was_recovered);
        assert_eq!(rec_cfg.dock_idle_opacity, 45);

        // 3. Corrupt config with no valid backup falls back to defaults.
        let _ = fs::remove_file(config_backup_path(&cfg_path, 1));
        let (def_cfg, rec_none) = load_config_with_backup_fallback(&cfg_path);
        assert!(!rec_none);
        assert_eq!(def_cfg, AppConfig::default());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn check_hotkey_health_detects_healthy_duplicates_and_invalid() {
        let healthy = AppConfig::default();
        assert!(check_hotkey_health(&healthy).is_empty());

        let mut dup = AppConfig::default();
        dup.pause_hotkey = dup.hotkey.clone();
        dup.undo_hotkey = dup.edit_mode_hotkey.clone();
        let dup_warnings = check_hotkey_health(&dup);
        assert_eq!(dup_warnings.len(), 2);
        assert!(dup_warnings[0].contains("conflicts with Dictation"));
        assert!(dup_warnings[1].contains("conflicts with Edit Mode"));

        let mut bad = AppConfig::default();
        bad.toggle_dock_hotkey = "NotAHotkey".to_string();
        bad.hotkey = "   ".to_string();
        let bad_warnings = check_hotkey_health(&bad);
        assert_eq!(bad_warnings.len(), 2);
        assert!(bad_warnings[0].contains("is empty"));
        assert!(bad_warnings[1].contains("is invalid"));

        let mut dup8 = AppConfig::default();
        dup8.copy_last_hotkey = "Ctrl+Shift+Space".to_string();
        dup8.retranscribe_hotkey = "ctrl+shift+e".to_string();
        dup8.scratchpad_hotkey = "Ctrl+Shift+C".to_string();
        let dup8_warnings = check_hotkey_health(&dup8);
        assert_eq!(dup8_warnings.len(), 2);
        assert!(dup8_warnings[0].contains("Copy Last"));
        assert!(dup8_warnings[1].contains("Re-Transcribe"));

        let mut dup_sp = AppConfig::default();
        dup_sp.scratchpad_hotkey = "ctrl+shift+space".to_string();
        let dup_sp_warnings = check_hotkey_health(&dup_sp);
        assert_eq!(dup_sp_warnings.len(), 1);
        assert!(dup_sp_warnings[0].contains("Scratchpad"));

        // Legacy Snippet JSON without app_filter deserializes cleanly to "".
        let legacy_snip: Snippet =
            serde_json::from_str(r#"{"trigger":"sig","replacement":"Best"}"#)
                .expect("legacy snippet");
        assert_eq!(legacy_snip.app_filter, "");
    }

    #[test]
    fn find_duplicate_snippets_checks_trigger_and_scope_pairs() {
        // Same trigger in different scopes (global vs code.exe vs slack) is valid.
        let unique = vec![
            Snippet {
                trigger: "sig".to_string(),
                replacement: "Global".to_string(),
                app_filter: String::new(),
            },
            Snippet {
                trigger: "sig".to_string(),
                replacement: "Code".to_string(),
                app_filter: "code.exe".to_string(),
            },
            Snippet {
                trigger: "sig".to_string(),
                replacement: "Slack".to_string(),
                app_filter: "slack".to_string(),
            },
        ];
        assert!(find_duplicate_snippets(&unique).is_empty());

        // Global duplicate + identical scoped duplicate (case-insensitive).
        let dups = vec![
            Snippet {
                trigger: "sig".to_string(),
                replacement: "A".to_string(),
                app_filter: String::new(),
            },
            Snippet {
                trigger: "SIG".to_string(),
                replacement: "B".to_string(),
                app_filter: "  ".to_string(),
            },
            Snippet {
                trigger: "hi".to_string(),
                replacement: "C".to_string(),
                app_filter: "Code.exe".to_string(),
            },
            Snippet {
                trigger: "Hi".to_string(),
                replacement: "D".to_string(),
                app_filter: "code.exe".to_string(),
            },
        ];
        let warnings = find_duplicate_snippets(&dups);
        assert_eq!(warnings.len(), 2);
        assert!(warnings[0].contains("global snippet trigger 'SIG'"));
        assert!(warnings[1].contains("trigger 'Hi' for app 'code.exe'"));
    }

    #[test]
    fn merge_imported_snippets_dedups_and_preserves_app_scopes() {
        let existing = vec![Snippet {
            trigger: "sig".to_string(),
            replacement: "Global".to_string(),
            app_filter: String::new(),
        }];
        let incoming = vec![
            // Duplicate global (case-insensitive + whitespace) -> skipped
            Snippet {
                trigger: " SIG ".to_string(),
                replacement: "Dup".to_string(),
                app_filter: "  ".to_string(),
            },
            // Same trigger, distinct app_filter -> added
            Snippet {
                trigger: "sig".to_string(),
                replacement: "// Signed".to_string(),
                app_filter: "Code.exe".to_string(),
            },
            // Duplicate of newly added scoped snippet -> skipped
            Snippet {
                trigger: "SIG".to_string(),
                replacement: "// Dup".to_string(),
                app_filter: "code.exe".to_string(),
            },
            // Brand new global snippet -> added
            Snippet {
                trigger: "gm".to_string(),
                replacement: "Good morning!".to_string(),
                app_filter: String::new(),
            },
            // Blank trigger -> skipped
            Snippet {
                trigger: "   ".to_string(),
                replacement: "ignored".to_string(),
                app_filter: String::new(),
            },
        ];

        let (merged, added) = merge_imported_snippets(&existing, &incoming);
        assert_eq!(added, 2);
        assert_eq!(merged.len(), 3);
        assert_eq!(merged[0].replacement, "Global");
        assert_eq!(merged[1].app_filter, "Code.exe");
        assert_eq!(merged[2].trigger, "gm");
    }

    #[test]
    fn parse_voice_commands_json_dedupes_and_skips_blanks() {
        assert!(parse_voice_commands_json("   ").is_err());
        assert!(parse_voice_commands_json("{not-an-array}").is_err());

        let raw = r#"[
            {"phrase": "   ", "replacement": "skip me"},
            {"phrase": " Arrow Sign ", "replacement": " => "},
            {"phrase": "arrow sign", "replacement": "->"},
            {"phrase": "new bullet", "replacement": "- "}
        ]"#;
        let parsed = parse_voice_commands_json(raw).expect("valid array");
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].phrase, "Arrow Sign");
        assert_eq!(parsed[0].replacement, "=>");
        assert_eq!(parsed[1].phrase, "new bullet");
        assert_eq!(parsed[1].replacement, "-");
    }

    #[test]
    fn non_secret_backup_export_and_import_validate_safely() {
        let mut cfg = AppConfig::default();
        cfg.custom_vocabulary = vec!["Flowing Pen".to_string()];
        cfg.sound_cues_enabled = false;

        let exported = serialize_non_secret_config(&cfg).expect("export should succeed");
        let lower = exported.to_ascii_lowercase();
        assert!(!lower.contains("api_key"));
        assert!(!lower.contains("secret"));
        assert!(!lower.contains("token"));

        let imported = parse_and_validate_backup_json(&exported).expect("import should succeed");
        assert_eq!(imported, cfg);

        // Reject malformed JSON, arrays, and secret-bearing payloads.
        assert!(parse_and_validate_backup_json("").is_err());
        assert!(parse_and_validate_backup_json("not json").is_err());
        assert!(parse_and_validate_backup_json("[]").is_err());
        assert!(parse_and_validate_backup_json(r#"{"stt_api_key":"gsk_123"}"#).is_err());
        assert!(parse_and_validate_backup_json(r#"{"nested":{"api_key":"abc"}}"#).is_err());
        assert!(parse_and_validate_backup_json(r#"{"token":"xyz"}"#).is_err());
    }
}
