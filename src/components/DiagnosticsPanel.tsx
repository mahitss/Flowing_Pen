import { useCallback, useEffect, useRef, useState, type ChangeEvent } from "react";
import {
  copyTextToClipboard,
  exportNonSecretConfig,
  formatIpcError,
  getDiagnosticsSummary,
  importNonSecretConfig,
  type ApiKeySlot,
  type AppConfig,
  type DiagnosticsSummary,
  type PipelineState,
} from "../lib/tauri";

interface DiagnosticsPanelProps {
  config: AppConfig;
  keyStatus: Record<ApiKeySlot, boolean | null>;
  pipelineState: PipelineState;
  launchOnStartup: boolean;
  tauriAvailable: boolean;
  onConfigImported: (next: AppConfig) => void;
  onOpenWizard: () => void;
}

export function DiagnosticsPanel({
  config,
  keyStatus,
  pipelineState,
  launchOnStartup,
  tauriAvailable,
  onConfigImported,
  onOpenWizard,
}: DiagnosticsPanelProps) {
  const [summary, setSummary] = useState<DiagnosticsSummary | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);
  const [showImport, setShowImport] = useState(false);
  const [importText, setImportText] = useState("");
  const [busyBackup, setBusyBackup] = useState(false);
  const fileInputRef = useRef<HTMLInputElement | null>(null);

  const refresh = useCallback(async () => {
    if (!tauriAvailable) return;
    setError(null);
    try {
      const data = await getDiagnosticsSummary();
      setSummary(data);
    } catch (err) {
      setError(formatIpcError(err));
    }
  }, [tauriAvailable]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const reportText = [
    `Flowing Pen Diagnostics`,
    `Version: ${summary?.version ?? "0.2.0"}`,
    `Pipeline State: ${pipelineState}`,
    `STT: ${config.stt_base_url} (${config.stt_model}, lang=${config.stt_language})`,
    `LLM: ${config.llm_base_url} (${config.llm_model})`,
    `STT Key: ${keyStatus.stt_api_key ? "Configured" : "Not set"}`,
    `LLM Key: ${keyStatus.llm_api_key ? "Configured" : "Not set"}`,
    `Hotkeys: dictate=${config.hotkey}, edit=${config.edit_mode_hotkey}`,
    `Launch on Startup: ${launchOnStartup ? "Enabled" : "Disabled"}`,
    `Config Path: ${summary?.config_path ?? "Unavailable"}`,
    `Log Path: ${summary?.log_path ?? "Unavailable"}`,
    ``,
    `--- Recent diagnostics.log (non-secret) ---`,
    summary?.recent_logs || "(empty)",
  ].join("\n");

  async function handleCopy() {
    try {
      await copyTextToClipboard(reportText);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1500);
    } catch (err) {
      setError(formatIpcError(err));
    }
  }

  async function handleExportBackup() {
    setError(null);
    setNotice(null);
    setBusyBackup(true);
    try {
      const json = await exportNonSecretConfig();
      await copyTextToClipboard(json).catch(() => {});
      const blob = new Blob([json], { type: "application/json" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = "flowing-pen-config.json";
      document.body.appendChild(a);
      a.click();
      a.remove();
      URL.revokeObjectURL(url);
      setNotice("Non-secret config backup copied to clipboard & downloaded (no API keys included).");
    } catch (err) {
      setError(`Export failed: ${formatIpcError(err)}`);
    } finally {
      setBusyBackup(false);
    }
  }

  async function applyImportJson(rawJson: string) {
    setError(null);
    setNotice(null);
    setBusyBackup(true);
    try {
      const next = await importNonSecretConfig(rawJson);
      onConfigImported(next);
      setImportText("");
      setShowImport(false);
      setNotice("Config backup imported and applied.");
    } catch (err) {
      setError(`Import failed: ${formatIpcError(err)}`);
    } finally {
      setBusyBackup(false);
    }
  }

  async function handleFileSelected(event: ChangeEvent<HTMLInputElement>) {
    const file = event.target.files?.[0];
    event.target.value = "";
    if (!file) return;
    try {
      const text = await file.text();
      await applyImportJson(text);
    } catch (err) {
      setError(`Failed to read backup file: ${formatIpcError(err)}`);
    }
  }

  return (
    <section
      aria-label="Diagnostics"
      className="rounded-xl border border-zinc-800 bg-zinc-900/70 p-4 space-y-4"
    >
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div>
          <h2 className="text-sm font-semibold text-zinc-100">Diagnostics</h2>
          <p className="text-xs text-zinc-400">
            Non-secret runtime status and recent logs (no API keys, audio, or transcripts).
          </p>
        </div>
        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={() => void refresh()}
            disabled={!tauriAvailable}
            className="rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 text-xs font-medium text-zinc-200 hover:bg-zinc-800 disabled:opacity-45"
          >
            Refresh
          </button>
          <button
            type="button"
            onClick={() => void handleCopy()}
            disabled={!tauriAvailable}
            className="rounded-lg border border-zinc-200 bg-zinc-100 px-3 py-1.5 text-xs font-semibold text-zinc-950 hover:bg-white disabled:opacity-45"
          >
            {copied ? "Copied" : "Copy Report"}
          </button>
        </div>
      </div>

      {error && (
        <p className="rounded-lg border border-rose-500/40 bg-rose-950/50 px-3 py-2 text-xs text-rose-200">
          {error}
        </p>
      )}

      {notice && (
        <p className="rounded-lg border border-emerald-500/40 bg-emerald-950/50 px-3 py-2 text-xs text-emerald-200">
          {notice}
        </p>
      )}

      <div className="space-y-2 rounded-lg border border-zinc-800 bg-zinc-950/60 p-3">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h3 className="text-xs font-medium text-zinc-200">
              Setup &amp; Config Backup
            </h3>
            <p className="text-[11px] text-zinc-500">
              Backup exports preferences, dictionary, and snippets only — zero API keys.
            </p>
          </div>
          <div className="flex flex-wrap items-center gap-2">
            <button
              type="button"
              onClick={onOpenWizard}
              disabled={!tauriAvailable}
              className="rounded-lg border border-zinc-700 bg-zinc-900 px-3 py-1.5 text-xs font-medium text-zinc-200 hover:bg-zinc-800 disabled:opacity-45"
            >
              Re-run Setup Wizard
            </button>
            <button
              type="button"
              onClick={() => void handleExportBackup()}
              disabled={!tauriAvailable || busyBackup}
              className="rounded-lg border border-zinc-700 bg-zinc-900 px-3 py-1.5 text-xs font-medium text-zinc-200 hover:bg-zinc-800 disabled:opacity-45"
            >
              Export Backup
            </button>
            <button
              type="button"
              onClick={() => setShowImport((prev) => !prev)}
              disabled={!tauriAvailable || busyBackup}
              className="rounded-lg border border-zinc-700 bg-zinc-900 px-3 py-1.5 text-xs font-medium text-zinc-200 hover:bg-zinc-800 disabled:opacity-45"
            >
              Import Backup
            </button>
          </div>
        </div>

        {showImport && (
          <div className="space-y-2 border-t border-zinc-800/80 pt-2">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <p className="text-[11px] text-zinc-400">
                Paste exported JSON below or choose a `.json` file:
              </p>
              <input
                ref={fileInputRef}
                type="file"
                accept=".json,application/json"
                onChange={(e) => void handleFileSelected(e)}
                className="hidden"
              />
              <button
                type="button"
                onClick={() => fileInputRef.current?.click()}
                className="rounded-md border border-zinc-700 bg-zinc-900 px-2.5 py-1 text-[11px] font-medium text-zinc-200 hover:bg-zinc-800"
              >
                Choose File
              </button>
            </div>
            <textarea
              rows={5}
              value={importText}
              onChange={(e) => setImportText(e.target.value)}
              placeholder='{"hotkey":"Ctrl+Shift+Space", ...}'
              className="w-full rounded-lg border border-zinc-700 bg-zinc-950 p-2 font-mono text-[11px] text-zinc-100 placeholder:text-zinc-600 focus:border-zinc-400 focus:outline-none"
            />
            <div className="flex justify-end gap-2">
              <button
                type="button"
                onClick={() => {
                  setShowImport(false);
                  setImportText("");
                }}
                className="rounded-lg border border-zinc-700 bg-zinc-900 px-3 py-1.5 text-xs text-zinc-300 hover:bg-zinc-800"
              >
                Cancel
              </button>
              <button
                type="button"
                onClick={() => void applyImportJson(importText)}
                disabled={busyBackup || !importText.trim()}
                className="rounded-lg border border-zinc-200 bg-zinc-100 px-3 py-1.5 text-xs font-semibold text-zinc-950 hover:bg-white disabled:opacity-45"
              >
                Apply Backup
              </button>
            </div>
          </div>
        )}
      </div>

      <dl className="grid gap-2 text-xs sm:grid-cols-2">
        <div className="rounded-lg border border-zinc-800 bg-zinc-950/70 px-3 py-2">
          <dt className="text-[11px] text-zinc-500">STT Endpoint</dt>
          <dd className="mt-0.5 truncate font-mono text-zinc-200">
            {config.stt_model} ({config.stt_language})
          </dd>
        </div>
        <div className="rounded-lg border border-zinc-800 bg-zinc-950/70 px-3 py-2">
          <dt className="text-[11px] text-zinc-500">LLM Endpoint</dt>
          <dd className="mt-0.5 truncate font-mono text-zinc-200">
            {config.llm_model}
          </dd>
        </div>
        <div className="rounded-lg border border-zinc-800 bg-zinc-950/70 px-3 py-2">
          <dt className="text-[11px] text-zinc-500">Config File</dt>
          <dd className="mt-0.5 truncate font-mono text-zinc-300">
            {summary?.config_path ?? "—"}
          </dd>
        </div>
        <div className="rounded-lg border border-zinc-800 bg-zinc-950/70 px-3 py-2">
          <dt className="text-[11px] text-zinc-500">Credential Manager</dt>
          <dd className="mt-0.5 font-mono text-zinc-300">
            STT: {keyStatus.stt_api_key ? "Configured" : "Not set"} &middot; LLM:{" "}
            {keyStatus.llm_api_key ? "Configured" : "Not set"}
          </dd>
        </div>
      </dl>

      <div className="space-y-1.5">
        <h3 className="text-xs font-medium text-zinc-300">
          Recent `diagnostics.log`
        </h3>
        <pre className="max-h-56 overflow-auto rounded-lg border border-zinc-800 bg-zinc-950 p-3 font-mono text-[11px] leading-5 text-zinc-300">
          {summary?.recent_logs || "(No diagnostic log entries yet.)"}
        </pre>
      </div>
    </section>
  );
}
