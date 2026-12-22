import { useState } from "react";

interface HistoryPanelProps {
  entries: string[];
  tauriAvailable: boolean;
  onCopy: (index: number) => Promise<void>;
  onClear: () => Promise<void>;
}

export function HistoryPanel({
  entries,
  tauriAvailable,
  onCopy,
  onClear,
}: HistoryPanelProps) {
  const [copiedIndex, setCopiedIndex] = useState<number | null>(null);

  async function handleCopy(index: number) {
    await onCopy(index);
    setCopiedIndex(index);
    window.setTimeout(() => {
      setCopiedIndex((prev) => (prev === index ? null : prev));
    }, 1500);
  }

  return (
    <section
      aria-label="Recent dictation history"
      className="rounded-xl border border-zinc-800 bg-zinc-900/70 p-4 space-y-3"
    >
      <div className="flex items-center justify-between gap-2">
        <div>
          <h2 className="text-sm font-semibold text-zinc-100">
            Recent History (RAM only)
          </h2>
          <p className="text-xs text-zinc-400">
            Last up to 15 dictations &amp; edits. Never written to disk.
          </p>
        </div>
        <button
          type="button"
          onClick={() => void onClear()}
          disabled={!tauriAvailable || entries.length === 0}
          className="rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1 text-xs font-medium text-zinc-300 transition hover:border-rose-500/50 hover:text-rose-200 disabled:cursor-not-allowed disabled:opacity-45"
        >
          Clear
        </button>
      </div>

      {entries.length === 0 ? (
        <p className="text-xs text-zinc-500">No recent entries yet.</p>
      ) : (
        <ul className="space-y-2 max-h-64 overflow-y-auto pr-1">
          {entries.map((entry, idx) => (
            <li
              key={`${idx}-${entry.slice(0, 16)}`}
              className="flex items-start justify-between gap-3 rounded-lg border border-zinc-800 bg-zinc-950/80 px-3 py-2"
            >
              <p className="min-w-0 flex-1 whitespace-pre-wrap break-words text-xs leading-5 text-zinc-200">
                {entry}
              </p>
              <button
                type="button"
                onClick={() => void handleCopy(idx)}
                disabled={!tauriAvailable}
                className="shrink-0 rounded-md border border-zinc-700 bg-zinc-900 px-2.5 py-1 text-[11px] font-medium text-zinc-200 hover:border-zinc-500 hover:text-white disabled:opacity-45"
              >
                {copiedIndex === idx ? "Copied" : "Copy"}
              </button>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
