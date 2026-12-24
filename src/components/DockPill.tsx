import { useEffect, useState } from "react";
import {
  getPipelineState,
  isTauriRuntime,
  onAudioLevel,
  onPipelineStateChanged,
  onPipelineSuccess,
  openSettings,
  toggleRecording,
  type PipelineState,
} from "../lib/tauri";

const BAR_WEIGHTS = [0.5, 0.82, 1.0, 0.82, 0.5];
const IDLE_BAR_HEIGHTS = [4, 6, 8, 6, 4];

export function DockPill() {
  const [state, setState] = useState<PipelineState>("Idle");
  const [level, setLevel] = useState(0);
  const [copiedFallback, setCopiedFallback] = useState(false);

  useEffect(() => {
    if (!isTauriRuntime()) return;
    let disposed = false;
    let unlistenState: (() => void) | null = null;
    let unlistenLevel: (() => void) | null = null;
    let unlistenSuccess: (() => void) | null = null;
    let copiedTimer: number | null = null;

    void getPipelineState()
      .then((current) => {
        if (!disposed) setState(current);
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
    };
  }, []);

  const isRecording = state === "Recording";
  const isProcessing = state === "Processing";

  return (
    <div className="flex h-screen w-screen items-center justify-center bg-transparent">
      <button
        type="button"
        title={
          copiedFallback
            ? "Copied to clipboard (paste fallback)"
            : "Ctrl+Shift+Space · Click to dictate · Right-click for Settings"
        }
        aria-label={
          copiedFallback
            ? "Copied to clipboard"
            : isRecording
              ? "Stop recording"
              : isProcessing
                ? "Processing dictation"
                : "Start recording"
        }
        onClick={() => {
          if (isTauriRuntime()) void toggleRecording();
        }}
        onDoubleClick={() => {
          if (isTauriRuntime()) void openSettings();
        }}
        onContextMenu={(e) => {
          e.preventDefault();
          if (isTauriRuntime()) void openSettings();
        }}
        className={`group flex h-[18px] w-[48px] items-center justify-center gap-[2.5px] rounded-full border backdrop-blur-md transition-all duration-150 ease-out hover:h-[20px] hover:w-[52px] ${
          copiedFallback
            ? "border-emerald-400/80 bg-gradient-to-b from-emerald-500/95 to-emerald-700/95 shadow-[0_2px_12px_rgba(16,185,129,0.45)]"
            : isRecording
              ? "border-rose-400/80 bg-gradient-to-b from-rose-500/95 to-rose-700/95 shadow-[0_2px_12px_rgba(244,63,94,0.45),inset_0_1px_0_rgba(255,255,255,0.28)]"
              : isProcessing
                ? "border-amber-400/75 bg-gradient-to-b from-amber-500/90 to-amber-700/90 shadow-[0_2px_12px_rgba(245,158,11,0.4),inset_0_1px_0_rgba(255,255,255,0.22)]"
                : "border-white/20 bg-gradient-to-b from-zinc-800/95 to-zinc-950/95 shadow-[0_2px_10px_rgba(0,0,0,0.55),inset_0_1px_0_rgba(255,255,255,0.12)] hover:border-white/40 hover:from-zinc-700/95 hover:to-zinc-900/95"
        }`}
      >
        {copiedFallback ? (
          <span className="text-[9px] font-semibold leading-none text-white">
            Copied
          </span>
        ) : (
          BAR_WEIGHTS.map((weight, idx) => {
            const heightPx = isRecording
              ? Math.round(4 + Math.min(1, Math.max(0, level * weight)) * 9)
              : IDLE_BAR_HEIGHTS[idx];
            return (
              <span
                key={idx}
                style={{ height: `${heightPx}px` }}
                className={`w-[2px] rounded-full transition-[height,background-color] duration-75 ease-out ${
                  isRecording
                    ? "bg-white"
                    : isProcessing
                      ? "bg-amber-100/90"
                      : "bg-zinc-300/75 group-hover:bg-white"
                }`}
              />
            );
          })
        )}
      </button>
    </div>
  );
}
