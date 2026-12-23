use anyhow::{bail, Context, Result};
use directories::BaseDirs;
use serde::Serialize;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const LOCAL_WHISPER_PROGRESS_EVENT: &str = "local-whisper-progress";
pub const MIN_LOCAL_WHISPER_PORT: u16 = 1024;
pub const MAX_LOCAL_WHISPER_PORT: u16 = 65535;
pub const DEFAULT_LOCAL_WHISPER_PORT: u16 = 8178;
pub const DEFAULT_LOCAL_WHISPER_MODEL: &str = "base.en";

/// Returns `true` if `model` is one of the supported GGML Whisper models.
pub fn validate_local_whisper_model(model: &str) -> bool {
    matches!(
        model.trim(),
        "tiny.en" | "base.en" | "small.en" | "base" | "small"
    )
}

/// Clamps the local Whisper loopback server port into `1024..=65535`.
pub fn clamp_local_whisper_port(port: u16) -> u16 {
    port.clamp(MIN_LOCAL_WHISPER_PORT, MAX_LOCAL_WHISPER_PORT)
}

/// Returns the GGML filename for a supported model identifier.
pub fn model_filename(model: &str) -> Option<&'static str> {
    match model.trim() {
        "tiny.en" => Some("ggml-tiny.en.bin"),
        "base.en" => Some("ggml-base.en.bin"),
        "small.en" => Some("ggml-small.en.bin"),
        "base" => Some("ggml-base.bin"),
        "small" => Some("ggml-small.bin"),
        _ => None,
    }
}

/// Returns the official Hugging Face `ggerganov/whisper.cpp` GGML download URL.
pub fn model_download_url(model: &str) -> Option<&'static str> {
    match model.trim() {
        "tiny.en" => Some("https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.en.bin"),
        "base.en" => Some("https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.en.bin"),
        "small.en" => Some("https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.en.bin"),
        "base" => Some("https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.bin"),
        "small" => Some("https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.bin"),
        _ => None,
    }
}

/// Returns the loopback OpenAI-compatible base URL for the managed `whisper-server.exe`.
pub fn endpoint_url(port: u16) -> String {
    let clamped = clamp_local_whisper_port(port);
    format!("http://127.0.0.1:{clamped}/v1")
}

/// Returns `%LOCALAPPDATA%\FlowingPen\local_whisper` on Windows.
pub fn local_whisper_dir() -> Result<PathBuf> {
    let base_dirs =
        BaseDirs::new().context("Unable to resolve local application data directory")?;
    Ok(base_dirs
        .data_local_dir()
        .join("FlowingPen")
        .join("local_whisper"))
}

pub fn binary_path() -> Result<PathBuf> {
    #[cfg(windows)]
    let name = "whisper-server.exe";
    #[cfg(not(windows))]
    let name = "whisper-server";
    Ok(local_whisper_dir()?.join(name))
}

pub fn model_path(model: &str) -> Result<PathBuf> {
    let filename = model_filename(model)
        .with_context(|| format!("Unsupported local Whisper model: '{model}'"))?;
    Ok(local_whisper_dir()?.join(filename))
}

#[derive(Debug, Clone, Serialize)]
pub struct LocalWhisperStatus {
    pub binary_installed: bool,
    pub model_installed: bool,
    pub running: bool,
    pub model: String,
    pub port: u16,
    pub endpoint_url: String,
    pub install_dir: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct LocalWhisperProgress {
    pub model: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub percent: u8,
}

/// Manages a single loopback-only `whisper-server.exe` background process.
pub struct LocalWhisperManager {
    child: Mutex<Option<Child>>,
}

impl Default for LocalWhisperManager {
    fn default() -> Self {
        Self {
            child: Mutex::new(None),
        }
    }
}

impl LocalWhisperManager {
    pub fn is_running(&self) -> bool {
        let Ok(mut guard) = self.child.lock() else {
            return false;
        };
        let Some(child) = guard.as_mut() else {
            return false;
        };
        match child.try_wait() {
            Ok(None) => true,
            _ => {
                *guard = None;
                false
            }
        }
    }

    pub fn status(&self, model: &str, port: u16) -> LocalWhisperStatus {
        let clamped_port = clamp_local_whisper_port(port);
        let dir = local_whisper_dir().ok();
        let install_dir = dir
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        let binary_installed = binary_path().map(|p| p.exists()).unwrap_or(false);
        let model_installed = model_path(model).map(|p| p.exists()).unwrap_or(false);

        LocalWhisperStatus {
            binary_installed,
            model_installed,
            running: self.is_running(),
            model: model.to_string(),
            port: clamped_port,
            endpoint_url: endpoint_url(clamped_port),
            install_dir,
        }
    }

    pub fn start(&self, model: &str, port: u16) -> Result<()> {
        if !validate_local_whisper_model(model) {
            bail!("Unsupported local Whisper model '{model}'");
        }
        let clamped_port = clamp_local_whisper_port(port);
        let bin = binary_path()?;
        if !bin.exists() {
            bail!(
                "whisper-server binary not found. Place whisper-server.exe in {}",
                bin.parent().unwrap_or(Path::new("")).display()
            );
        }
        let mdl = model_path(model)?;
        if !mdl.exists() {
            bail!("Local Whisper model '{model}' is not downloaded yet.");
        }

        let mut guard = self
            .child
            .lock()
            .map_err(|_| anyhow::anyhow!("Local Whisper manager lock poisoned"))?;
        if let Some(child) = guard.as_mut() {
            if matches!(child.try_wait(), Ok(None)) {
                return Ok(());
            }
            *guard = None;
        }

        let mut cmd = Command::new(&bin);
        cmd.arg("-m")
            .arg(&mdl)
            .arg("--host")
            .arg("127.0.0.1")
            .arg("--port")
            .arg(clamped_port.to_string())
            .arg("--inference-path")
            .arg("/v1/audio/transcriptions")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let child = cmd
            .spawn()
            .with_context(|| format!("Failed to start {}", bin.display()))?;
        *guard = Some(child);
        Ok(())
    }

    /// Stops the managed `whisper-server.exe` process if running.
    /// Returns `true` if a running process was terminated.
    pub fn stop(&self) -> bool {
        let Ok(mut guard) = self.child.lock() else {
            return false;
        };
        let Some(mut child) = guard.take() else {
            return false;
        };
        let was_running = matches!(child.try_wait(), Ok(None));
        if was_running {
            let _ = child.kill();
            let _ = child.wait();
        }
        was_running
    }
}

impl Drop for LocalWhisperManager {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

/// Streams a GGML Whisper model from Hugging Face into `%LOCALAPPDATA%\FlowingPen\local_whisper\`.
/// Writes to a `.part` file and atomically renames on completion.
pub async fn download_model<F>(model: &str, on_progress: F) -> Result<PathBuf>
where
    F: Fn(LocalWhisperProgress),
{
    let url = model_download_url(model)
        .with_context(|| format!("Unsupported local Whisper model: '{model}'"))?;
    let target = model_path(model)?;
    let dir = target
        .parent()
        .context("Failed to resolve local Whisper directory")?;
    fs::create_dir_all(dir)
        .with_context(|| format!("Failed to create directory {}", dir.display()))?;

    let part_path = target.with_extension("bin.part");
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(600))
        .build()
        .context("Failed to build download HTTP client")?;

    let mut resp = client
        .get(url)
        .header("User-Agent", "FlowingPen")
        .send()
        .await
        .with_context(|| format!("Failed to start download for '{model}'"))?;

    if !resp.status().is_success() {
        bail!("Model download returned HTTP {}", resp.status());
    }

    let total_bytes = resp.content_length().unwrap_or(0);
    let mut file = File::create(&part_path)
        .with_context(|| format!("Failed to create {}", part_path.display()))?;
    let mut downloaded_bytes = 0u64;
    let mut last_emit = Instant::now();

    on_progress(LocalWhisperProgress {
        model: model.to_string(),
        downloaded_bytes: 0,
        total_bytes,
        percent: 0,
    });

    while let Some(chunk) = resp.chunk().await.map_err(|e| {
        let _ = fs::remove_file(&part_path);
        anyhow::anyhow!("Download interrupted: {e}")
    })? {
        if let Err(err) = file.write_all(&chunk) {
            let _ = fs::remove_file(&part_path);
            return Err(err).context("Failed to write downloaded model chunk");
        }
        downloaded_bytes = downloaded_bytes.saturating_add(chunk.len() as u64);

        if last_emit.elapsed() >= Duration::from_millis(120) {
            let percent = if total_bytes > 0 {
                ((downloaded_bytes.saturating_mul(100)) / total_bytes).min(99) as u8
            } else {
                0
            };
            on_progress(LocalWhisperProgress {
                model: model.to_string(),
                downloaded_bytes,
                total_bytes,
                percent,
            });
            last_emit = Instant::now();
        }
    }

    file.flush().context("Failed to flush downloaded model file")?;
    drop(file);

    if target.exists() {
        let _ = fs::remove_file(&target);
    }
    fs::rename(&part_path, &target)
        .with_context(|| format!("Failed to finalize model at {}", target.display()))?;

    on_progress(LocalWhisperProgress {
        model: model.to_string(),
        downloaded_bytes,
        total_bytes: total_bytes.max(downloaded_bytes),
        percent: 100,
    });

    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_local_whisper_model_accepts_supported_only() {
        for ok in ["tiny.en", "base.en", "small.en", "base", "small"] {
            assert!(validate_local_whisper_model(ok));
            assert!(model_download_url(ok).is_some());
        }
        assert!(!validate_local_whisper_model("large-v9"));
        assert!(!validate_local_whisper_model(""));
        assert!(model_download_url("large-v9").is_none());
    }

    #[test]
    fn model_download_url_points_to_official_hf_ggml() {
        let url = model_download_url("base.en").expect("base.en URL");
        assert!(url.starts_with("https://huggingface.co/ggerganov/whisper.cpp/"));
        assert!(url.ends_with("ggml-base.en.bin"));
    }

    #[test]
    fn clamp_local_whisper_port_enforces_unprivileged_range() {
        assert_eq!(clamp_local_whisper_port(0), 1024);
        assert_eq!(clamp_local_whisper_port(80), 1024);
        assert_eq!(clamp_local_whisper_port(8178), 8178);
        assert_eq!(clamp_local_whisper_port(65535), 65535);
    }
}
