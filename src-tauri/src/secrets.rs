use anyhow::{bail, Context, Result};
use keyring::{Entry, Error as KeyringError};

pub const KEYRING_SERVICE: &str = "com.mahitss.flowingpen";
pub const STT_API_KEY_NAME: &str = "stt_api_key";
pub const LLM_API_KEY_NAME: &str = "llm_api_key";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiKeySlot {
    Stt,
    Llm,
}

impl ApiKeySlot {
    pub fn parse(slot: &str) -> Result<Self> {
        match slot.trim().to_ascii_lowercase().as_str() {
            "stt" | STT_API_KEY_NAME => Ok(Self::Stt),
            "llm" | LLM_API_KEY_NAME => Ok(Self::Llm),
            other => bail!("Invalid API key slot '{other}'; expected 'stt_api_key' or 'llm_api_key'"),
        }
    }

    pub fn keyring_user(self) -> &'static str {
        match self {
            Self::Stt => STT_API_KEY_NAME,
            Self::Llm => LLM_API_KEY_NAME,
        }
    }
}

fn entry_for(slot: ApiKeySlot) -> Result<Entry> {
    Entry::new(KEYRING_SERVICE, slot.keyring_user())
        .context("Failed to initialize Windows Credential Manager entry")
}

/// Saves an API key into Windows Credential Manager.
/// Never logs or echoes the key value.
pub fn set_api_key(slot: ApiKeySlot, key: &str) -> Result<()> {
    let trimmed = key.trim();
    if trimmed.is_empty() {
        bail!("API key cannot be empty");
    }
    let entry = entry_for(slot)?;
    entry
        .set_password(trimmed)
        .context("Failed to store API key in Credential Manager")?;
    Ok(())
}

/// Retrieves an API key for internal Rust HTTP calls ONLY.
/// MUST NEVER be exposed over Tauri IPC.
pub fn get_api_key(slot: ApiKeySlot) -> Result<Option<String>> {
    let entry = entry_for(slot)?;
    match entry.get_password() {
        Ok(secret) => Ok(Some(secret)),
        Err(KeyringError::NoEntry) => Ok(None),
        Err(err) => Err(err).context("Failed to read API key from Credential Manager"),
    }
}

/// Deletes an API key from Windows Credential Manager.
pub fn remove_api_key(slot: ApiKeySlot) -> Result<()> {
    let entry = entry_for(slot)?;
    match entry.delete_credential() {
        Ok(()) | Err(KeyringError::NoEntry) => Ok(()),
        Err(err) => Err(err).context("Failed to delete API key from Credential Manager"),
    }
}

/// Returns whether a key is currently stored for the given slot without exposing its value.
pub fn has_stored_api_key(slot: ApiKeySlot) -> Result<bool> {
    Ok(get_api_key(slot)?.is_some())
}

#[tauri::command]
pub fn save_api_key(slot: String, key: String) -> Result<(), String> {
    let parsed = ApiKeySlot::parse(&slot).map_err(|e| e.to_string())?;
    set_api_key(parsed, &key).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_api_key(slot: String) -> Result<(), String> {
    let parsed = ApiKeySlot::parse(&slot).map_err(|e| e.to_string())?;
    remove_api_key(parsed).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn has_api_key(slot: String) -> Result<bool, String> {
    let parsed = ApiKeySlot::parse(&slot).map_err(|e| e.to_string())?;
    has_stored_api_key(parsed).map_err(|e| e.to_string())
}
