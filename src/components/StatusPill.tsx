import { useEffect, useState } from "react";
import {
  getPipelineState,
  isTauriRuntime,
  onAudioLevel,
  onPipelineContext,
  onPipelineError,
  onPipelineStateChanged,
  onPipelineSuccess,
  onPipelineWarning,
  type AppContextCategory,
  type PipelineState,
} from "../lib/tauri";

const BAR_WEIGHTS = [0.45, 0.72, 0.9, 1.0, 0.88, 0.68, 0.42];
const IDLE_BARS = BAR_WEIGHTS.map(() => 0);

const CONTEXT_BADGE_LABELS: Record<AppContextCategory, string | null> = {
  CodeTerminal: "Code",
  Chat: "Chat",
  EmailPro: "Email",
  General: null,
};

export function StatusPill() {
  const [state, setState] = useState<PipelineState>("Idle");
  const [errorText, setErrorText] = useState<string | null>(null);
  const [warningText, setWarningText] = useState<string | null>(null);
  const [contextCategory, setContextCategory] =
    useState<AppContextCategory>("General");
  const [showSuccess, setShowSuccess] = useState(false);
  const [successLabel, setSuccessLabel] = useState("Pasted");
  const [bars, setBars] = useState<number[]>(IDLE_BARS);

  useEffect(() => {
    if (!isTauriRuntime()) return;

    let disposed = false;
    let unlistenState: (() => void) | null = null;
    let unlistenError: (() => void) | null = null;
    let unlistenWarning: (() => void) | null = null;
    let unlistenLevel: (() => void) | null = null;
    let unlistenContext: (() => void) | null = null;
    let unlistenSuccess: (() => void) | null = null;
    let errorTimer: number | null = null;
    let warningTimer: number | null = null;
    let successTimer: number | null = null;

    async function init() {
      try {
        const current = await getPipelineState();
        if (!disposed) setState(current);
      } catch {
        // Window remains hidden when Idle.
      }

      try {
        const [sFn, eFn, wFn, lFn, cFn, okFn] = await Promise.all([
          onPipelineStateChanged((next) => {
            if (disposed) return;
            setState(next);
            if (next !== "Recording") {
              setBars(IDLE_BARS);
            }
            if (next === "Recording" || next === "Processing") {
              setErrorText(null);
              setWarningText(null);
              setShowSuccess(false);
              if (errorTimer !== null) {
                window.clearTimeout(errorTimer);
                errorTimer = null;
              }
              if (warningTimer !== null) {
                window.clearTimeout(warningTimer);
                warningTimer = null;
              }
              if (successTimer !== null) {
                window.clearTimeout(successTimer);
                successTimer = null;
              }
            }
          }),
          onPipelineError((message) => {
            if (disposed) return;
            setBars(IDLE_BARS);
            setWarningText(null);
            setShowSuccess(false);
            setErrorText(message);
            if (errorTimer !== null) {
              window.clearTimeout(errorTimer);
            }
            errorTimer = window.setTimeout(() => {
              if (!disposed) setErrorText(null);
            }, 4000);
          }),
          onPipelineWarning((message) => {
            if (disposed) return;
            setBars(IDLE_BARS);
            setErrorText(null);
            setShowSuccess(false);
            setWarningText(message);
            if (warningTimer !== null) {
              window.clearTimeout(warningTimer);
            }
            warningTimer = window.setTimeout(() => {
              if (!disposed) setWarningText(null);
            }, 1600);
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
          onPipelineContext((category) => {
            if (!disposed) setContextCategory(category);
          }),
          onPipelineSuccess((label) => {
            if (disposed) return;
            setBars(IDLE_BARS);
            setErrorText(null);
            setWarningText(null);
            setSuccessLabel(label || "Pasted");
            setShowSuccess(true);
            if (successTimer !== null) {
              window.clearTimeout(successTimer);
            }
            successTimer = window.setTimeout(() => {
              if (!disposed) setShowSuccess(false);
            }, 700);
          }),
        ]);
        if (disposed) {
          sFn();
          eFn();
          wFn();
          lFn();
          cFn();
          okFn();
          return;
        }
        unlistenState = sFn;
        unlistenError = eFn;
        unlistenWarning = wFn;
        unlistenLevel = lFn;
        unlistenContext = cFn;
        unlistenSuccess = okFn;
      } catch {
        // Event listener setup failed.
      }
    }

    void init();

    return () => {
      disposed = true;
      if (errorTimer !== null) window.clearTimeout(errorTimer);
      if (warningTimer !== null) window.clearTimeout(warningTimer);
      if (successTimer !== null) window.clearTimeout(successTimer);
      unlistenState?.();
      unlistenError?.();
      unlistenWarning?.();
      unlistenLevel?.();
      unlistenContext?.();
      unlistenSuccess?.();
    };
  }, []);

  if (state === "Idle" && !errorText && !warningText && !showSuccess) {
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

  if (warningText) {
    return (
      <div className="flex h-screen w-screen items-center justify-center bg-transparent p-1">
        <div
          role="status"
          aria-live="polite"
          className="max-w-full truncate rounded-full border border-amber-500/60 bg-amber-950/95 px-3.5 py-2 text-[11px] font-medium text-amber-100 shadow-lg backdrop-blur-md"
        >
          {warningText}
        </div>
      </div>
    );
  }

  if (showSuccess && state === "Idle") {
    return (
      <div className="flex h-screen w-screen items-center justify-center bg-transparent p-1">
        <div
          role="status"
          aria-live="polite"
          className="flex items-center gap-2 rounded-full border border-emerald-500/50 bg-emerald-950/95 px-4 py-2 text-xs font-medium text-emerald-100 shadow-lg backdrop-blur-md"
        >
          <span aria-hidden="true" className="text-emerald-400">
            &#10003;
          </span>
          <span>{successLabel}</span>
        </div>
      </div>
    );
  }

  const isRecording = state === "Recording";
  const badgeLabel = isRecording ? CONTEXT_BADGE_LABELS[contextCategory] : null;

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
        {badgeLabel && (
          <span className="rounded-full border border-zinc-700 bg-zinc-900 px-1.5 py-0.5 text-[10px] font-semibold tracking-normal text-zinc-300">
            {badgeLabel}
          </span>
        )}
        {isRecording && (
          <span className="rounded border border-zinc-800 bg-zinc-900/90 px-1 py-0.5 font-mono text-[9px] font-normal tracking-normal text-zinc-400">
            Esc
          </span>
        )}
      </div>
    </div>
  );
}
