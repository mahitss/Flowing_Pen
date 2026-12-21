import type { PipelineState } from "../lib/tauri";

interface StatusBarProps {
  pipelineState: PipelineState;
  hotkey: string;
  busy: boolean;
  error: string | null;
  lastNotice: string | null;
  tauriAvailable: boolean;
  onStart: () => void;
  onStopAndProcess: () => void;
  onDismissError: () => void;
}

const STATE_STYLES: Record<
  PipelineState,
  { dot: string; badge: string; label: string }
> = {
  Idle: {
    dot: "bg-zinc-400",
    badge: "border-zinc-700 bg-zinc-900 text-zinc-200",
    label: "Idle",
  },
  Recording: {
    dot: "bg-rose-500 animate-pulse",
    badge: "border-rose-500/40 bg-rose-950/60 text-rose-200",
    label: "Recording",
  },
  Processing: {
    dot: "bg-amber-400 animate-pulse",
    badge: "border-amber-500/40 bg-amber-950/60 text-amber-200",
    label: "Processing",
  },
};

export function StatusBar({
  pipelineState,
  hotkey,
  busy,
  error,
  lastNotice,
  tauriAvailable,
  onStart,
  onStopAndProcess,
  onDismissError,
}: StatusBarProps) {
  const style = STATE_STYLES[pipelineState];
  const isRecording = pipelineState === "Recording";
  const isProcessing = pipelineState === "Processing";

  return (
    <section
      aria-label="Dictation status bar"
      className="rounded-xl border border-zinc-800 bg-zinc-900/90 p-4"
    >
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex flex-wrap items-center gap-3">
          <span
            className={`inline-flex items-center gap-2 rounded-full border px-3 py-1 text-xs font-medium tracking-wide uppercase ${style.badge}`}
          >
            <span className={`h-2 w-2 rounded-full ${style.dot}`} />
            {style.label}
          </span>

          <span className="text-xs text-zinc-400">
            Toggle hotkey:{" "}
            <kbd className="rounded border border-zinc-700 bg-zinc-950 px-1.5 py-0.5 font-mono text-[11px] text-zinc-200">
              {hotkey || "Unset"}
            </kbd>
          </span>
        </div>

        <div className="flex items-center gap-2">
          {!isRecording ? (
            <button
              type="button"
              onClick={onStart}
              disabled={!tauriAvailable || busy || isProcessing}
              className="rounded-lg border border-emerald-600/70 bg-emerald-600 px-3.5 py-1.5 text-xs font-medium text-white transition hover:bg-emerald-500 disabled:cursor-not-allowed disabled:opacity-45"
            >
              Start Recording
            </button>
          ) : (
            <button
              type="button"
              onClick={onStopAndProcess}
              disabled={!tauriAvailable || busy}
              className="rounded-lg border border-rose-600/70 bg-rose-600 px-3.5 py-1.5 text-xs font-medium text-white transition hover:bg-rose-500 disabled:cursor-not-allowed disabled:opacity-45"
            >
              Stop &amp; Process
            </button>
          )}
        </div>
      </div>

      {!tauriAvailable && (
        <p className="mt-3 rounded-lg border border-amber-500/35 bg-amber-950/40 px-3 py-2 text-xs text-amber-200">
          Tauri desktop runtime not detected. Controls require the Flowing Pen
          native window (`npx tauri dev`).
        </p>
      )}

      {error && (
        <div
          role="alert"
          className="mt-3 flex items-start justify-between gap-3 rounded-lg border border-rose-500/40 bg-rose-950/50 px-3 py-2 text-xs text-rose-200"
        >
          <span className="break-words">{error}</span>
          <button
            type="button"
            onClick={onDismissError}
            className="shrink-0 font-medium text-rose-300 underline-offset-2 hover:text-white hover:underline"
          >
            Dismiss
          </button>
        </div>
      )}

      {lastNotice && !error && (
        <p className="mt-3 rounded-lg border border-zinc-800 bg-zinc-950/70 px-3 py-2 text-xs text-zinc-300">
          {lastNotice}
        </p>
      )}
    </section>
  );
}
