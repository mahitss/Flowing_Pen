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
  formatIpcError,
  getConfig,
  getHistory,
  getLaunchOnStartup,
  getPipelineState,
  hasApiKey,
  isTauriRuntime,
  onHistoryUpdated,
  onPipelineError,
  onPipelineStateChanged,
  saveApiKey,
  setLaunchOnStartup,
  startRecording,
  stopAndProcess,
  updateConfig,
  type ApiKeySlot,
  type AppConfig,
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

  return (
    <main className="min-h-screen bg-zinc-950 px-4 py-6 text-zinc-100 sm:px-6">
      <div className="mx-auto w-full max-w-3xl space-y-5">
        <header className="flex flex-wrap items-baseline justify-between gap-2 border-b border-zinc-800 pb-3">
          <div>
            <h1 className="text-lg font-semibold tracking-tight text-zinc-50">
              Flowing Pen
            </h1>
            <p className="text-xs text-zinc-400">
              Private voice dictation &amp; edit engine &middot; v1.1.0
            </p>
          </div>
          <span className="font-mono text-[11px] text-zinc-500">
            M014.1 &middot; Local / BYOK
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
