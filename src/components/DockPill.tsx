import { useEffect, useState } from "react";
import {
  getPipelineState,
  isTauriRuntime,
  onPipelineStateChanged,
  openSettings,
  toggleRecording,
  type PipelineState,
} from "../lib/tauri";

export function DockPill() {
  const [state, setState] = useState<PipelineState>("Idle");

  useEffect(() => {
    if (!isTauriRuntime()) return;
    let disposed = false;
    let unlisten: (() => void) | null = null;

    void getPipelineState()
      .then((current) => {
        if (!disposed) setState(current);
      })
      .catch(() => {});

    void onPipelineStateChanged((next) => {
      if (!disposed) setState(next);
    })
      .then((fn) => {
        if (disposed) {
          fn();
        } else {
          unlisten = fn;
        }
      })
      .catch(() => {});

    return () => {
      disposed = true;
      unlisten?.();
    };
  }, []);

  const isRecording = state === "Recording";
  const isProcessing = state === "Processing";

  return (
    <div className="flex h-screen w-screen items-center justify-center bg-transparent">
      <button
        type="button"
        title="Ctrl+Shift+Space · Click to dictate · Right-click for Settings"
        aria-label={
          isRecording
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
        className={`group flex h-[18px] w-[48px] items-center justify-center gap-[3px] rounded-full border backdrop-blur-md transition-all duration-150 ease-out hover:h-[20px] hover:w-[52px] ${
          isRecording
            ? "border-rose-400/80 bg-gradient-to-b from-rose-500/95 to-rose-700/95 shadow-[0_2px_12px_rgba(244,63,94,0.45),inset_0_1px_0_rgba(255,255,255,0.28)]"
            : isProcessing
              ? "border-amber-400/75 bg-gradient-to-b from-amber-500/90 to-amber-700/90 shadow-[0_2px_12px_rgba(245,158,11,0.4),inset_0_1px_0_rgba(255,255,255,0.22)]"
              : "border-white/20 bg-gradient-to-b from-zinc-800/95 to-zinc-950/95 shadow-[0_2px_10px_rgba(0,0,0,0.55),inset_0_1px_0_rgba(255,255,255,0.12)] hover:border-white/40 hover:from-zinc-700/95 hover:to-zinc-900/95"
        }`}
      >
        <span
          className={`w-[2px] rounded-full transition-all duration-150 ease-out ${
            isRecording
              ? "h-[6px] animate-pulse bg-white"
              : isProcessing
                ? "h-[5px] bg-amber-100/90"
                : "h-[4px] bg-zinc-300/70 group-hover:h-[6px] group-hover:bg-white/90"
          }`}
        />
        <span
          className={`w-[2px] rounded-full transition-all duration-150 ease-out ${
            isRecording
              ? "h-[11px] animate-pulse bg-white"
              : isProcessing
                ? "h-[8px] bg-amber-100"
                : "h-[8px] bg-zinc-200/85 group-hover:h-[10px] group-hover:bg-white"
          }`}
        />
        <span
          className={`w-[2px] rounded-full transition-all duration-150 ease-out ${
            isRecording
              ? "h-[6px] animate-pulse bg-white"
              : isProcessing
                ? "h-[5px] bg-amber-100/90"
                : "h-[4px] bg-zinc-300/70 group-hover:h-[6px] group-hover:bg-white/90"
          }`}
        />
      </button>
    </div>
  );
}
