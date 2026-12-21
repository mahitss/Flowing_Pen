import { useEffect, useState } from "react";
import {
  getPipelineState,
  isTauriRuntime,
  onPipelineStateChanged,
  type PipelineState,
} from "../lib/tauri";

export function StatusPill() {
  const [state, setState] = useState<PipelineState>("Idle");

  useEffect(() => {
    if (!isTauriRuntime()) return;

    let disposed = false;
    let unlisten: (() => void) | null = null;

    async function init() {
      try {
        const current = await getPipelineState();
        if (!disposed) setState(current);
      } catch {
        // Window remains hidden when Idle.
      }

      try {
        const fn = await onPipelineStateChanged((next) => {
          if (!disposed) setState(next);
        });
        if (disposed) {
          fn();
          return;
        }
        unlisten = fn;
      } catch {
        // Event listener setup failed.
      }
    }

    void init();

    return () => {
      disposed = true;
      unlisten?.();
    };
  }, []);

  if (state === "Idle") {
    return null;
  }

  const isRecording = state === "Recording";

  return (
    <div className="flex h-screen w-screen items-center justify-center bg-transparent p-1">
      <div
        role="status"
        aria-live="polite"
        className={`flex items-center gap-2.5 rounded-full border px-4 py-2 text-xs font-medium tracking-wide shadow-lg backdrop-blur-md ${
          isRecording
            ? "border-rose-500/50 bg-zinc-950/92 text-rose-100"
            : "border-amber-500/50 bg-zinc-950/92 text-amber-100"
        }`}
      >
        <span
          className={`h-2.5 w-2.5 rounded-full animate-pulse ${
            isRecording ? "bg-rose-500" : "bg-amber-400"
          }`}
        />
        <span>{isRecording ? "Listening…" : "Thinking…"}</span>
      </div>
    </div>
  );
}
