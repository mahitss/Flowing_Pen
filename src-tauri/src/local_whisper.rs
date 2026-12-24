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
pub const LOCAL_WHISPER_DOWNLOAD_PROGRESS_EVENT: &str = "local-whisper-download-progress";
pub const MIN_LOCAL_WHISPER_PORT: u16 = 1024;
pub const MAX_LOCAL_WHISPER_PORT: u16 = 65535;
pub const DEFAULT_LOCAL_WHISPER_PORT: u16 = 8178;
pub const DEFAULT_LOCAL_WHISPER_MODEL: &str = "base.en";
pub const SUPPORTED_LOCAL_WHISPER_MODELS: &[&str] =
    &["tiny.en", "base.en", "small.en", "base", "small"];

/// Returns `true` if `model` is one of the supported GGML Whisper models.
pub fn validate_local_whisper_model(model: &str) -> bool {
    SUPPORTED_LOCAL_WHISPER_MODELS.contains(&model.trim())
}

/// Normalizes a model identifier, falling back to `base.en` if unknown.
pub fn normalize_local_whisper_model(model: &str) -> &'static str {
    match model.trim() {
        "tiny.en" => "tiny.en",
        "base.en" => "base.en",
        "small.en" => "small.en",
        "base" => "base",
        "small" => "small",
        _ => DEFAULT_LOCAL_WHISPER_MODEL,
    }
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
pub struct LocalWhisperModelInfo {
    pub id: String,
    pub filename: String,
    pub installed: bool,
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
    pub models: Vec<LocalWhisperModelInfo>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LocalWhisperProgress {
    pub model: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub percent: u8,
}

#[derive(Debug, Clone, Serialize)]
pub struct DownloadProgress {
    pub kind: String,
    pub id: String,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub percent: Option<u8>,
}

/// Computes download completion percentage (`0..=100`), or `None` when total size is unknown/zero.
pub fn compute_download_percent(downloaded: u64, total: Option<u64>) -> Option<u8> {
    let total = total?;
    if total == 0 {
        return None;
    }
    Some(((downloaded.saturating_mul(100)) / total).min(100) as u8)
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

/// Checks whether `127.0.0.1:<port>` is currently accepting TCP connections.
pub fn is_server_reachable(port: u16, timeout: Duration) -> bool {
    let clamped = clamp_local_whisper_port(port);
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], clamped));
    std::net::TcpStream::connect_timeout(&addr, timeout).is_ok()
}

/// Polls `127.0.0.1:<port>` until reachable or `timeout` elapses.
pub fn wait_for_server_ready(port: u16, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    loop {
        if is_server_reachable(port, Duration::from_millis(250)) {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(150));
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

    /// Ensures the loopback server is running and reachable.
    /// If not reachable, attempts one clean restart and waits up to `wait_timeout`.
    /// Returns `Ok(true)` if a start/restart was performed, or `Ok(false)` if already healthy.
    pub fn ensure_running(&self, model: &str, port: u16, wait_timeout: Duration) -> Result<bool> {
        let clamped_port = clamp_local_whisper_port(port);
        if self.is_running() && is_server_reachable(clamped_port, Duration::from_millis(300)) {
            return Ok(false);
        }

        let _ = self.stop();
        self.start(model, clamped_port)?;
        if wait_for_server_ready(clamped_port, wait_timeout) {
            return Ok(true);
        }

        bail!(
            "Local Whisper server did not become ready on 127.0.0.1:{clamped_port} within {}s.",
            wait_timeout.as_secs().max(1)
        )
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
        let models = SUPPORTED_LOCAL_WHISPER_MODELS
            .iter()
            .map(|id| {
                let filename = model_filename(id).unwrap_or_default().to_string();
                let installed = model_path(id).map(|p| p.exists()).unwrap_or(false);
                LocalWhisperModelInfo {
                    id: (*id).to_string(),
                    filename,
                    installed,
                }
            })
            .collect();

        LocalWhisperStatus {
            binary_installed,
            model_installed,
            running: self.is_running(),
            model: model.to_string(),
            port: clamped_port,
            endpoint_url: endpoint_url(clamped_port),
            install_dir,
            models,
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

/// Returns `true` if `target` already exists and `force` is `false`.
pub fn should_skip_server_install(target: &Path, force: bool) -> bool {
    !force && target.exists()
}

/// Finds the first `whisper-bin-x64.zip` download URL across GitHub releases JSON
/// (ordered newest first), naturally falling back to rolling build tags when
/// `/releases/latest` has no prebuilt assets.
pub fn find_windows_x64_asset_url(releases: &[serde_json::Value]) -> Option<String> {
    for release in releases {
        let Some(assets) = release.get("assets").and_then(|v| v.as_array()) else {
            continue;
        };
        for asset in assets {
            let Some(name) = asset.get("name").and_then(|v| v.as_str()) else {
                continue;
            };
            if name.to_ascii_lowercase().ends_with("whisper-bin-x64.zip") {
                if let Some(url) = asset.get("browser_download_url").and_then(|v| v.as_str()) {
                    return Some(url.to_string());
                }
            }
        }
    }
    None
}

#[cfg(windows)]
fn extract_whisper_server_zip(zip_path: &Path, install_dir: &Path) -> Result<()> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let stage_dir = std::env::temp_dir().join(format!(
        "flowing-pen-whisper-extract-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&stage_dir);
    fs::create_dir_all(&stage_dir)
        .with_context(|| format!("Failed to create staging dir {}", stage_dir.display()))?;

    let zip_arg = zip_path.to_string_lossy().replace('\'', "''");
    let stage_arg = stage_dir.to_string_lossy().replace('\'', "''");
    let install_arg = install_dir.to_string_lossy().replace('\'', "''");

    let script = format!(
        "$ErrorActionPreference = 'Stop'; \
         Expand-Archive -LiteralPath '{zip_arg}' -DestinationPath '{stage_arg}' -Force; \
         New-Item -ItemType Directory -Force -Path '{install_arg}' | Out-Null; \
         Get-ChildItem -Path '{stage_arg}' -Recurse -File | Where-Object {{ $_.Name -eq 'whisper-server.exe' -or $_.Extension -eq '.dll' }} | Copy-Item -Destination '{install_arg}' -Force"
    );

    let output = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .context("Failed to invoke PowerShell Expand-Archive")?;

    let _ = fs::remove_dir_all(&stage_dir);

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!("Archive extraction failed: {}", stderr.trim());
    }

    Ok(())
}

/// Downloads, extracts, and verifies the latest Windows x64 `whisper-server.exe`
/// and required DLLs from `ggml-org/whisper.cpp` into `%LOCALAPPDATA%\FlowingPen\local_whisper\`.
/// Returns early if already installed unless `force` is `true`.
pub async fn install_server_binary(force: bool) -> Result<PathBuf> {
    install_server_binary_with_progress(force, |_| {}).await
}

/// Same as `install_server_binary`, emitting throttled `DownloadProgress` updates (~10 Hz / 1%).
pub async fn install_server_binary_with_progress<F>(force: bool, on_progress: F) -> Result<PathBuf>
where
    F: Fn(DownloadProgress),
{
    #[cfg(not(windows))]
    {
        let _ = (force, on_progress);
        bail!("Automatic whisper-server installation is currently supported on Windows x64 only.");
    }

    #[cfg(windows)]
    {
        let target = binary_path()?;
        if should_skip_server_install(&target, force) {
            return Ok(target);
        }

        let install_dir = target
            .parent()
            .context("Failed to resolve local Whisper install directory")?;
        fs::create_dir_all(install_dir)
            .with_context(|| format!("Failed to create {}", install_dir.display()))?;

        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(300))
            .build()
            .context("Failed to build HTTP client")?;

        let releases_url =
            "https://api.github.com/repos/ggml-org/whisper.cpp/releases?per_page=15";
        let resp = client
            .get(releases_url)
            .header("User-Agent", "FlowingPen")
            .header("Accept", "application/vnd.github+json")
            .send()
            .await
            .context("Failed to query ggml-org/whisper.cpp releases")?;

        if !resp.status().is_success() {
            bail!("GitHub releases API returned HTTP {}", resp.status());
        }

        let releases: Vec<serde_json::Value> = resp
            .json()
            .await
            .context("Failed to parse ggml-org/whisper.cpp releases response")?;

        let asset_url = find_windows_x64_asset_url(&releases).context(
            "Could not find a Windows x64 whisper-bin-x64.zip asset in recent whisper.cpp releases",
        )?;

        let pid = std::process::id();
        let part_path = std::env::temp_dir().join(format!("flowing-pen-whisper-{pid}.zip.part"));
        let zip_path = std::env::temp_dir().join(format!("flowing-pen-whisper-{pid}.zip"));
        let _ = fs::remove_file(&part_path);
        let _ = fs::remove_file(&zip_path);

        let mut zip_resp = client
            .get(&asset_url)
            .header("User-Agent", "FlowingPen")
            .send()
            .await
            .context("Failed to download whisper-bin-x64.zip")?;

        if !zip_resp.status().is_success() {
            bail!(
                "Server binary download returned HTTP {}",
                zip_resp.status()
            );
        }

        let total_bytes = zip_resp.content_length().filter(|&n| n > 0);
        let mut downloaded_bytes = 0u64;
        let mut last_emit = Instant::now();
        let mut last_pct: Option<u8> = Some(0);

        on_progress(DownloadProgress {
            kind: "binary".to_string(),
            id: "whisper-server.exe".to_string(),
            downloaded_bytes: 0,
            total_bytes,
            percent: total_bytes.map(|_| 0),
        });

        let mut file = File::create(&part_path)
            .with_context(|| format!("Failed to create {}", part_path.display()))?;
        while let Some(chunk) = zip_resp.chunk().await.map_err(|e| {
            let _ = fs::remove_file(&part_path);
            anyhow::anyhow!("Server binary download interrupted: {e}")
        })? {
            if let Err(err) = file.write_all(&chunk) {
                let _ = fs::remove_file(&part_path);
                return Err(err).context("Failed to write whisper-bin-x64.zip chunk");
            }
            downloaded_bytes = downloaded_bytes.saturating_add(chunk.len() as u64);
            let pct = compute_download_percent(downloaded_bytes, total_bytes);
            if last_emit.elapsed() >= Duration::from_millis(100) || pct != last_pct {
                on_progress(DownloadProgress {
                    kind: "binary".to_string(),
                    id: "whisper-server.exe".to_string(),
                    downloaded_bytes,
                    total_bytes,
                    percent: pct.map(|p| p.min(99)),
                });
                last_emit = Instant::now();
                last_pct = pct;
            }
        }
        file.flush()
            .context("Failed to flush downloaded whisper-bin-x64.zip")?;
        drop(file);

        fs::rename(&part_path, &zip_path)
            .with_context(|| format!("Failed to finalize temp zip {}", zip_path.display()))?;

        let extract_result = extract_whisper_server_zip(&zip_path, install_dir);
        let _ = fs::remove_file(&zip_path);
        extract_result?;

        if !target.exists() {
            bail!(
                "Extraction completed, but whisper-server.exe was not found in {}",
                install_dir.display()
            );
        }

        on_progress(DownloadProgress {
            kind: "binary".to_string(),
            id: "whisper-server.exe".to_string(),
            downloaded_bytes,
            total_bytes: total_bytes.or(Some(downloaded_bytes)),
            percent: Some(100),
        });

        Ok(target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute_download_percent_handles_known_unknown_and_clamping() {
        assert_eq!(compute_download_percent(0, Some(100)), Some(0));
        assert_eq!(compute_download_percent(50, Some(100)), Some(50));
        assert_eq!(compute_download_percent(150, Some(100)), Some(100));
        assert_eq!(compute_download_percent(42, Some(0)), None);
        assert_eq!(compute_download_percent(42, None), None);
    }

    #[test]
    fn find_windows_x64_asset_url_falls_back_to_rolling_release() {
        let releases = vec![
            serde_json::json!({
                "tag_name": "v1.9.6",
                "assets": []
            }),
            serde_json::json!({
                "tag_name": "b5907",
                "assets": [
                    {
                        "name": "whisper-cublas-bin-x64.zip",
                        "browser_download_url": "https://example.com/cublas.zip"
                    },
                    {
                        "name": "whisper-bin-x64.zip",
                        "browser_download_url": "https://github.com/ggml-org/whisper.cpp/releases/download/b5907/whisper-bin-x64.zip"
                    }
                ]
            }),
        ];
        assert_eq!(
            find_windows_x64_asset_url(&releases).as_deref(),
            Some("https://github.com/ggml-org/whisper.cpp/releases/download/b5907/whisper-bin-x64.zip")
        );
        assert_eq!(find_windows_x64_asset_url(&[]), None);
    }

    #[test]
    fn should_skip_server_install_respects_force_flag() {
        let tmp = std::env::temp_dir().join(format!(
            "flowing-pen-skip-test-{}.bin",
            std::process::id()
        ));
        let _ = fs::remove_file(&tmp);
        assert!(!should_skip_server_install(&tmp, false));
        fs::write(&tmp, b"ok").expect("write temp file");
        assert!(should_skip_server_install(&tmp, false));
        assert!(!should_skip_server_install(&tmp, true));
        let _ = fs::remove_file(&tmp);
    }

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
    fn model_filename_and_normalize_fallback_to_base_en() {
        assert_eq!(model_filename("tiny.en"), Some("ggml-tiny.en.bin"));
        assert_eq!(model_filename("base.en"), Some("ggml-base.en.bin"));
        assert_eq!(model_filename("small.en"), Some("ggml-small.en.bin"));
        assert_eq!(model_filename("unknown"), None);
        assert_eq!(normalize_local_whisper_model("tiny.en"), "tiny.en");
        assert_eq!(normalize_local_whisper_model("small.en"), "small.en");
        assert_eq!(normalize_local_whisper_model("unknown-model"), "base.en");
        assert_eq!(normalize_local_whisper_model(""), "base.en");
    }

    #[test]
    fn clamp_local_whisper_port_enforces_unprivileged_range() {
        assert_eq!(clamp_local_whisper_port(0), 1024);
        assert_eq!(clamp_local_whisper_port(80), 1024);
        assert_eq!(clamp_local_whisper_port(8178), 8178);
        assert_eq!(clamp_local_whisper_port(65535), 65535);
    }
}
