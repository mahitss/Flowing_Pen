import { useEffect, useState } from "react";
import {
  DEFAULT_CONFIG,
  getConfig,
  getPipelineState,
  isTauriRuntime,
  onAudioLevel,
  onConfigUpdated,
  onPipelineStateChanged,
  onPipelineSuccess,
  openSettings,
  toggleDictationFromUi,
  type PipelineState,
} from "../lib/tauri";

const BAR_WEIGHTS = [0.5, 0.82, 1.0, 0.82, 0.5];
const PROCESSING_BAR_HEIGHTS = [5, 7, 9, 7, 5];

function MicIcon() {
  return (
    <svg
      viewBox="0 0 16 16"
      fill="none"
      className="h-[11px] w-[11px]"
      aria-hidden="true"
    >
      <rect
        x="5.5"
        y="1.75"
        width="5"
        height="8.25"
        rx="2.5"
        fill="currentColor"
      />
      <path
        d="M3.5 7.5a4.5 4.5 0 0 0 9 0M8 12v2.25M5.75 14.25h4.5"
        stroke="currentColor"
        strokeWidth="1.35"
        strokeLinecap="round"
      />
    </svg>
  );
}

export function DockPill() {
  const [state, setState] = useState<PipelineState>("Idle");
  const [level, setLevel] = useState(0);
  const [copiedFallback, setCopiedFallback] = useState(false);
  const [hotkey, setHotkey] = useState(DEFAULT_CONFIG.hotkey);

  useEffect(() => {
    if (!isTauriRuntime()) return;
    let disposed = false;
    let unlistenState: (() => void) | null = null;
    let unlistenLevel: (() => void) | null = null;
    let unlistenSuccess: (() => void) | null = null;
    let unlistenConfig: (() => void) | null = null;
    let copiedTimer: number | null = null;

    void getPipelineState()
      .then((current) => {
        if (!disposed) setState(current);
      })
      .catch(() => {});

    void getConfig()
      .then((cfg) => {
        if (!disposed && cfg.hotkey?.trim()) {
          setHotkey(cfg.hotkey.trim());
        }
      })
      .catch(() => {});

    void onConfigUpdated((cfg) => {
      if (!disposed && cfg.hotkey?.trim()) {
        setHotkey(cfg.hotkey.trim());
      }
    })
      .then((fn) => {
        if (disposed) {
          fn();
        } else {
          unlistenConfig = fn;
        }
      })
      .catch(() => {});

    void onPipelineStateChanged((next) => {
      if (disposed) return;
      setState(next);
      if (next !== "Recording") {
        setLevel(0);
      }
    })
      .then((fn) => {
        if (disposed) {
          fn();
        } else {
          unlistenState = fn;
        }
      })
      .catch(() => {});

    void onAudioLevel((nextLevel) => {
      if (!disposed) setLevel(nextLevel);
    })
      .then((fn) => {
        if (disposed) {
          fn();
        } else {
          unlistenLevel = fn;
        }
      })
      .catch(() => {});

    void onPipelineSuccess((label) => {
      if (disposed) return;
      if (label === "copied_fallback") {
        setCopiedFallback(true);
        if (copiedTimer !== null) {
          window.clearTimeout(copiedTimer);
        }
        copiedTimer = window.setTimeout(() => {
          if (!disposed) setCopiedFallback(false);
        }, 1800);
      }
    })
      .then((fn) => {
        if (disposed) {
          fn();
        } else {
          unlistenSuccess = fn;
        }
      })
      .catch(() => {});

    return () => {
      disposed = true;
      if (copiedTimer !== null) window.clearTimeout(copiedTimer);
      unlistenState?.();
      unlistenLevel?.();
      unlistenSuccess?.();
      unlistenConfig?.();
    };
  }, []);

  const isRecording = state === "Recording";
  const isProcessing = state === "Processing";

  const tooltip = copiedFallback
    ? "Copied to clipboard (paste fallback)"
    : isRecording
      ? `Stop recording (${hotkey})`
      : isProcessing
        ? "Processing dictation"
        : `Dictate ${hotkey}`;

  const handleToggle = () => {
    if (isTauriRuntime()) void toggleDictationFromUi();
  };

  const handleOpenSettings = () => {
    if (isTauriRuntime()) void openSettings();
  };

  return (
    <div className="flex h-screen w-screen items-center justify-center bg-transparent select-none">
      <div
        title={tooltip}
        onDoubleClick={handleOpenSettings}
        onContextMenu={(e) => {
          e.preventDefault();
          handleOpenSettings();
        }}
        className={`group flex h-[26px] items-center justify-center rounded-full border backdrop-blur-md transition-all duration-150 ease-out ${
          copiedFallback
            ? "min-w-[64px] gap-1 border-emerald-400/80 bg-gradient-to-b from-emerald-500/95 to-emerald-700/95 px-2.5 shadow-[0_3px_12px_rgba(16,185,129,0.45),inset_0_1px_0_rgba(255,255,255,0.25)]"
            : isRecording
              ? "min-w-[64px] gap-[5px] border-rose-400/80 bg-gradient-to-b from-rose-500/95 to-rose-700/95 px-2 shadow-[0_3px_14px_rgba(244,63,94,0.45),inset_0_1px_0_rgba(255,255,255,0.28)]"
              : isProcessing
                ? "min-w-[58px] gap-[3px] border-amber-400/75 bg-gradient-to-b from-amber-500/90 to-amber-700/90 px-2 shadow-[0_3px_12px_rgba(245,158,11,0.4),inset_0_1px_0_rgba(255,255,255,0.22)]"
                : "gap-[5px] border-white/15 bg-gradient-to-b from-zinc-800/95 to-zinc-950/95 px-[4px] shadow-[0_3px_12px_rgba(0,0,0,0.6),inset_0_1px_0_rgba(255,255,255,0.12)] hover:border-white/35 hover:from-zinc-700/95 hover:to-zinc-900/95"
        }`}
      >
        {copiedFallback ? (
          <span className="text-[10px] font-semibold leading-none tracking-tight text-white">
            Copied
          </span>
        ) : isRecording ? (
          <>
            <button
              type="button"
              onClick={handleToggle}
              aria-label="Stop recording"
              className="flex h-[16px] w-[16px] items-center justify-center rounded-full bg-white/15 transition-colors hover:bg-white/25"
            >
              <span className="h-[6px] w-[6px] animate-pulse rounded-full bg-white" />
            </button>
            <button
              type="button"
              onClick={handleToggle}
              aria-label="Recording audio level"
              className="flex h-[18px] items-center justify-center gap-[2.5px]"
            >
              {BAR_WEIGHTS.map((weight, idx) => {
                const heightPx = Math.round(
                  4 + Math.min(1, Math.max(0, level * weight)) * 10,
                );
                return (
                  <span
                    key={idx}
                    style={{ height: `${heightPx}px` }}
                    className="w-[2px] rounded-full bg-white transition-[height] duration-75 ease-out"
                  />
                );
              })}
            </button>
          </>
        ) : isProcessing ? (
          <div
            aria-label="Processing dictation"
            className="flex h-[18px] items-center justify-center gap-[2.5px]"
          >
            {PROCESSING_BAR_HEIGHTS.map((heightPx, idx) => (
              <span
                key={idx}
                style={{ height: `${heightPx}px` }}
                className="w-[2px] animate-pulse rounded-full bg-amber-100/90"
              />
            ))}
          </div>
        ) : (
          <>
            <button
              type="button"
              onClick={handleToggle}
              aria-label={tooltip}
              title={tooltip}
              className="flex h-[18px] w-[18px] items-center justify-center rounded-full bg-white/10 text-zinc-100 transition-colors hover:bg-white/20 hover:text-white active:scale-95"
            >
              <MicIcon />
            </button>
            <button
              type="button"
              onClick={handleToggle}
              aria-label={`Quick record (${hotkey})`}
              title={tooltip}
              className="flex h-[16px] w-[16px] items-center justify-center rounded-full transition-colors hover:bg-white/10 active:scale-95"
            >
              <span className="h-[6px] w-[6px] rounded-full bg-zinc-500 transition-colors group-hover:bg-rose-400/90" />
            </button>
          </>
        )}
      </div>
    </div>
  );
}
