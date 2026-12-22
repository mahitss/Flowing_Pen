import { useEffect, useState } from "react";
import {
  getPipelineState,
  isTauriRuntime,
  onAudioLevel,
  onPipelineError,
  onPipelineStateChanged,
  type PipelineState,
} from "../lib/tauri";

const BAR_WEIGHTS = [0.45, 0.72, 0.9, 1.0, 0.88, 0.68, 0.42];
const IDLE_BARS = BAR_WEIGHTS.map(() => 0);

export function StatusPill() {
  const [state, setState] = useState<PipelineState>("Idle");
  const [errorText, setErrorText] = useState<string | null>(null);
  const [bars, setBars] = useState<number[]>(IDLE_BARS);

  useEffect(() => {
    if (!isTauriRuntime()) return;

    let disposed = false;
    let unlistenState: (() => void) | null = null;
    let unlistenError: (() => void) | null = null;
    let unlistenLevel: (() => void) | null = null;
    let errorTimer: number | null = null;

    async function init() {
      try {
        const current = await getPipelineState();
        if (!disposed) setState(current);
      } catch {
        // Window remains hidden when Idle.
      }

      try {
        const [sFn, eFn, lFn] = await Promise.all([
          onPipelineStateChanged((next) => {
            if (disposed) return;
            setState(next);
            if (next !== "Recording") {
              setBars(IDLE_BARS);
            }
            if (next === "Recording" || next === "Processing") {
              setErrorText(null);
              if (errorTimer !== null) {
                window.clearTimeout(errorTimer);
                errorTimer = null;
              }
            }
          }),
          onPipelineError((message) => {
            if (disposed) return;
            setBars(IDLE_BARS);
            setErrorText(message);
            if (errorTimer !== null) {
              window.clearTimeout(errorTimer);
            }
            errorTimer = window.setTimeout(() => {
              if (!disposed) setErrorText(null);
            }, 4000);
          }),
          onAudioLevel((level) => {
            if (disposed) return;
            setBars((prev) =>
              BAR_WEIGHTS.map((weight, i) => {
                const target = Math.min(1, Math.max(0, level * weight));
                return prev[i] * 0.35 + target * 0.65;
              }),
            );
          }),
        ]);
        if (disposed) {
          sFn();
          eFn();
          lFn();
          return;
        }
        unlistenState = sFn;
        unlistenError = eFn;
        unlistenLevel = lFn;
      } catch {
        // Event listener setup failed.
      }
    }

    void init();

    return () => {
      disposed = true;
      if (errorTimer !== null) window.clearTimeout(errorTimer);
      unlistenState?.();
      unlistenError?.();
      unlistenLevel?.();
    };
  }, []);

  if (state === "Idle" && !errorText) {
    return null;
  }

  if (errorText) {
    return (
      <div className="flex h-screen w-screen items-center justify-center bg-transparent p-1">
        <div
          role="alert"
          className="max-w-full truncate rounded-full border border-rose-500/60 bg-rose-950/95 px-3.5 py-2 text-[11px] font-medium text-rose-100 shadow-lg backdrop-blur-md"
        >
          {errorText}
        </div>
      </div>
    );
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
        <div className="flex h-4 items-center gap-[2px]" aria-hidden="true">
          {bars.map((val, idx) => {
            const heightPx = isRecording
              ? Math.round(4 + val * 12)
              : 4 + (idx % 2) * 2;
            return (
              <span
                key={idx}
                style={{ height: `${heightPx}px` }}
                className={`w-[2.5px] rounded-full transition-[height] duration-75 ${
                  isRecording ? "bg-rose-400" : "bg-amber-400/75"
                }`}
              />
            );
          })}
        </div>
        <span>{isRecording ? "Listening…" : "Thinking…"}</span>
      </div>
    </div>
  );
}
