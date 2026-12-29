import { getCurrentWindow } from "@tauri-apps/api/window";
import { useCallback, useEffect, useState } from "react";
import { DiagnosticsPanel } from "./components/DiagnosticsPanel";
import { HistoryPanel } from "./components/HistoryPanel";
import { OnboardingWizard } from "./components/OnboardingWizard";
import { SettingsForm } from "./components/SettingsForm";
import { StatusBar } from "./components/StatusBar";
import {
  DEFAULT_CONFIG,
  clearHistory,
  copyHistoryItem,
  deleteApiKey,
  downloadLocalWhisperModel,
  formatIpcError,
  getConfig,
  getHistory,
  getLaunchOnStartup,
  getLocalWhisperStatus,
  getPipelineState,
  hasApiKey,
  installLocalWhisperServer,
  isTauriRuntime,
  onHistoryUpdated,
  onLocalWhisperDownloadProgress,
  onPipelineError,
  onPipelineStateChanged,
  saveApiKey,
  setLaunchOnStartup,
  startRecording,
  stopAndProcess,
  updateConfig,
  type ApiKeySlot,
  type AppConfig,
  type DownloadProgress,
  type LocalWhisperStatus,
  type PipelineState,
} from "./lib/tauri";

type TabId = "general" | "dictionary" | "history" | "diagnostics";

const TABS: { id: TabId; label: string }[] = [
  { id: "general", label: "General" },
  { id: "dictionary", label: "Dictionary & Snippets" },
  { id: "history", label: "History" },
  { id: "diagnostics", label: "Diagnostics" },
];

export default function App() {
  const tauriAvailable = isTauriRuntime();

  const [activeTab, setActiveTab] = useState<TabId>("general");
  const [config, setConfig] = useState<AppConfig>(DEFAULT_CONFIG);
  const [configVersion, setConfigVersion] = useState(0);
  const [pipelineState, setPipelineState] = useState<PipelineState>("Idle");
  const [keyStatus, setKeyStatus] = useState<Record<ApiKeySlot, boolean | null>>({
    stt_api_key: null,
    llm_api_key: null,
  });
  const [launchOnStartup, setStartupState] = useState(false);
  const [startupBusy, setStartupBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [lastNotice, setLastNotice] = useState<string | null>(null);
  const [history, setHistory] = useState<string[]>([]);
  const [busyControl, setBusyControl] = useState(false);
  const [savingConfig, setSavingConfig] = useState(false);
  const [keyBusy, setKeyBusy] = useState<Record<ApiKeySlot, boolean>>({
    stt_api_key: false,
    llm_api_key: false,
  });
  const [showWizard, setShowWizard] = useState(false);
  const [setupStatus, setSetupStatus] = useState<LocalWhisperStatus | null>(null);
  const [setupDismissed, setSetupDismissed] = useState(false);
  const [setupBusy, setSetupBusy] = useState(false);
  const [setupProgress, setSetupProgress] = useState<DownloadProgress | null>(null);
  const [setupError, setSetupError] = useState<string | null>(null);

  const refreshKeyStatus = useCallback(async (slot: ApiKeySlot) => {
    const present = await hasApiKey(slot);
    setKeyStatus((prev) => ({ ...prev, [slot]: present }));
  }, []);

  useEffect(() => {
    if (!tauriAvailable) {
      return;
    }

    let disposed = false;
    let unlistenState: (() => void) | null = null;
    let unlistenError: (() => void) | null = null;
    let unlistenHistory: (() => void) | null = null;

    async function bootstrap() {
      try {
        const [loadedConfig, state, sttHas, llmHas, initialHistory, startup] =
          await Promise.all([
            getConfig(),
            getPipelineState(),
            hasApiKey("stt_api_key"),
            hasApiKey("llm_api_key"),
            getHistory(),
            getLaunchOnStartup(),
          ]);
        if (disposed) return;
        setConfig(loadedConfig);
        setConfigVersion((v) => v + 1);
        setPipelineState(state);
        setHistory(initialHistory);
        setStartupState(startup);
        setKeyStatus({
          stt_api_key: sttHas,
          llm_api_key: llmHas,
        });
        if (!sttHas) {
          setShowWizard(true);
        }
      } catch (err) {
        if (!disposed) {
          setError(`Failed to load backend state: ${formatIpcError(err)}`);
        }
      }

      try {
        const [sFn, eFn, hFn] = await Promise.all([
          onPipelineStateChanged((next) => {
            if (!disposed) setPipelineState(next);
          }),
          onPipelineError((message) => {
            if (!disposed) setError(message);
          }),
          onHistoryUpdated(() => {
            void getHistory()
              .then((entries) => {
                if (!disposed) setHistory(entries);
              })
              .catch(() => {});
          }),
        ]);
        if (disposed) {
          sFn();
          eFn();
          hFn();
          return;
        }
        unlistenState = sFn;
        unlistenError = eFn;
        unlistenHistory = hFn;
      } catch (err) {
        if (!disposed) {
          setError(`Failed to subscribe to pipeline events: ${formatIpcError(err)}`);
        }
      }
    }

    void bootstrap();

    return () => {
      disposed = true;
      unlistenState?.();
      unlistenError?.();
      unlistenHistory?.();
    };
  }, [tauriAvailable]);

  async function handleStart() {
    setError(null);
    setLastNotice(null);
    setBusyControl(true);
    try {
      await startRecording();
    } catch (err) {
      setError(formatIpcError(err));
    } finally {
      setBusyControl(false);
    }
  }

  async function handleStopAndProcess() {
    setError(null);
    setLastNotice(null);
    setBusyControl(true);
    try {
      await stopAndProcess(null);
      setLastNotice("Dictation processed and pasted.");
    } catch (err) {
      setError(formatIpcError(err));
    } finally {
      setBusyControl(false);
    }
  }

  async function handleSaveConfig(next: AppConfig) {
    setError(null);
    setLastNotice(null);
    setSavingConfig(true);
    try {
      const saved = await updateConfig(next);
      setConfig(saved);
      setConfigVersion((v) => v + 1);
      setLastNotice("Settings saved to config.json.");
    } catch (err) {
      setError(`Failed to save settings: ${formatIpcError(err)}`);
    } finally {
      setSavingConfig(false);
    }
  }

  async function handleSaveKey(slot: ApiKeySlot, key: string): Promise<boolean> {
    setError(null);
    setLastNotice(null);
    setKeyBusy((prev) => ({ ...prev, [slot]: true }));
    try {
      await saveApiKey(slot, key);
      await refreshKeyStatus(slot);
      setLastNotice(`Updated ${slot} in Windows Credential Manager.`);
      return true;
    } catch (err) {
      setError(`Failed to save ${slot}: ${formatIpcError(err)}`);
      return false;
    } finally {
      setKeyBusy((prev) => ({ ...prev, [slot]: false }));
    }
  }

  async function handleDeleteKey(slot: ApiKeySlot) {
    setError(null);
    setLastNotice(null);
    setKeyBusy((prev) => ({ ...prev, [slot]: true }));
    try {
      await deleteApiKey(slot);
      await refreshKeyStatus(slot);
      setLastNotice(`Deleted ${slot} from Windows Credential Manager.`);
    } catch (err) {
      setError(`Failed to delete ${slot}: ${formatIpcError(err)}`);
    } finally {
      setKeyBusy((prev) => ({ ...prev, [slot]: false }));
    }
  }

  async function handleToggleStartup(enabled: boolean) {
    setError(null);
    setLastNotice(null);
    setStartupBusy(true);
    try {
      await setLaunchOnStartup(enabled);
      setStartupState(enabled);
      setLastNotice(
        enabled
          ? "Enabled Launch on Windows Startup."
          : "Disabled Launch on Windows Startup.",
      );
    } catch (err) {
      setError(`Failed to update startup setting: ${formatIpcError(err)}`);
    } finally {
      setStartupBusy(false);
    }
  }

  async function handleCopyHistory(index: number) {
    setError(null);
    try {
      await copyHistoryItem(index);
    } catch (err) {
      setError(`Failed to copy history entry: ${formatIpcError(err)}`);
    }
  }

  async function handleClearHistory() {
    setError(null);
    try {
      await clearHistory();
      setHistory([]);
    } catch (err) {
      setError(`Failed to clear history: ${formatIpcError(err)}`);
    }
  }

  async function handleFinishWizard() {
    setShowWizard(false);
    if (!tauriAvailable) return;
    try {
      await getCurrentWindow().hide();
    } catch {
      // Ignore if hiding fails in non-standard host.
    }
  }

  useEffect(() => {
    if (!tauriAvailable) return;
    let disposed = false;
    let unlistenDl: (() => void) | null = null;
    void getLocalWhisperStatus()
      .then((s) => {
        if (!disposed) setSetupStatus(s);
      })
      .catch(() => {});
    void onLocalWhisperDownloadProgress((p) => {
      if (!disposed) setSetupProgress(p);
    })
      .then((fn) => {
        if (disposed) {
          fn();
        } else {
          unlistenDl = fn;
        }
      })
      .catch(() => {});
    return () => {
      disposed = true;
      unlistenDl?.();
    };
  }, [tauriAvailable]);

  const anyModelInstalled =
    setupStatus?.models?.some((m) => m.installed) ??
    setupStatus?.model_installed ??
    false;
  const needsSetupCard =
    tauriAvailable &&
    !setupDismissed &&
    setupStatus !== null &&
    (!setupStatus.binary_installed || !anyModelInstalled);

  async function handleSetupInstallServer() {
    setSetupBusy(true);
    setSetupError(null);
    setSetupProgress({
      kind: "binary",
      id: "whisper-server.exe",
      downloaded_bytes: 0,
      total_bytes: null,
      percent: 0,
    });
    try {
      const next = await installLocalWhisperServer(false);
      setSetupStatus(next);
    } catch (err) {
      setSetupError(formatIpcError(err));
    } finally {
      setSetupBusy(false);
      setSetupProgress(null);
    }
  }

  async function handleSetupDownloadModel() {
    setSetupBusy(true);
    setSetupError(null);
    setSetupProgress({
      kind: "model",
      id: "base.en",
      downloaded_bytes: 0,
      total_bytes: null,
      percent: 0,
    });
    try {
      const next = await downloadLocalWhisperModel("base.en");
      setSetupStatus(next);
    } catch (err) {
      setSetupError(formatIpcError(err));
    } finally {
      setSetupBusy(false);
      setSetupProgress(null);
    }
  }

  return (
    <main className="min-h-screen bg-zinc-950 px-4 py-6 text-zinc-100 sm:px-6">
      <div className="mx-auto w-full max-w-3xl space-y-5">
        <header className="flex flex-wrap items-baseline justify-between gap-2 border-b border-zinc-800 pb-3">
          <div>
            <h1 className="text-lg font-semibold tracking-tight text-zinc-50">
              Flowing Pen
            </h1>
            <p className="text-xs text-zinc-400">
              Private voice dictation &amp; edit engine &middot; v3.34.0
            </p>
          </div>
          <span className="font-mono text-[11px] text-zinc-500">
            M020.1 &middot; Local / BYOK
          </span>
        </header>

        <StatusBar
          pipelineState={pipelineState}
          hotkey={config.hotkey}
          busy={busyControl}
          error={error}
          lastNotice={lastNotice}
          tauriAvailable={tauriAvailable}
          onStart={() => void handleStart()}
          onStopAndProcess={() => void handleStopAndProcess()}
          onDismissError={() => setError(null)}
        />

        {needsSetupCard && (
          <section className="rounded-xl border border-sky-500/40 bg-sky-950/25 p-4 space-y-3">
            <div className="flex flex-wrap items-start justify-between gap-2">
              <div>
                <h2 className="text-xs font-semibold text-sky-100">
                  Quick Local Whisper Setup (Offline, Zero API Keys)
                </h2>
                <p className="text-[11px] text-zinc-400">
                  Install <code className="font-mono">whisper-server.exe</code> and the balanced <code className="font-mono">base.en</code> model to dictate offline immediately.
                </p>
              </div>
              <button
                type="button"
                onClick={() => setSetupDismissed(true)}
                className="text-[11px] text-zinc-400 hover:text-zinc-200"
              >
                Dismiss
              </button>
            </div>
            <div className="flex flex-wrap items-center gap-2">
              {!setupStatus?.binary_installed && (
                <button
                  type="button"
                  disabled={setupBusy}
                  onClick={() => void handleSetupInstallServer()}
                  className="rounded-lg border border-sky-500/60 bg-sky-900/50 px-3 py-1.5 text-xs font-medium text-sky-100 hover:bg-sky-800/60 disabled:opacity-45"
                >
                  Install Server
                </button>
              )}
              {!anyModelInstalled && (
                <button
                  type="button"
                  disabled={setupBusy}
                  onClick={() => void handleSetupDownloadModel()}
                  className="rounded-lg border border-emerald-500/60 bg-emerald-950/60 px-3 py-1.5 text-xs font-medium text-emerald-200 hover:bg-emerald-900/60 disabled:opacity-45"
                >
                  Download base.en
                </button>
              )}
              <button
                type="button"
                onClick={() => setActiveTab("general")}
                className="rounded-lg border border-zinc-700 bg-zinc-900 px-3 py-1.5 text-xs font-medium text-zinc-200 hover:bg-zinc-800"
              >
                Test Mic
              </button>
            </div>
            {setupProgress && (() => {
              const dlMiB = (setupProgress.downloaded_bytes / (1024 * 1024)).toFixed(1);
              const totalMiB =
                setupProgress.total_bytes && setupProgress.total_bytes > 0
                  ? (setupProgress.total_bytes / (1024 * 1024)).toFixed(1)
                  : null;
              return (
                <div className="space-y-1">
                  <div className="flex justify-between font-mono text-[10px] text-zinc-400">
                    <span>Downloading {setupProgress.id}...</span>
                    <span>
                      {setupProgress.percent !== null ? `${setupProgress.percent}% · ` : ""}
                      {totalMiB ? `${dlMiB} / ${totalMiB} MiB` : `${dlMiB} MiB`}
                    </span>
                  </div>
                  <div className="h-1.5 w-full overflow-hidden rounded-full bg-zinc-800">
                    <div
                      style={{ width: `${setupProgress.percent ?? 20}%` }}
                      className={`h-full bg-emerald-500 transition-[width] duration-100 ${
                        setupProgress.percent === null ? "animate-pulse" : ""
                      }`}
                    />
                  </div>
                </div>
              );
            })()}
            {setupError && <p className="text-[11px] text-rose-300">{setupError}</p>}
          </section>
        )}

        <nav
          role="tablist"
          aria-label="Settings sections"
          className="flex flex-wrap gap-1.5 rounded-xl border border-zinc-800 bg-zinc-900/60 p-1"
        >
          {TABS.map((tab) => {
            const active = activeTab === tab.id;
            return (
              <button
                key={tab.id}
                role="tab"
                type="button"
                aria-selected={active}
                onClick={() => setActiveTab(tab.id)}
                className={`rounded-lg px-3 py-1.5 text-xs font-medium transition ${
                  active
                    ? "bg-zinc-100 text-zinc-950 shadow-sm"
                    : "text-zinc-400 hover:bg-zinc-800/80 hover:text-zinc-100"
                }`}
              >
                {tab.label}
              </button>
            );
          })}
        </nav>

        {(activeTab === "general" || activeTab === "dictionary") && (
          <SettingsForm
            key={configVersion}
            section={activeTab}
            config={config}
            keyStatus={keyStatus}
            launchOnStartup={launchOnStartup}
            startupBusy={startupBusy}
            tauriAvailable={tauriAvailable}
            savingConfig={savingConfig}
            keyBusy={keyBusy}
            onSaveConfig={handleSaveConfig}
            onSaveKey={handleSaveKey}
            onDeleteKey={handleDeleteKey}
            onToggleStartup={handleToggleStartup}
            onSwitchTab={setActiveTab}
          />
        )}

        {activeTab === "history" && (
          <HistoryPanel
            entries={history}
            tauriAvailable={tauriAvailable}
            onCopy={handleCopyHistory}
            onClear={handleClearHistory}
          />
        )}

        {activeTab === "diagnostics" && (
          <DiagnosticsPanel
            config={config}
            keyStatus={keyStatus}
            pipelineState={pipelineState}
            launchOnStartup={launchOnStartup}
            tauriAvailable={tauriAvailable}
            onConfigImported={(next) => {
              setConfig(next);
              setConfigVersion((v) => v + 1);
            }}
            onOpenWizard={() => setShowWizard(true)}
          />
        )}
      </div>

      {showWizard && (
        <OnboardingWizard
          config={config}
          keyStatus={keyStatus}
          tauriAvailable={tauriAvailable}
          keyBusy={keyBusy}
          onSaveKey={handleSaveKey}
          onSaveConfig={handleSaveConfig}
          onFinishAndHide={handleFinishWizard}
          onClose={() => setShowWizard(false)}
        />
      )}
    </main>
  );
}
