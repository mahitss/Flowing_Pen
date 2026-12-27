use anyhow::{bail, Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, StreamConfig};
use hound::{SampleFormat as HoundSampleFormat, WavSpec, WavWriter};
use std::io::Cursor;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

pub const TARGET_SAMPLE_RATE: u32 = 16_000;
pub const TARGET_CHANNELS: u16 = 1;
pub const TARGET_BITS_PER_SAMPLE: u16 = 16;

/// Interval between emitted live RMS level updates (~12.5 Hz).
const LEVEL_EMIT_INTERVAL: Duration = Duration::from_millis(80);
/// Typical speech RMS ceiling used to normalize levels into `0.0..=1.0`.
const RMS_FULL_SCALE: f32 = 0.25;
/// Conservative peak-RMS threshold below which a recording is treated as silent / no mic input.
pub const SILENCE_RMS_THRESHOLD: f32 = 0.005;
/// Speech RMS threshold used to arm and reset Toggle-mode VAD silence auto-stop.
pub const VAD_SPEECH_RMS_THRESHOLD: f32 = 0.015;

/// Lightweight VAD silence tracker for Toggle-mode hands-free auto-stop.
/// Does NOT trigger until speech has been observed at least once, and resets
/// whenever speech resumes.
#[derive(Debug, Clone)]
pub struct SilenceTracker {
    threshold_rms: f32,
    silence_timeout_ms: u64,
    speech_detected: bool,
    silence_accum_ms: u64,
}

impl SilenceTracker {
    pub fn new(threshold_rms: f32, silence_timeout_ms: u64) -> Self {
        Self {
            threshold_rms,
            silence_timeout_ms,
            speech_detected: false,
            silence_accum_ms: 0,
        }
    }

    /// Feeds the latest frame RMS and elapsed milliseconds since the previous tick.
    /// Returns `true` when speech was previously detected and continuous silence
    /// has reached or exceeded `silence_timeout_ms`.
    pub fn observe(&mut self, rms: f32, dt_ms: u64) -> bool {
        if rms.is_finite() && rms >= self.threshold_rms {
            self.speech_detected = true;
            self.silence_accum_ms = 0;
            return false;
        }
        if !self.speech_detected {
            return false;
        }
        self.silence_accum_ms = self.silence_accum_ms.saturating_add(dt_ms);
        self.silence_accum_ms >= self.silence_timeout_ms
    }

    pub fn reset(&mut self) {
        self.speech_detected = false;
        self.silence_accum_ms = 0;
    }

    pub fn speech_detected(&self) -> bool {
        self.speech_detected
    }
}

/// Short, synthesized in-memory feedback tones for recording state transitions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioCue {
    Start,
    Stop,
    Cancel,
    Success,
}

/// Generates mono `f32` PCM samples in `[-1.0, 1.0]` with smooth fade-in/out envelopes.
pub fn generate_cue_samples(cue: AudioCue, sample_rate: u32) -> Vec<f32> {
    if sample_rate == 0 {
        return Vec::new();
    }
    let (start_hz, end_hz, duration_ms, peak_gain) = match cue {
        AudioCue::Start => (520.0f32, 780.0f32, 70u32, 0.14f32),
        AudioCue::Stop => (420.0f32, 320.0f32, 45u32, 0.12f32),
        AudioCue::Cancel => (480.0f32, 240.0f32, 80u32, 0.11f32),
        AudioCue::Success => (880.0f32, 980.0f32, 55u32, 0.10f32),
    };

    let count = ((sample_rate as u64 * duration_ms as u64) / 1000).max(1) as usize;
    let fade_samples = (count / 6).max(1);
    let mut phase = 0.0f32;
    let mut out = Vec::with_capacity(count);

    for i in 0..count {
        let t = i as f32 / count.max(1) as f32;
        let freq = start_hz + (end_hz - start_hz) * t;
        phase += 2.0 * std::f32::consts::PI * freq / sample_rate as f32;

        let fade_in = (i as f32 / fade_samples as f32).min(1.0);
        let fade_out = ((count.saturating_sub(i)) as f32 / fade_samples as f32).min(1.0);
        let env = fade_in.min(fade_out);

        let sample = (phase.sin() * peak_gain * env).clamp(-1.0, 1.0);
        out.push(sample);
    }

    out
}

/// Plays a short synthesized cue asynchronously without blocking the caller.
/// Silently ignores missing output devices or playback errors.
pub fn play_audio_cue(cue: AudioCue) {
    let _ = thread::Builder::new()
        .name("flowing-pen-cue".to_string())
        .spawn(move || {
            let host = cpal::default_host();
            let Some(device) = host.default_output_device() else {
                return;
            };
            let Ok(supported) = device.default_output_config() else {
                return;
            };
            let format = supported.sample_format();
            let stream_config: StreamConfig = supported.into();
            let channels = stream_config.channels as usize;
            let sample_rate = stream_config.sample_rate.0;
            let samples = Arc::new(generate_cue_samples(cue, sample_rate));
            if samples.is_empty() || channels == 0 {
                return;
            }
            let duration_ms = ((samples.len() as u64 * 1000) / sample_rate.max(1) as u64) + 35;
            let pos = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let err_fn = |_| {};

            let stream = match format {
                SampleFormat::F32 => {
                    let s = Arc::clone(&samples);
                    let p = Arc::clone(&pos);
                    device.build_output_stream(
                        &stream_config,
                        move |out: &mut [f32], _| {
                            for frame in out.chunks_mut(channels) {
                                let idx = p.fetch_add(1, Ordering::Relaxed);
                                let val = s.get(idx).copied().unwrap_or(0.0);
                                frame.fill(val);
                            }
                        },
                        err_fn,
                        None,
                    )
                }
                SampleFormat::I16 => {
                    let s = Arc::clone(&samples);
                    let p = Arc::clone(&pos);
                    device.build_output_stream(
                        &stream_config,
                        move |out: &mut [i16], _| {
                            for frame in out.chunks_mut(channels) {
                                let idx = p.fetch_add(1, Ordering::Relaxed);
                                let val =
                                    (s.get(idx).copied().unwrap_or(0.0) * i16::MAX as f32) as i16;
                                frame.fill(val);
                            }
                        },
                        err_fn,
                        None,
                    )
                }
                SampleFormat::U16 => {
                    let s = Arc::clone(&samples);
                    let p = Arc::clone(&pos);
                    device.build_output_stream(
                        &stream_config,
                        move |out: &mut [u16], _| {
                            for frame in out.chunks_mut(channels) {
                                let idx = p.fetch_add(1, Ordering::Relaxed);
                                let f = s.get(idx).copied().unwrap_or(0.0);
                                let val = ((f * 0.5 + 0.5) * u16::MAX as f32) as u16;
                                frame.fill(val);
                            }
                        },
                        err_fn,
                        None,
                    )
                }
                _ => return,
            };

            if let Ok(stream) = stream {
                if stream.play().is_ok() {
                    thread::sleep(Duration::from_millis(duration_ms));
                }
                drop(stream);
            }
        });
}

/// Non-secret metadata returned alongside the in-memory WAV bytes for diagnostics.
#[derive(Debug, Clone)]
pub struct AudioCaptureResult {
    pub wav_bytes: Vec<u8>,
    pub device_name: String,
    pub input_sample_rate: u32,
    pub input_channels: usize,
    pub sample_format: String,
    pub captured_samples: usize,
    pub peak: f32,
    pub rms: f32,
    pub peak_rms: f32,
}

/// Returns `true` when the highest RMS energy observed during recording is below
/// `SILENCE_RMS_THRESHOLD` (indicating muted/dead mic input).
pub fn is_silent_recording(peak_rms: f32) -> bool {
    !peak_rms.is_finite() || peak_rms < SILENCE_RMS_THRESHOLD
}

fn update_max_f32(target: &AtomicU32, value: f32) {
    if !value.is_finite() {
        return;
    }
    let mut current = target.load(Ordering::Relaxed);
    while value > f32::from_bits(current) {
        match target.compare_exchange_weak(
            current,
            value.to_bits(),
            Ordering::Relaxed,
            Ordering::Relaxed,
        ) {
            Ok(_) => break,
            Err(observed) => current = observed,
        }
    }
}

/// Computes `(peak, rms)` amplitude over normalized `f32` audio samples.
pub fn compute_amplitude_stats(samples: &[f32]) -> (f32, f32) {
    if samples.is_empty() {
        return (0.0, 0.0);
    }
    let mut peak = 0.0f32;
    let mut sum_sq = 0.0f64;
    for &s in samples {
        let abs = s.abs();
        if abs > peak {
            peak = abs;
        }
        sum_sq += (s as f64) * (s as f64);
    }
    let rms = (sum_sq / samples.len() as f64).sqrt() as f32;
    (peak, rms)
}

/// Classifies a normalized peak microphone level (`0.0..=1.0`) into an actionable
/// signal hint: `"silent"`, `"quiet"`, `"good"`, or `"clipping"`.
pub fn classify_mic_peak(peak: f32) -> &'static str {
    if !peak.is_finite() || peak < 0.01 {
        "silent"
    } else if peak < 0.08 {
        "quiet"
    } else if peak < 0.90 {
        "good"
    } else {
        "clipping"
    }
}

/// Normalizes a raw RMS amplitude into a UI-friendly `0.0..=1.0` meter value.
pub fn normalize_rms_level(rms: f32) -> f32 {
    if !rms.is_finite() || rms <= 0.0 {
        return 0.0;
    }
    (rms / RMS_FULL_SCALE).sqrt().clamp(0.0, 1.0)
}

/// Returns deduplicated, sorted names of available microphone input devices.
pub fn list_input_devices() -> Vec<String> {
    let host = cpal::default_host();
    let Ok(devices) = host.input_devices() else {
        return Vec::new();
    };
    let mut names: Vec<String> = devices
        .filter_map(|d| d.name().ok())
        .map(|n| n.trim().to_string())
        .filter(|n| !n.is_empty())
        .collect();
    names.sort_by_key(|n| n.to_ascii_lowercase());
    names.dedup();
    names
}

/// Resolves whether a preferred input device name exists among currently available devices.
/// Returns `None` if no preference is set or the preferred device is missing/disconnected
/// (caller should fall back to `host.default_input_device()`).
pub fn resolve_preferred_device_name(
    preferred: Option<&str>,
    available: &[String],
) -> Option<String> {
    let wanted = preferred?.trim();
    if wanted.is_empty() {
        return None;
    }
    available
        .iter()
        .find(|name| name.trim() == wanted)
        .cloned()
}

/// Active in-memory recording session.
///
/// The `cpal::Stream` lives on a dedicated background thread so `AudioRecorder`
/// remains `Send + Sync + 'static` for Tauri managed state.
/// Zero temporary files are ever written to disk.
pub struct AudioRecorder {
    stop_flag: Arc<AtomicBool>,
    cancel_flag: Arc<AtomicBool>,
    handle: Option<JoinHandle<Result<AudioCaptureResult>>>,
}

impl AudioRecorder {
    /// Starts capturing microphone audio into memory up to `max_record_seconds`.
    pub fn start(max_record_seconds: u64) -> Result<Self> {
        Self::start_with_device_and_level_callback(max_record_seconds, None, |_| {})
    }

    /// Starts capturing microphone audio into memory and invokes `on_level` at ~25 Hz
    /// with a normalized RMS level clamped to `0.0..=1.0`. Never passes raw audio bytes.
    pub fn start_with_level_callback<F>(max_record_seconds: u64, on_level: F) -> Result<Self>
    where
        F: Fn(f32) + Send + 'static,
    {
        Self::start_with_device_and_level_callback(max_record_seconds, None, on_level)
    }

    /// Starts capturing microphone audio from `preferred_device` (falling back to the
    /// system default input device if `None` or unavailable) and invokes `on_level` at ~12.5 Hz.
    pub fn start_with_device_and_level_callback<F>(
        max_record_seconds: u64,
        preferred_device: Option<String>,
        on_level: F,
    ) -> Result<Self>
    where
        F: Fn(f32) + Send + 'static,
    {
        Self::start_with_options(max_record_seconds, preferred_device, None, on_level, || {})
    }

    /// Starts capturing microphone audio with optional Toggle-mode VAD silence auto-stop.
    pub fn start_with_options<F, A>(
        max_record_seconds: u64,
        preferred_device: Option<String>,
        vad_silence_ms: Option<u64>,
        on_level: F,
        on_auto_stop: A,
    ) -> Result<Self>
    where
        F: Fn(f32) + Send + 'static,
        A: FnOnce() + Send + 'static,
    {
        let stop_flag = Arc::new(AtomicBool::new(false));
        let cancel_flag = Arc::new(AtomicBool::new(false));
        let stop_clone = Arc::clone(&stop_flag);
        let cancel_clone = Arc::clone(&cancel_flag);
        let (ready_tx, ready_rx) = std::sync::mpsc::channel::<Result<()>>();

        let handle = thread::Builder::new()
            .name("flowing-pen-audio".to_string())
            .spawn(move || {
                capture_loop(
                    max_record_seconds,
                    preferred_device,
                    vad_silence_ms,
                    stop_clone,
                    cancel_clone,
                    ready_tx,
                    on_level,
                    on_auto_stop,
                )
            })
            .context("Failed to spawn audio capture thread")?;

        // Wait until the input stream is initialized (or reports an error).
        match ready_rx.recv() {
            Ok(Ok(())) => Ok(Self {
                stop_flag,
                cancel_flag,
                handle: Some(handle),
            }),
            Ok(Err(err)) => {
                let _ = handle.join();
                Err(err)
            }
            Err(_) => {
                let _ = handle.join();
                bail!("Audio capture thread exited unexpectedly during startup")
            }
        }
    }

    /// Stops recording and returns the encoded in-memory 16 kHz mono PCM WAV bytes
    /// plus non-secret capture statistics.
    pub fn stop(mut self) -> Result<AudioCaptureResult> {
        self.stop_flag.store(true, Ordering::SeqCst);
        let handle = self.handle.take().context("Recorder handle missing")?;
        handle
            .join()
            .map_err(|_| anyhow::anyhow!("Audio capture thread panicked"))?
    }

    /// Cancels recording and discards any buffered audio samples in memory.
    pub fn cancel(mut self) {
        self.cancel_flag.store(true, Ordering::SeqCst);
        self.stop_flag.store(true, Ordering::SeqCst);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for AudioRecorder {
    fn drop(&mut self) {
        self.cancel_flag.store(true, Ordering::SeqCst);
        self.stop_flag.store(true, Ordering::SeqCst);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn select_input_device(host: &cpal::Host, preferred: Option<&str>) -> Option<cpal::Device> {
    if let Some(wanted) = preferred.map(str::trim).filter(|s| !s.is_empty()) {
        if let Ok(devices) = host.input_devices() {
            for device in devices {
                if device.name().ok().as_deref().map(str::trim) == Some(wanted) {
                    return Some(device);
                }
            }
        }
    }
    host.default_input_device()
}

fn capture_loop<F, A>(
    max_record_seconds: u64,
    preferred_device: Option<String>,
    vad_silence_ms: Option<u64>,
    stop_flag: Arc<AtomicBool>,
    cancel_flag: Arc<AtomicBool>,
    ready_tx: std::sync::mpsc::Sender<Result<()>>,
    on_level: F,
    on_auto_stop: A,
) -> Result<AudioCaptureResult>
where
    F: Fn(f32) + Send + 'static,
    A: FnOnce() + Send + 'static,
{
    let host = cpal::default_host();
    let device = match select_input_device(&host, preferred_device.as_deref()) {
        Some(d) => d,
        None => {
            let err = anyhow::anyhow!("No microphone input device found");
            let _ = ready_tx.send(Err(anyhow::anyhow!("{err}")));
            return Err(err);
        }
    };

    let device_name = device.name().unwrap_or_else(|_| "unknown".to_string());

    let supported_config = match device.default_input_config() {
        Ok(cfg) => cfg,
        Err(err) => {
            let wrapped = anyhow::anyhow!(err).context("Failed to get default input config");
            let _ = ready_tx.send(Err(anyhow::anyhow!("{wrapped}")));
            return Err(wrapped);
        }
    };

    let sample_format = supported_config.sample_format();
    let sample_format_str = format!("{sample_format:?}");
    let stream_config: StreamConfig = supported_config.into();
    let input_channels = stream_config.channels as usize;
    let input_sample_rate = stream_config.sample_rate.0;

    let max_input_frames = input_sample_rate as usize * max_record_seconds.max(1) as usize;
    let max_input_samples = max_input_frames.saturating_mul(input_channels.max(1));
    let buffer: Arc<Mutex<Vec<f32>>> = Arc::new(Mutex::new(Vec::new()));
    let buffer_cb = Arc::clone(&buffer);
    let stop_cb = Arc::clone(&stop_flag);
    let latest_level_bits = Arc::new(AtomicU32::new(0.0f32.to_bits()));
    let latest_level_cb = Arc::clone(&latest_level_bits);
    let latest_rms_bits = Arc::new(AtomicU32::new(0.0f32.to_bits()));
    let latest_rms_cb = Arc::clone(&latest_rms_bits);
    let peak_rms_bits = Arc::new(AtomicU32::new(0.0f32.to_bits()));
    let peak_rms_cb = Arc::clone(&peak_rms_bits);

    let err_fn = |err| {
        #[cfg(debug_assertions)]
        eprintln!("Audio input stream error: {err}");
        #[cfg(not(debug_assertions))]
        let _ = err;
    };

    let stream = match sample_format {
        SampleFormat::F32 => device.build_input_stream(
            &stream_config,
            move |data: &[f32], _| {
                let (_, rms) = compute_amplitude_stats(data);
                update_max_f32(&peak_rms_cb, rms);
                latest_rms_cb.store(rms.to_bits(), Ordering::Relaxed);
                latest_level_cb.store(normalize_rms_level(rms).to_bits(), Ordering::Relaxed);
                push_samples(&buffer_cb, &stop_cb, max_input_samples, data.iter().copied());
            },
            err_fn,
            None,
        ),
        SampleFormat::I16 => device.build_input_stream(
            &stream_config,
            move |data: &[i16], _| {
                let normalized: Vec<f32> =
                    data.iter().map(|&s| s as f32 / i16::MAX as f32).collect();
                let (_, rms) = compute_amplitude_stats(&normalized);
                update_max_f32(&peak_rms_cb, rms);
                latest_rms_cb.store(rms.to_bits(), Ordering::Relaxed);
                latest_level_cb.store(normalize_rms_level(rms).to_bits(), Ordering::Relaxed);
                push_samples(&buffer_cb, &stop_cb, max_input_samples, normalized.into_iter());
            },
            err_fn,
            None,
        ),
        SampleFormat::U16 => device.build_input_stream(
            &stream_config,
            move |data: &[u16], _| {
                let normalized: Vec<f32> = data
                    .iter()
                    .map(|&s| (s as f32 - u16::MAX as f32 / 2.0) / (u16::MAX as f32 / 2.0))
                    .collect();
                let (_, rms) = compute_amplitude_stats(&normalized);
                update_max_f32(&peak_rms_cb, rms);
                latest_rms_cb.store(rms.to_bits(), Ordering::Relaxed);
                latest_level_cb.store(normalize_rms_level(rms).to_bits(), Ordering::Relaxed);
                push_samples(&buffer_cb, &stop_cb, max_input_samples, normalized.into_iter());
            },
            err_fn,
            None,
        ),
        other => {
            let err = anyhow::anyhow!("Unsupported audio sample format: {other:?}");
            let _ = ready_tx.send(Err(anyhow::anyhow!("{err}")));
            return Err(err);
        }
    };

    let stream = match stream {
        Ok(s) => s,
        Err(err) => {
            let wrapped = anyhow::anyhow!(err).context("Failed to build audio input stream");
            let _ = ready_tx.send(Err(anyhow::anyhow!("{wrapped}")));
            return Err(wrapped);
        }
    };

    if let Err(err) = stream.play() {
        let wrapped = anyhow::anyhow!(err).context("Failed to start audio input stream");
        let _ = ready_tx.send(Err(anyhow::anyhow!("{wrapped}")));
        return Err(wrapped);
    }

    let _ = ready_tx.send(Ok(()));

    let mut tracker = vad_silence_ms.map(|ms| SilenceTracker::new(VAD_SPEECH_RMS_THRESHOLD, ms));
    let mut auto_stop_cb = Some(on_auto_stop);
    let tick_ms = LEVEL_EMIT_INTERVAL.as_millis() as u64;

    while !stop_flag.load(Ordering::SeqCst) {
        thread::sleep(LEVEL_EMIT_INTERVAL);
        if stop_flag.load(Ordering::Relaxed) {
            break;
        }
        let level = f32::from_bits(latest_level_bits.load(Ordering::Relaxed));
        on_level(level.clamp(0.0, 1.0));

        if let Some(ref mut vad) = tracker {
            let rms = f32::from_bits(latest_rms_bits.load(Ordering::Relaxed));
            if vad.observe(rms, tick_ms) {
                if let Some(cb) = auto_stop_cb.take() {
                    cb();
                }
                break;
            }
        }
    }

    on_level(0.0);
    drop(stream);

    let captured = {
        let mut guard = buffer
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        std::mem::take(&mut *guard)
    };

    if cancel_flag.load(Ordering::SeqCst) {
        drop(captured);
        bail!("Recording cancelled");
    }

    if captured.is_empty() {
        bail!("No audio samples were captured from microphone '{device_name}'");
    }

    let (peak, rms) = compute_amplitude_stats(&captured);
    let captured_samples = captured.len();

    let mono_16k = resample_to_mono_16k(&captured, input_channels, input_sample_rate);
    if mono_16k.is_empty() {
        bail!("Resampled audio buffer is empty for microphone '{device_name}'");
    }

    let max_output_samples = TARGET_SAMPLE_RATE as usize * max_record_seconds.max(1) as usize;
    let capped = if mono_16k.len() > max_output_samples {
        &mono_16k[..max_output_samples]
    } else {
        &mono_16k[..]
    };

    let peak_rms = f32::from_bits(peak_rms_bits.load(Ordering::Relaxed)).max(rms);

    let wav_bytes = encode_wav_pcm16_mono(capped, TARGET_SAMPLE_RATE)?;
    Ok(AudioCaptureResult {
        wav_bytes,
        device_name,
        input_sample_rate,
        input_channels,
        sample_format: sample_format_str,
        captured_samples,
        peak,
        rms,
        peak_rms,
    })
}

fn push_samples(
    buffer: &Arc<Mutex<Vec<f32>>>,
    stop_flag: &Arc<AtomicBool>,
    max_input_samples: usize,
    samples: impl Iterator<Item = f32>,
) {
    if stop_flag.load(Ordering::Relaxed) {
        return;
    }
    let mut guard = match buffer.lock() {
        Ok(g) => g,
        Err(_) => return,
    };
    if guard.len() >= max_input_samples {
        stop_flag.store(true, Ordering::SeqCst);
        return;
    }
    let remaining = max_input_samples - guard.len();
    guard.extend(samples.take(remaining));
    if guard.len() >= max_input_samples {
        stop_flag.store(true, Ordering::SeqCst);
    }
}

/// Converts interleaved f32 samples into mono 16 kHz i16 PCM using linear interpolation.
pub fn resample_to_mono_16k(interleaved: &[f32], channels: usize, input_rate: u32) -> Vec<i16> {
    if interleaved.is_empty() || channels == 0 || input_rate == 0 {
        return Vec::new();
    }

    let frame_count = interleaved.len() / channels;
    if frame_count == 0 {
        return Vec::new();
    }

    let mut mono = Vec::with_capacity(frame_count);
    for frame in 0..frame_count {
        let base = frame * channels;
        let mut sum = 0.0f32;
        for ch in 0..channels {
            sum += interleaved[base + ch];
        }
        mono.push((sum / channels as f32).clamp(-1.0, 1.0));
    }

    if input_rate == TARGET_SAMPLE_RATE {
        return mono
            .into_iter()
            .map(|s| (s * i16::MAX as f32) as i16)
            .collect();
    }

    let ratio = input_rate as f64 / TARGET_SAMPLE_RATE as f64;
    let out_len = ((mono.len() as f64) / ratio).round().max(1.0) as usize;
    let mut out = Vec::with_capacity(out_len);

    for i in 0..out_len {
        let src_pos = i as f64 * ratio;
        let idx = src_pos.floor() as usize;
        if idx >= mono.len() - 1 {
            out.push((mono[mono.len() - 1] * i16::MAX as f32) as i16);
        } else {
            let frac = (src_pos - idx as f64) as f32;
            let sample = mono[idx] * (1.0 - frac) + mono[idx + 1] * frac;
            out.push((sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16);
        }
    }

    out
}

/// Encodes mono 16-bit PCM samples into an in-memory WAV buffer (`Cursor<Vec<u8>>`).
/// Writes zero temporary files to disk.
pub fn encode_wav_pcm16_mono(samples: &[i16], sample_rate: u32) -> Result<Vec<u8>> {
    let spec = WavSpec {
        channels: TARGET_CHANNELS,
        sample_rate,
        bits_per_sample: TARGET_BITS_PER_SAMPLE,
        sample_format: HoundSampleFormat::Int,
    };

    let mut cursor = Cursor::new(Vec::<u8>::new());
    {
        let mut writer =
            WavWriter::new(&mut cursor, spec).context("Failed to create in-memory WAV writer")?;
        for &sample in samples {
            writer
                .write_sample(sample)
                .context("Failed to write PCM sample to in-memory WAV")?;
        }
        writer
            .finalize()
            .context("Failed to finalize in-memory WAV header")?;
    }

    Ok(cursor.into_inner())
}

/// Toggles system media mute on Windows using `VK_VOLUME_MUTE` via `enigo`.
/// Safe no-op on non-Windows targets or if synthetic input fails.
#[cfg(windows)]
pub fn toggle_system_mute() {
    use enigo::{Direction, Enigo, Key, Keyboard, Settings};
    if let Ok(mut enigo) = Enigo::new(&Settings::default()) {
        let _ = enigo.key(Key::VolumeMute, Direction::Click);
    }
}

#[cfg(not(windows))]
pub fn toggle_system_mute() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_wav_produces_valid_header_and_bytes() {
        let samples: Vec<i16> = (0..1600).map(|i| ((i % 200) as i16 - 100) * 100).collect();
        let wav_bytes = encode_wav_pcm16_mono(&samples, TARGET_SAMPLE_RATE)
            .expect("WAV encoding should succeed");

        assert!(wav_bytes.len() > 44);
        assert_eq!(&wav_bytes[0..4], b"RIFF");
        assert_eq!(&wav_bytes[8..12], b"WAVE");

        let reader =
            hound::WavReader::new(Cursor::new(wav_bytes)).expect("hound should parse encoded WAV");
        let spec = reader.spec();
        assert_eq!(spec.channels, 1);
        assert_eq!(spec.sample_rate, 16_000);
        assert_eq!(spec.bits_per_sample, 16);
        assert_eq!(reader.len(), 1600);
    }

    #[test]
    fn resample_downmixes_stereo_48k_to_mono_16k() {
        // 480 stereo frames (10 ms at 48 kHz) -> ~160 mono frames at 16 kHz.
        let interleaved: Vec<f32> = vec![0.5; 480 * 2];
        let out = resample_to_mono_16k(&interleaved, 2, 48_000);
        assert_eq!(out.len(), 160);
        assert!(out[0] > 15_000 && out[0] < 17_000);
    }

    #[test]
    fn compute_amplitude_stats_handles_silence_and_signal() {
        assert_eq!(compute_amplitude_stats(&[]), (0.0, 0.0));
        assert_eq!(compute_amplitude_stats(&[0.0, 0.0, 0.0]), (0.0, 0.0));
        let (peak, rms) = compute_amplitude_stats(&[0.5, -0.5, 0.5, -0.5]);
        assert!((peak - 0.5).abs() < 1e-6);
        assert!((rms - 0.5).abs() < 1e-6);
    }

    #[test]
    fn normalize_rms_level_clamps_to_unit_range() {
        assert_eq!(normalize_rms_level(0.0), 0.0);
        assert_eq!(normalize_rms_level(-0.1), 0.0);
        assert_eq!(normalize_rms_level(f32::NAN), 0.0);
        assert_eq!(normalize_rms_level(f32::INFINITY), 0.0);
        assert!((normalize_rms_level(0.0625) - 0.5).abs() < 1e-5);
        assert_eq!(normalize_rms_level(0.25), 1.0);
        assert_eq!(normalize_rms_level(2.0), 1.0);
    }

    #[test]
    fn resolve_preferred_device_falls_back_when_missing() {
        let available = vec![
            "Built-in Mic".to_string(),
            "USB Headset".to_string(),
        ];

        assert_eq!(resolve_preferred_device_name(None, &available), None);
        assert_eq!(resolve_preferred_device_name(Some(""), &available), None);
        assert_eq!(resolve_preferred_device_name(Some("   "), &available), None);
        assert_eq!(
            resolve_preferred_device_name(Some("USB Headset"), &available),
            Some("USB Headset".to_string())
        );
        assert_eq!(
            resolve_preferred_device_name(Some("Unplugged Mic"), &available),
            None
        );
    }

    #[test]
    fn list_input_devices_is_deduplicated_and_sorted() {
        let devices = list_input_devices();
        let mut sorted = devices.clone();
        sorted.sort_by_key(|n| n.to_ascii_lowercase());
        sorted.dedup();
        assert_eq!(devices, sorted);
    }

    #[test]
    fn is_silent_recording_respects_threshold() {
        assert!(is_silent_recording(0.0));
        assert!(is_silent_recording(0.001));
        assert!(is_silent_recording(SILENCE_RMS_THRESHOLD - 0.0001));
        assert!(is_silent_recording(f32::NAN));
        assert!(!is_silent_recording(SILENCE_RMS_THRESHOLD));
        assert!(!is_silent_recording(0.02));
        assert!(!is_silent_recording(0.15));
    }

    #[test]
    fn generate_cue_samples_produces_bounded_non_empty_pcm() {
        for cue in [
            AudioCue::Start,
            AudioCue::Stop,
            AudioCue::Cancel,
            AudioCue::Success,
        ] {
            let samples = generate_cue_samples(cue, 48_000);
            assert!(!samples.is_empty());
            assert!(samples.iter().all(|s| s.is_finite() && (-1.0..=1.0).contains(s)));
            // Envelope starts near zero to prevent clicks.
            assert!(samples[0].abs() < 1e-4);
        }
        assert!(generate_cue_samples(AudioCue::Start, 0).is_empty());
    }

    #[test]
    fn silence_tracker_requires_speech_resets_and_triggers_on_timeout() {
        let mut tracker = SilenceTracker::new(0.015, 1800);

        // Long silence before any speech must NOT trigger auto-stop.
        assert!(!tracker.observe(0.002, 5000));
        assert!(!tracker.speech_detected());

        // Speech arms the tracker.
        assert!(!tracker.observe(0.04, 80));
        assert!(tracker.speech_detected());

        // Partial silence below timeout does not trigger.
        assert!(!tracker.observe(0.002, 1000));

        // Resuming speech resets the accumulated silence timer.
        assert!(!tracker.observe(0.03, 80));
        assert!(!tracker.observe(0.002, 1700));

        // Crossing timeout triggers auto-stop.
        assert!(tracker.observe(0.002, 100));

        // Reset disarms the tracker cleanly.
        tracker.reset();
        assert!(!tracker.speech_detected());
        assert!(!tracker.observe(0.001, 5000));
    }

    #[test]
    fn classify_mic_peak_thresholds() {
        assert_eq!(classify_mic_peak(f32::NAN), "silent");
        assert_eq!(classify_mic_peak(-0.1), "silent");
        assert_eq!(classify_mic_peak(0.0), "silent");
        assert_eq!(classify_mic_peak(0.009), "silent");
        assert_eq!(classify_mic_peak(0.01), "quiet");
        assert_eq!(classify_mic_peak(0.079), "quiet");
        assert_eq!(classify_mic_peak(0.08), "good");
        assert_eq!(classify_mic_peak(0.5), "good");
        assert_eq!(classify_mic_peak(0.899), "good");
        assert_eq!(classify_mic_peak(0.90), "clipping");
        assert_eq!(classify_mic_peak(1.0), "clipping");
    }
}
