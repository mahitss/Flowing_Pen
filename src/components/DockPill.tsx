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
        title="Click to dictate · Double-click or right-click for Settings"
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
        className={`flex h-3.5 w-11 items-center justify-center rounded-full border shadow-md backdrop-blur-md transition-all hover:h-4 hover:w-12 ${
          isRecording
            ? "border-rose-400/80 bg-rose-500/85"
            : isProcessing
              ? "border-amber-400/80 bg-amber-500/80"
              : "border-zinc-500/50 bg-zinc-900/70 hover:border-zinc-300/80 hover:bg-zinc-800/85"
        }`}
      >
        <span
          className={`h-1.5 w-1.5 rounded-full ${
            isRecording
              ? "animate-pulse bg-white"
              : isProcessing
                ? "bg-amber-100"
                : "bg-zinc-400/90"
          }`}
        />
      </button>
    </div>
  );
}
