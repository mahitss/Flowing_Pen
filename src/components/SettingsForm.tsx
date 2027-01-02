import { useEffect, useRef, useState, type FormEvent } from "react";
import {
  DEFAULT_SMART_APP_LIST,
  GROQ_PRESET,
  LOCAL_WHISPER_PRESET,
  OLLAMA_PRESET,
  appendToScratchpad,
  cancelRecording,
  checkForUpdates,
  clearRecentDictations,
  clearScratchpad,
  clearUnpinnedHistory,
  copyAndClearScratchpad,
  copyHistoryExport,
  copyPinnedDictations,
  copyScratchpad,
  copyTextToClipboard,
  exportDiagnosticsSummary,
  exportHistoryMarkdown,
  saveDiagnosticsBundleToFile,
  downloadLocalWhisperModel,
  exportNonSecretConfig,
  exportSafeSettings,
  exportSnippetsJson,
  exportVoiceCommandsJson,
  formatIpcError,
  getAutostartStatus,
  getConfig,
  getConfigBackupStatus,
  getConfigBackupsInfo,
  getConfigDirPath,
  getDiagnosticsSnapshot,
  getDiagnosticsSummaryText,
  getDictateToScratchpad,
  getHotkeysPaused,
  getHotkeyHealth,
  getLastAppContext,
  getLastDictationMetrics,
  getLocalWhisperStatus,
  getRecentDictations,
  getScratchpad,
  getSessionStats,
  getStats,
  hasLastAudio,
  importNonSecretConfig,
  importSafeSettings,
  importSnippetsJson,
  importVoiceCommandsJson,
  installLocalWhisperServer,
  listInputDevices,
  previewProsePolish,
  setScratchpad,
  testMicrophoneLevel,
  onAudioLevel,
  onDictationMetrics,
  onHistoryUpdated,
  onHotkeysPausedChanged,
  onLocalWhisperDownloadProgress,
  onLocalWhisperProgress,
  onScratchpadModeChanged,
  onScratchpadUpdated,
  openConfigFolder,
  playSoundCuePreview,
  repasteLastDictation,
  undoLastDictation,
  resetDockPosition,
  resetDockVisuals,
  restorePreviousConfigBackup,
  resetStats,
  resetSessionStats,
  restoreClearedScratchpad,
  restoreConfigBackup,
  retranscribeLastAudio,
  setAutostartStatus,
  setDictateToScratchpad,
  setDockPillVisible,
  setHotkeysPaused,
  startLocalWhisper,
  startRecording,
  stopLocalWhisper,
  togglePinRecentDictation,
  transcribeAudioBytes,
  transcribeAudioFile,
  undoClearHistory,
  updateConfig,
  validateEndpointUrl,
  type ApiKeySlot,
  type AppConfig,
  type AppRule,
  type BackupFileInfo,
  type ConfigBackupStatus,
  type CustomAppRule,
  type DictationStats,
  type DownloadProgress,
  type HinglishMode,
  type LastAppContext,
  type LastDictationMetrics,
  type LocalWhisperModel,
  type LocalWhisperProgress,
  type LocalWhisperStatus,
  type MicLevelTestResult,
  type OutputTemplate,
  type PasteMode,
  type ProjectDictionary,
  type RecentDictation,
  type RecordingMode,
  type ReplacementRule,
  type SessionStats,
  type SttLanguage,
  type UpdateCheckResult,
  type VoiceCommandRule,
  type VoiceMacro,
} from "../lib/tauri";

const BUILTIN_VOICE_COMMAND_PHRASES = new Set([
  "new paragraph",
  "new line",
  "exclamation mark",
  "question mark",
  "open paren",
  "close paren",
  "period",
  "colon",
]);

interface SettingsFormProps {
  section: "general" | "dictionary";
  config: AppConfig;
  keyStatus: Record<ApiKeySlot, boolean | null>;
  launchOnStartup: boolean;
  startupBusy: boolean;
  tauriAvailable: boolean;
  savingConfig: boolean;
  keyBusy: Record<ApiKeySlot, boolean>;
  onSaveConfig: (next: AppConfig) => Promise<void>;
  onSaveKey: (slot: ApiKeySlot, key: string) => Promise<boolean>;
  onDeleteKey: (slot: ApiKeySlot) => Promise<void>;
  onToggleStartup: (enabled: boolean) => Promise<void>;
  onSwitchTab?: (section: "general" | "dictionary") => void;
}

interface KeyControlProps {
  label: string;
  slot: ApiKeySlot;
  configured: boolean | null;
  busy: boolean;
  disabled: boolean;
  onSaveKey: (slot: ApiKeySlot, key: string) => Promise<boolean>;
  onDeleteKey: (slot: ApiKeySlot) => Promise<void>;
}

function ApiKeyRow({
  label,
  slot,
  configured,
  busy,
  disabled,
  onSaveKey,
  onDeleteKey,
}: KeyControlProps) {
  const inputRef = useRef<HTMLInputElement | null>(null);
  const [localError, setLocalError] = useState<string | null>(null);

  async function handleSave() {
    setLocalError(null);
    const raw = inputRef.current?.value.trim() ?? "";
    if (!raw) {
      setLocalError("Enter an API key before saving.");
      return;
    }

    const ok = await onSaveKey(slot, raw);
    // Clear the DOM input value immediately so raw keys never linger in memory or UI.
    if (inputRef.current) {
      inputRef.current.value = "";
    }
    if (!ok) {
      setLocalError("Failed to save API key to Windows Credential Manager.");
    }
  }

  return (
    <div className="space-y-1.5 border-t border-zinc-800/80 pt-3">
      <div className="flex items-center justify-between gap-2">
        <label
          htmlFor={`key-${slot}`}
          className="text-xs font-medium text-zinc-300"
        >
          {label}
        </label>
        <span
          className={`rounded-full border px-2 py-0.5 text-[11px] font-medium ${
            configured === true
              ? "border-emerald-500/40 bg-emerald-950/60 text-emerald-300"
              : configured === false
                ? "border-zinc-700 bg-zinc-950 text-zinc-400"
                : "border-zinc-800 bg-zinc-950 text-zinc-500"
          }`}
        >
          {configured === true
            ? "Configured"
            : configured === false
              ? "Not set"
              : "Unknown"}
        </span>
      </div>

      <div className="flex flex-wrap items-center gap-2">
        <input
          id={`key-${slot}`}
          ref={inputRef}
          type="password"
          autoComplete="off"
          spellCheck={false}
          disabled={disabled || busy}
          placeholder="Stored in Windows Credential Manager"
          className="min-w-0 flex-1 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 font-mono text-xs text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none disabled:opacity-50"
        />
        <button
          type="button"
          onClick={handleSave}
          disabled={disabled || busy}
          className="rounded-lg border border-zinc-600 bg-zinc-800 px-3 py-1.5 text-xs font-medium text-zinc-100 transition hover:bg-zinc-700 disabled:cursor-not-allowed disabled:opacity-45"
        >
          Save
        </button>
        <button
          type="button"
          onClick={() => void onDeleteKey(slot)}
          disabled={disabled || busy || configured === false}
          className="rounded-lg border border-rose-500/40 bg-zinc-950 px-3 py-1.5 text-xs font-medium text-rose-300 transition hover:bg-rose-950/60 disabled:cursor-not-allowed disabled:opacity-45"
        >
          Delete
        </button>
      </div>

      {localError && <p className="text-[11px] text-rose-300">{localError}</p>}
    </div>
  );
}

export function SettingsForm({
  section,
  config,
  keyStatus,
  launchOnStartup,
  startupBusy,
  tauriAvailable,
  savingConfig,
  keyBusy,
  onSaveConfig,
  onSaveKey,
  onDeleteKey,
  onToggleStartup,
  onSwitchTab,
}: SettingsFormProps) {
  const [draft, setDraft] = useState<AppConfig>({
    ...config,
    stt_language: config.stt_language ?? "en",
    hinglish_mode: config.hinglish_mode ?? "off",
    output_template: config.output_template ?? "plain",
    recording_mode: config.recording_mode ?? "toggle",
    hotkey_mode: config.hotkey_mode ?? "toggle",
    fast_path_short_phrases: config.fast_path_short_phrases ?? true,
    sound_cues_enabled: config.sound_cues_enabled ?? true,
    duck_audio_while_recording: config.duck_audio_while_recording ?? false,
    dock_pill_enabled: config.dock_pill_enabled ?? false,
    always_show_dock_pill: config.always_show_dock_pill ?? true,
    auto_hide_fullscreen: config.auto_hide_fullscreen ?? true,
    pause_hotkeys_in_fullscreen: config.pause_hotkeys_in_fullscreen ?? false,
    dock_idle_opacity: config.dock_idle_opacity ?? 65,
    toggle_dock_hotkey: config.toggle_dock_hotkey ?? "",
    pause_hotkey: config.pause_hotkey ?? "",
    undo_hotkey: config.undo_hotkey ?? "",
    copy_last_hotkey: config.copy_last_hotkey ?? "",
    retranscribe_hotkey: config.retranscribe_hotkey ?? "",
    scratchpad_hotkey: config.scratchpad_hotkey ?? "",
    dock_pill_x: config.dock_pill_x ?? null,
    dock_pill_y: config.dock_pill_y ?? null,
    input_device_name: config.input_device_name ?? null,
    project_dictionaries: config.project_dictionaries ?? [],
    active_project_dictionary: config.active_project_dictionary ?? null,
    voice_snippets: config.voice_snippets ?? [],
    custom_replacements: (config.custom_replacements ?? []).map((r) => ({ ...r })),
    voice_macros: config.voice_macros ?? [],
    clipboard_context_enabled: config.clipboard_context_enabled ?? false,
    auto_capture_selection: config.auto_capture_selection ?? true,
    auto_stop_silence_enabled: config.auto_stop_silence_enabled ?? false,
    auto_stop_silence_ms: config.auto_stop_silence_ms ?? 1800,
    local_whisper_enabled: config.local_whisper_enabled ?? false,
    local_whisper_auto_start: config.local_whisper_auto_start ?? true,
    local_whisper_model: config.local_whisper_model ?? "base.en",
    local_whisper_port: config.local_whisper_port ?? 8178,
    smart_modes_enabled: config.smart_modes_enabled ?? true,
    smart_app_formatting: config.smart_app_formatting ?? true,
    remove_filler_words: config.remove_filler_words ?? true,
    ensure_trailing_period: config.ensure_trailing_period ?? false,
    auto_capitalize_first: config.auto_capitalize_first ?? false,
    enable_voice_commands: config.enable_voice_commands ?? false,
    custom_voice_commands: (config.custom_voice_commands ?? []).map((r) => ({ ...r })),
    custom_filler_words: config.custom_filler_words ?? [],
    smart_app_list: config.smart_app_list ?? [...DEFAULT_SMART_APP_LIST],
    preserve_raw_apps: config.preserve_raw_apps ?? [],
    scratchpad_apps: config.scratchpad_apps ?? [],
    ignored_apps: config.ignored_apps ?? [],
    custom_app_rules: (config.custom_app_rules ?? []).map((r) => ({ ...r })),
    app_rules: (config.app_rules ?? []).map((r) => ({
      ...r,
      paste_mode: r.paste_mode ?? "ctrl_v",
    })),
  });
  const [inputDevices, setInputDevices] = useState<string[]>([]);
  const [micLevel, setMicLevel] = useState(0);
  const [lastMetrics, setLastMetrics] = useState<LastDictationMetrics | null>(null);
  const [recentDictations, setRecentDictations] = useState<RecentDictation[]>([]);
  const [recentStatus, setRecentStatus] = useState<string | null>(null);
  const [autostartEnabled, setAutostartEnabled] = useState(false);
  const [autostartBusy, setAutostartBusy] = useState(false);
  const [testingMic, setTestingMic] = useState(false);
  const [diagCopied, setDiagCopied] = useState(false);
  const [recordingHotkeyField, setRecordingHotkeyField] = useState<
    | "hotkey"
    | "edit_mode_hotkey"
    | "toggle_dock_hotkey"
    | "pause_hotkey"
    | "undo_hotkey"
    | "copy_last_hotkey"
    | "retranscribe_hotkey"
    | "scratchpad_hotkey"
    | null
  >(null);
  const [backupBusy, setBackupBusy] = useState(false);
  const [backupMessage, setBackupMessage] = useState<string | null>(null);
  const [backupError, setBackupError] = useState<string | null>(null);
  const [backupStatus, setBackupStatus] = useState<ConfigBackupStatus | null>(null);
  const [backupFiles, setBackupFiles] = useState<BackupFileInfo[]>([]);
  const [confirmRestoreSlot, setConfirmRestoreSlot] = useState<string | null>(null);
  const [showPasteImport, setShowPasteImport] = useState(false);
  const [pasteImportJson, setPasteImportJson] = useState("");
  const [exportCopied, setExportCopied] = useState(false);
  const [dictFilter, setDictFilter] = useState("");
  const backupFileInputRef = useRef<HTMLInputElement | null>(null);
  const [stats, setStats] = useState<DictationStats | null>(null);
  const [sessionStats, setSessionStats] = useState<SessionStats | null>(null);
  const [recentSearch, setRecentSearch] = useState("");
  const [pinnedOnly, setPinnedOnly] = useState(false);
  const [expandedEntryIds, setExpandedEntryIds] = useState<Record<number, boolean>>({});
  const [copiedPinnedCount, setCopiedPinnedCount] = useState<number | null>(null);
  const [copiedEntryId, setCopiedEntryId] = useState<number | null>(null);
  const [copiedExportMd, setCopiedExportMd] = useState(false);
  const [exportedHistoryFile, setExportedHistoryFile] = useState<string | null>(null);
  const [copiedShortcuts, setCopiedShortcuts] = useState(false);
  const [hotkeyHealth, setHotkeyHealth] = useState<string[]>([]);
  const [wavPath, setWavPath] = useState("");
  const [wavBusy, setWavBusy] = useState(false);
  const [wavError, setWavError] = useState<string | null>(null);
  const [wavResult, setWavResult] = useState<string | null>(null);
  const [wavCopied, setWavCopied] = useState(false);
  const [wavDragOver, setWavDragOver] = useState(false);
  const wavFileInputRef = useRef<HTMLInputElement | null>(null);
  const [replaceFrom, setReplaceFrom] = useState("");
  const [replaceTo, setReplaceTo] = useState("");
  const [cmdPhrase, setCmdPhrase] = useState("");
  const [cmdReplacement, setCmdReplacement] = useState("");
  const [cmdIoStatus, setCmdIoStatus] = useState<string | null>(null);
  const [cmdIoError, setCmdIoError] = useState<string | null>(null);
  const [cmdDupError, setCmdDupError] = useState<string | null>(null);
  const [confirmClearCmds, setConfirmClearCmds] = useState(false);
  const [confirmRevertUnsaved, setConfirmRevertUnsaved] = useState(false);
  const confirmRevertUnsavedTimerRef = useRef<number | null>(null);
  const [savingVoiceCmds, setSavingVoiceCmds] = useState(false);
  const [savedVoiceCmdsFlash, setSavedVoiceCmdsFlash] = useState(false);
  const savedVoiceCmdsTimerRef = useRef<number | null>(null);
  const [lastRemovedCmd, setLastRemovedCmd] = useState<{
    rule: VoiceCommandRule;
    index: number;
  } | null>(null);
  const [copiedPreview, setCopiedPreview] = useState(false);
  const [copiedPreviewInput, setCopiedPreviewInput] = useState(false);
  const copiedPreviewInputTimerRef = useRef<number | null>(null);
  const [copiedPreviewOutput, setCopiedPreviewOutput] = useState(false);
  const copiedPreviewOutputTimerRef = useRef<number | null>(null);
  const [pipelineLiveStatus, setPipelineLiveStatus] = useState("");
  const pipelineLiveStatusTimerRef = useRef<number | null>(null);
  const [showBuiltinMarkerChips, setShowBuiltinMarkerChips] = useState(true);
  const [copiedVisibleCmds, setCopiedVisibleCmds] = useState(false);
  const copiedVisibleCmdsTimerRef = useRef<number | null>(null);
  const [copiedCmdIdx, setCopiedCmdIdx] = useState<number | null>(null);
  const [copiedPairIdx, setCopiedPairIdx] = useState<number | null>(null);
  const [copiedDraftPair, setCopiedDraftPair] = useState(false);
  const copiedDraftPairTimerRef = useRef<number | null>(null);
  const [copiedEditPair, setCopiedEditPair] = useState(false);
  const copiedEditPairTimerRef = useRef<number | null>(null);
  const [copiedAllPairs, setCopiedAllPairs] = useState(false);
  const copiedAllPairsTimerRef = useRef<number | null>(null);
  const [copiedAllRules, setCopiedAllRules] = useState(false);
  const copiedAllRulesTimerRef = useRef<number | null>(null);
  const [cmdFilter, setCmdFilter] = useState("");
  const [showShadowedOnly, setShowShadowedOnly] = useState(false);
  const [editingCmdIdx, setEditingCmdIdx] = useState<number | null>(null);
  const [editCmdPhrase, setEditCmdPhrase] = useState("");
  const [editCmdReplacement, setEditCmdReplacement] = useState("");
  const [editCmdError, setEditCmdError] = useState<string | null>(null);
  const [showCmdImport, setShowCmdImport] = useState(false);
  const [cmdImportRaw, setCmdImportRaw] = useState("");
  const [polishPreviewInput, setPolishPreviewInput] = useState("");
  const [polishPreviewOutput, setPolishPreviewOutput] = useState("");
  const cmdFilterInputRef = useRef<HTMLInputElement | null>(null);
  const cmdPhraseInputRef = useRef<HTMLInputElement | null>(null);
  const editCmdPhraseInputRef = useRef<HTMLInputElement | null>(null);
  const polishPreviewInputRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    return () => {
      if (savedVoiceCmdsTimerRef.current !== null) {
        window.clearTimeout(savedVoiceCmdsTimerRef.current);
      }
      if (copiedAllPairsTimerRef.current !== null) {
        window.clearTimeout(copiedAllPairsTimerRef.current);
      }
      if (copiedAllRulesTimerRef.current !== null) {
        window.clearTimeout(copiedAllRulesTimerRef.current);
      }
      if (copiedDraftPairTimerRef.current !== null) {
        window.clearTimeout(copiedDraftPairTimerRef.current);
      }
      if (copiedEditPairTimerRef.current !== null) {
        window.clearTimeout(copiedEditPairTimerRef.current);
      }
      if (copiedPreviewInputTimerRef.current !== null) {
        window.clearTimeout(copiedPreviewInputTimerRef.current);
      }
      if (copiedPreviewOutputTimerRef.current !== null) {
        window.clearTimeout(copiedPreviewOutputTimerRef.current);
      }
      if (pipelineLiveStatusTimerRef.current !== null) {
        window.clearTimeout(pipelineLiveStatusTimerRef.current);
      }
      if (copiedVisibleCmdsTimerRef.current !== null) {
        window.clearTimeout(copiedVisibleCmdsTimerRef.current);
      }
      if (confirmRevertUnsavedTimerRef.current !== null) {
        window.clearTimeout(confirmRevertUnsavedTimerRef.current);
      }
    };
  }, []);

  useEffect(() => {
    if (editingCmdIdx === null) return;
    const raf = window.requestAnimationFrame(() => {
      const input = editCmdPhraseInputRef.current;
      if (!input) return;
      if (document.activeElement !== input) {
        input.focus();
      }
      input.select();
    });
    return () => window.cancelAnimationFrame(raf);
  }, [editingCmdIdx]);

  useEffect(() => {
    const draftCmds = draft.custom_voice_commands ?? [];
    const savedCmds = config.custom_voice_commands ?? [];
    const dirty =
      draft.enable_voice_commands !== (config.enable_voice_commands ?? false) ||
      draftCmds.length !== savedCmds.length ||
      draftCmds.some(
        (r, i) =>
          r.phrase !== savedCmds[i]?.phrase ||
          r.replacement !== savedCmds[i]?.replacement,
      );
    if (!dirty && confirmRevertUnsaved) {
      setConfirmRevertUnsaved(false);
      if (confirmRevertUnsavedTimerRef.current !== null) {
        window.clearTimeout(confirmRevertUnsavedTimerRef.current);
        confirmRevertUnsavedTimerRef.current = null;
      }
    }
  }, [
    draft.enable_voice_commands,
    draft.custom_voice_commands,
    config.enable_voice_commands,
    config.custom_voice_commands,
    confirmRevertUnsaved,
  ]);

  useEffect(() => {
    if (!showShadowedOnly) return;
    const count = (draft.custom_voice_commands ?? []).filter((r) =>
      BUILTIN_VOICE_COMMAND_PHRASES.has(r.phrase.trim().toLowerCase()),
    ).length;
    if (count === 0) {
      setShowShadowedOnly(false);
    }
  }, [showShadowedOnly, draft.custom_voice_commands]);

  useEffect(() => {
    if (!tauriAvailable || !polishPreviewInput) {
      setPolishPreviewOutput("");
      return;
    }
    let cancelled = false;
    const timer = window.setTimeout(() => {
      void previewProsePolish(polishPreviewInput)
        .then((res) => {
          if (!cancelled) setPolishPreviewOutput(res);
        })
        .catch(() => {
          if (!cancelled) setPolishPreviewOutput("");
        });
    }, 120);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [tauriAvailable, polishPreviewInput, config]);
  const [hotkeysPaused, setHotkeysPausedState] = useState(false);
  const [readinessDismissed, setReadinessDismissed] = useState(false);
  const [dockResetDone, setDockResetDone] = useState(false);
  const [dockVisualsResetDone, setDockVisualsResetDone] = useState(false);
  const [diagMdCopied, setDiagMdCopied] = useState(false);
  const [diagSummaryCopied, setDiagSummaryCopied] = useState(false);
  const [diagSavedFile, setDiagSavedFile] = useState<string | null>(null);
  const [diagSaveError, setDiagSaveError] = useState<string | null>(null);
  const [configPathCopied, setConfigPathCopied] = useState<"diag" | "backup" | null>(null);
  const [scratchpadOpen, setScratchpadOpen] = useState(false);
  const [scratchpadText, setScratchpadText] = useState("");
  const [scratchpadCopied, setScratchpadCopied] = useState(false);
  const [scratchpadCopiedCleared, setScratchpadCopiedCleared] = useState(false);
  const [dictateToScratchpad, setDictateToScratchpadState] = useState(false);
  const [canUndoClearScratchpad, setCanUndoClearScratchpad] = useState(false);
  const [scratchpadAppInput, setScratchpadAppInput] = useState("");
  const [addedPadId, setAddedPadId] = useState<number | null>(null);
  const [hasBufferedAudio, setHasBufferedAudio] = useState(false);
  const [retranscribing, setRetranscribing] = useState(false);
  const [smartAppInput, setSmartAppInput] = useState("");
  const [preserveRawInput, setPreserveRawInput] = useState("");
  const [ignoredAppInput, setIgnoredAppInput] = useState("");
  const [lastAppCtx, setLastAppCtx] = useState<LastAppContext | null>(null);
  const [lastAppCopied, setLastAppCopied] = useState(false);
  const [addedAppChip, setAddedAppChip] = useState<"raw" | "pad" | "ignore" | null>(null);
  const [updateInfo, setUpdateInfo] = useState<UpdateCheckResult | null>(null);
  const [checkingUpdate, setCheckingUpdate] = useState(false);
  const [updateError, setUpdateError] = useState<string | null>(null);
  const [whisperStatus, setWhisperStatus] = useState<LocalWhisperStatus | null>(null);
  const [whisperProgress, setWhisperProgress] = useState<LocalWhisperProgress | null>(null);
  const [downloadProgress, setDownloadProgress] = useState<DownloadProgress | null>(null);
  const [customRuleProc, setCustomRuleProc] = useState("");
  const [customRuleCategory, setCustomRuleCategory] = useState<CustomAppRule["category"]>("code_terminal");
  const [whisperBusy, setWhisperBusy] = useState(false);
  const [whisperInstallingServer, setWhisperInstallingServer] = useState(false);
  const [whisperError, setWhisperError] = useState<string | null>(null);
  const [vocabInput, setVocabInput] = useState("");
  const [projDictName, setProjDictName] = useState("");
  const [projDictMatch, setProjDictMatch] = useState("");
  const [projDictTerms, setProjDictTerms] = useState("");
  const [snippetTrigger, setSnippetTrigger] = useState("");
  const [snippetReplacement, setSnippetReplacement] = useState("");
  const [snippetAppFilter, setSnippetAppFilter] = useState("");
  const [snippetsExportCount, setSnippetsExportCount] = useState<number | null>(null);
  const [showSnippetImport, setShowSnippetImport] = useState(false);
  const [snippetImportJson, setSnippetImportJson] = useState("");
  const [snippetImportMsg, setSnippetImportMsg] = useState<string | null>(null);
  const [snippetImportErr, setSnippetImportErr] = useState<string | null>(null);
  const [copiedSnippetKey, setCopiedSnippetKey] = useState<string | null>(null);
  const [confirmClearAll, setConfirmClearAll] = useState(false);
  const [canUndoClearHistory, setCanUndoClearHistory] = useState(false);
  const [micTestBusy, setMicTestBusy] = useState(false);
  const [micTestResult, setMicTestResult] = useState<MicLevelTestResult | null>(null);
  const [micTestError, setMicTestError] = useState<string | null>(null);
  const [fillerInput, setFillerInput] = useState(
    (config.custom_filler_words ?? []).join(", "),
  );
  const [macroTrigger, setMacroTrigger] = useState("");
  const [macroExpansion, setMacroExpansion] = useState("");
  const [ruleExe, setRuleExe] = useState("");
  const [ruleNoPeriod, setRuleNoPeriod] = useState(false);
  const [ruleLowercase, setRuleLowercase] = useState(false);
  const [ruleSkipLlm, setRuleSkipLlm] = useState(false);
  const [ruleStyleHint, setRuleStyleHint] = useState("");
  const [rulePasteMode, setRulePasteMode] = useState<PasteMode>("ctrl_v");
  const [formError, setFormError] = useState<string | null>(null);

  useEffect(() => {
    if (!recordingHotkeyField) return;
    const handleKeyDown = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      if (e.key === "Escape") {
        setRecordingHotkeyField(null);
        return;
      }
      if (["Control", "Shift", "Alt", "Meta"].includes(e.key)) {
        return;
      }
      const parts: string[] = [];
      if (e.ctrlKey) parts.push("Ctrl");
      if (e.altKey) parts.push("Alt");
      if (e.shiftKey) parts.push("Shift");
      if (e.metaKey) parts.push("Super");
      if (parts.length === 0) {
        return;
      }
      const keyName =
        e.key === " "
          ? "Space"
          : e.key.length === 1
            ? e.key.toUpperCase()
            : e.key;
      parts.push(keyName);
      const combo = parts.join("+");
      setDraft((prev) => ({ ...prev, [recordingHotkeyField]: combo }));
      setRecordingHotkeyField(null);
    };
    window.addEventListener("keydown", handleKeyDown, true);
    return () => window.removeEventListener("keydown", handleKeyDown, true);
  }, [recordingHotkeyField]);

  useEffect(() => {
    if (recordingHotkeyField) return;
    const handleCustomRuleShortcut = (e: KeyboardEvent) => {
      if (
        e.altKey &&
        !e.ctrlKey &&
        !e.metaKey &&
        e.key.toLowerCase() === "n"
      ) {
        const input = cmdPhraseInputRef.current;
        if (!input || input.disabled) return;
        e.preventDefault();
        input.scrollIntoView({ behavior: "smooth", block: "center" });
        input.focus();
        return;
      }
      if (
        e.altKey &&
        !e.ctrlKey &&
        !e.metaKey &&
        e.key.toLowerCase() === "p"
      ) {
        const input = polishPreviewInputRef.current;
        if (!input || input.disabled) return;
        e.preventDefault();
        input.scrollIntoView({ behavior: "smooth", block: "center" });
        input.focus();
        return;
      }
      if (e.key !== "/" || e.ctrlKey || e.metaKey || e.altKey) return;
      const target = e.target as HTMLElement | null;
      if (
        target &&
        (["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName) ||
          target.isContentEditable)
      ) {
        return;
      }
      const input = cmdFilterInputRef.current;
      if (!input) return;
      e.preventDefault();
      input.scrollIntoView({ behavior: "smooth", block: "center" });
      input.focus();
    };
    window.addEventListener("keydown", handleCustomRuleShortcut);
    return () => window.removeEventListener("keydown", handleCustomRuleShortcut);
  }, [recordingHotkeyField]);

  useEffect(() => {
    if (!tauriAvailable || section !== "general") return;
    let disposed = false;
    let unlisten: (() => void) | null = null;
    void getHotkeysPaused()
      .then((paused) => {
        if (!disposed) setHotkeysPausedState(paused);
      })
      .catch(() => {});
    void onHotkeysPausedChanged((paused) => {
      if (!disposed) setHotkeysPausedState(paused);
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
  }, [tauriAvailable, section]);

  useEffect(() => {
    if (!tauriAvailable || section !== "general") return;
    let disposed = false;
    void getAutostartStatus()
      .then((enabled) => {
        if (!disposed) setAutostartEnabled(enabled);
      })
      .catch(() => {});
    return () => {
      disposed = true;
    };
  }, [tauriAvailable, section]);

  useEffect(() => {
    if (!tauriAvailable || section !== "general") return;
    let disposed = false;
    let unlisten: (() => void) | null = null;
    const refresh = () => {
      void getRecentDictations()
        .then((items) => {
          if (!disposed) setRecentDictations(items);
        })
        .catch(() => {});
      void getStats()
        .then((s) => {
          if (!disposed) setStats(s);
        })
        .catch(() => {});
      void getSessionStats()
        .then((ss) => {
          if (!disposed) setSessionStats(ss);
        })
        .catch(() => {});
      void hasLastAudio()
        .then((has) => {
          if (!disposed) setHasBufferedAudio(has);
        })
        .catch(() => {});
      void getHotkeyHealth()
        .then((issues) => {
          if (!disposed) setHotkeyHealth(issues);
        })
        .catch(() => {});
    };
    refresh();
    void onHistoryUpdated(refresh)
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
  }, [tauriAvailable, section]);

  useEffect(() => {
    if (!tauriAvailable || section !== "general") return;
    let disposed = false;
    let unlisten: (() => void) | null = null;
    void getLastDictationMetrics()
      .then((m) => {
        if (!disposed) setLastMetrics(m);
      })
      .catch(() => {});
    void onDictationMetrics((m) => {
      if (!disposed) setLastMetrics(m);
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
  }, [tauriAvailable, section]);

  useEffect(() => {
    if (!tauriAvailable || section !== "general") return;
    let disposed = false;
    let unlisten: (() => void) | null = null;
    let unlistenDl: (() => void) | null = null;
    void getLocalWhisperStatus()
      .then((s) => {
        if (!disposed) setWhisperStatus(s);
      })
      .catch(() => {});
    void onLocalWhisperProgress((p) => {
      if (!disposed) setWhisperProgress(p);
    })
      .then((fn) => {
        if (disposed) {
          fn();
        } else {
          unlisten = fn;
        }
      })
      .catch(() => {});
    void onLocalWhisperDownloadProgress((p) => {
      if (!disposed) setDownloadProgress(p);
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
      unlisten?.();
      unlistenDl?.();
    };
  }, [tauriAvailable, section]);

  async function handleInstallWhisperServer() {
    if (!tauriAvailable) return;
    setWhisperBusy(true);
    setWhisperInstallingServer(true);
    setWhisperError(null);
    setDownloadProgress({
      kind: "binary",
      id: "whisper-server.exe",
      downloaded_bytes: 0,
      total_bytes: null,
      percent: 0,
    });
    try {
      const next = await installLocalWhisperServer(false);
      setWhisperStatus(next);
    } catch (err) {
      setWhisperError(err instanceof Error ? err.message : String(err));
    } finally {
      setWhisperInstallingServer(false);
      setWhisperBusy(false);
      setDownloadProgress(null);
    }
  }

  async function handleDownloadWhisperModel() {
    if (!tauriAvailable) return;
    setWhisperBusy(true);
    setWhisperError(null);
    setWhisperProgress({
      model: draft.local_whisper_model,
      downloaded_bytes: 0,
      total_bytes: 0,
      percent: 0,
    });
    try {
      const next = await downloadLocalWhisperModel(draft.local_whisper_model);
      setWhisperStatus(next);
    } catch (err) {
      setWhisperError(err instanceof Error ? err.message : String(err));
    } finally {
      setWhisperBusy(false);
      setWhisperProgress(null);
      setDownloadProgress(null);
    }
  }

  async function handleToggleWhisperServer() {
    if (!tauriAvailable) return;
    setWhisperBusy(true);
    setWhisperError(null);
    try {
      const next = whisperStatus?.running
        ? await stopLocalWhisper()
        : await startLocalWhisper();
      setWhisperStatus(next);
    } catch (err) {
      setWhisperError(err instanceof Error ? err.message : String(err));
    } finally {
      setWhisperBusy(false);
    }
  }

  async function handleCheckForUpdates() {
    if (!tauriAvailable) return;
    setCheckingUpdate(true);
    setUpdateError(null);
    try {
      const res = await checkForUpdates();
      setUpdateInfo(res);
    } catch (err) {
      setUpdateError(err instanceof Error ? err.message : String(err));
    } finally {
      setCheckingUpdate(false);
    }
  }

  useEffect(() => {
    if (!tauriAvailable || section !== "general") return;
    let disposed = false;
    let unlistenPadMode: (() => void) | null = null;
    let unlistenPadUpdated: (() => void) | null = null;
    void listInputDevices()
      .then((devices) => {
        if (!disposed) setInputDevices(devices);
      })
      .catch(() => {});
    void getScratchpad()
      .then((text) => {
        if (!disposed) setScratchpadText(text);
      })
      .catch(() => {});
    void getDictateToScratchpad()
      .then((enabled) => {
        if (!disposed) setDictateToScratchpadState(enabled);
      })
      .catch(() => {});
    void getLastAppContext()
      .then((ctx) => {
        if (!disposed) setLastAppCtx(ctx);
      })
      .catch(() => {});
    void onScratchpadModeChanged((enabled) => {
      if (!disposed) setDictateToScratchpadState(enabled);
    })
      .then((fn) => {
        if (disposed) {
          fn();
        } else {
          unlistenPadMode = fn;
        }
      })
      .catch(() => {});
    void onScratchpadUpdated((text) => {
      if (!disposed) setScratchpadText(text);
    })
      .then((fn) => {
        if (disposed) {
          fn();
        } else {
          unlistenPadUpdated = fn;
        }
      })
      .catch(() => {});
    return () => {
      disposed = true;
      unlistenPadMode?.();
      unlistenPadUpdated?.();
    };
  }, [tauriAvailable, section]);

  useEffect(() => {
    if (!tauriAvailable || section !== "general") return;
    let disposed = false;
    void getConfigBackupStatus()
      .then((status) => {
        if (!disposed) setBackupStatus(status);
      })
      .catch(() => {});
    void getConfigBackupsInfo()
      .then((files) => {
        if (!disposed) setBackupFiles(files);
      })
      .catch(() => {});
    return () => {
      disposed = true;
    };
  }, [tauriAvailable, section, config]);

  useEffect(() => {
    if (!tauriAvailable || section !== "general") return;
    let disposed = false;
    let unlisten: (() => void) | null = null;
    void onAudioLevel((level) => {
      if (!disposed) setMicLevel(level);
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
  }, [tauriAvailable, section]);

  const sttUrlError = validateEndpointUrl(draft.stt_base_url);
  const llmUrlError = validateEndpointUrl(draft.llm_base_url);
  const maxSecondsInvalid =
    !Number.isFinite(draft.max_record_seconds) ||
    draft.max_record_seconds < 1 ||
    draft.max_record_seconds > 600;

  function addVocabTerm() {
    const terms = vocabInput
      .split(",")
      .map((t) => t.trim())
      .filter((t) => t.length > 0);
    if (terms.length === 0) return;
    setDraft((prev) => {
      const existing = new Set(prev.custom_vocabulary.map((t) => t.toLowerCase()));
      const next = [...prev.custom_vocabulary];
      for (const term of terms) {
        if (!existing.has(term.toLowerCase())) {
          existing.add(term.toLowerCase());
          next.push(term);
        }
      }
      return { ...prev, custom_vocabulary: next };
    });
    setVocabInput("");
  }

  function removeVocabTerm(term: string) {
    setDraft((prev) => ({
      ...prev,
      custom_vocabulary: prev.custom_vocabulary.filter((t) => t !== term),
    }));
  }

  function addSnippet() {
    const trigger = snippetTrigger.trim();
    const replacement = snippetReplacement;
    const app_filter = snippetAppFilter.trim();
    if (!trigger || !replacement.trim()) return;
    setDraft((prev) => ({
      ...prev,
      voice_snippets: [
        ...prev.voice_snippets.filter(
          (s) =>
            !(
              s.trigger.toLowerCase() === trigger.toLowerCase() &&
              (s.app_filter ?? "").trim().toLowerCase() ===
                app_filter.toLowerCase()
            ),
        ),
        { trigger, replacement, app_filter },
      ],
    }));
    setSnippetTrigger("");
    setSnippetReplacement("");
    setSnippetAppFilter("");
  }

  function removeSnippet(trigger: string, appFilter = "") {
    setDraft((prev) => ({
      ...prev,
      voice_snippets: prev.voice_snippets.filter(
        (s) =>
          !(
            s.trigger === trigger &&
            (s.app_filter ?? "").trim() === appFilter.trim()
          ),
      ),
    }));
  }

  function addMacro() {
    const trigger = macroTrigger.trim();
    const expansion = macroExpansion;
    if (!trigger || !expansion.trim()) return;
    const entry: VoiceMacro = { trigger, expansion };
    setDraft((prev) => ({
      ...prev,
      voice_macros: [
        ...prev.voice_macros.filter(
          (m) => m.trigger.toLowerCase() !== trigger.toLowerCase(),
        ),
        entry,
      ],
    }));
    setMacroTrigger("");
    setMacroExpansion("");
  }

  function removeMacro(trigger: string) {
    setDraft((prev) => ({
      ...prev,
      voice_macros: prev.voice_macros.filter((m) => m.trigger !== trigger),
    }));
  }

  function addAppRule() {
    const exe_name = ruleExe.trim();
    if (!exe_name) return;
    const newRule: AppRule = {
      exe_name,
      no_trailing_period: ruleNoPeriod,
      force_lowercase: ruleLowercase,
      skip_llm_cleanup: ruleSkipLlm,
      style_hint: ruleStyleHint.trim() ? ruleStyleHint.trim() : null,
      paste_mode: rulePasteMode,
    };
    setDraft((prev) => ({
      ...prev,
      app_rules: [
        ...prev.app_rules.filter(
          (r) => r.exe_name.toLowerCase() !== exe_name.toLowerCase(),
        ),
        newRule,
      ],
    }));
    setRuleExe("");
    setRuleNoPeriod(false);
    setRuleLowercase(false);
    setRuleSkipLlm(false);
    setRuleStyleHint("");
    setRulePasteMode("ctrl_v");
  }

  function updateAppRulePasteMode(exe_name: string, paste_mode: PasteMode) {
    setDraft((prev) => ({
      ...prev,
      app_rules: prev.app_rules.map((r) =>
        r.exe_name === exe_name ? { ...r, paste_mode } : r,
      ),
    }));
  }

  function toggleAppRuleFlag(
    exe_name: string,
    field: "no_trailing_period" | "force_lowercase" | "skip_llm_cleanup",
  ) {
    setDraft((prev) => ({
      ...prev,
      app_rules: prev.app_rules.map((r) =>
        r.exe_name === exe_name ? { ...r, [field]: !r[field] } : r,
      ),
    }));
  }

  function removeAppRule(exe_name: string) {
    setDraft((prev) => ({
      ...prev,
      app_rules: prev.app_rules.filter((r) => r.exe_name !== exe_name),
    }));
  }

  function addProjectDictionary() {
    const name = projDictName.trim();
    if (!name) return;
    const terms = projDictTerms
      .split(",")
      .map((t) => t.trim())
      .filter((t) => t.length > 0);
    const entry: ProjectDictionary = {
      name,
      window_title_match: projDictMatch.trim() ? projDictMatch.trim() : null,
      terms,
    };
    setDraft((prev) => ({
      ...prev,
      project_dictionaries: [
        ...prev.project_dictionaries.filter(
          (d) => d.name.toLowerCase() !== name.toLowerCase(),
        ),
        entry,
      ],
    }));
    setProjDictName("");
    setProjDictMatch("");
    setProjDictTerms("");
  }

  function setActiveProjectDict(name: string | null) {
    setDraft((prev) => ({
      ...prev,
      active_project_dictionary: name,
    }));
  }

  function removeProjectDictionary(name: string) {
    setDraft((prev) => ({
      ...prev,
      project_dictionaries: prev.project_dictionaries.filter(
        (d) => d.name !== name,
      ),
      active_project_dictionary:
        prev.active_project_dictionary === name
          ? null
          : prev.active_project_dictionary,
    }));
  }

  async function handleSubmit(event: FormEvent) {
    event.preventDefault();
    setFormError(null);

    if (sttUrlError) {
      setFormError(`STT URL: ${sttUrlError}`);
      return;
    }
    if (llmUrlError) {
      setFormError(`LLM URL: ${llmUrlError}`);
      return;
    }
    if (!draft.stt_model.trim() || !draft.llm_model.trim()) {
      setFormError("STT and LLM model names cannot be empty.");
      return;
    }
    if (!draft.hotkey.trim() || !draft.edit_mode_hotkey.trim()) {
      setFormError("Dictation and Edit Mode hotkeys cannot be empty.");
      return;
    }
    if (
      draft.hotkey.trim().toLowerCase() ===
      draft.edit_mode_hotkey.trim().toLowerCase()
    ) {
      setFormError("Dictation hotkey and Edit Mode hotkey must be different.");
      return;
    }
    const toggleDockTrimmed = draft.toggle_dock_hotkey.trim();
    if (
      toggleDockTrimmed &&
      (toggleDockTrimmed.toLowerCase() === draft.hotkey.trim().toLowerCase() ||
        toggleDockTrimmed.toLowerCase() ===
          draft.edit_mode_hotkey.trim().toLowerCase())
    ) {
      setFormError(
        "Toggle Pill hotkey must differ from Dictation and Edit Mode hotkeys.",
      );
      return;
    }
    const pauseTrimmed = draft.pause_hotkey.trim();
    if (
      pauseTrimmed &&
      (pauseTrimmed.toLowerCase() === draft.hotkey.trim().toLowerCase() ||
        pauseTrimmed.toLowerCase() ===
          draft.edit_mode_hotkey.trim().toLowerCase() ||
        (toggleDockTrimmed &&
          pauseTrimmed.toLowerCase() === toggleDockTrimmed.toLowerCase()))
    ) {
      setFormError(
        "Pause / Resume hotkey must differ from Dictation, Edit Mode, and Toggle Pill hotkeys.",
      );
      return;
    }
    const undoTrimmed = draft.undo_hotkey.trim();
    if (
      undoTrimmed &&
      (undoTrimmed.toLowerCase() === draft.hotkey.trim().toLowerCase() ||
        undoTrimmed.toLowerCase() ===
          draft.edit_mode_hotkey.trim().toLowerCase() ||
        (toggleDockTrimmed &&
          undoTrimmed.toLowerCase() === toggleDockTrimmed.toLowerCase()) ||
        (pauseTrimmed &&
          undoTrimmed.toLowerCase() === pauseTrimmed.toLowerCase()))
    ) {
      setFormError(
        "Quick-Undo hotkey must differ from Dictation, Edit Mode, Toggle Pill, and Pause hotkeys.",
      );
      return;
    }
    const copyLastTrimmed = draft.copy_last_hotkey.trim();
    const retranscribeTrimmed = draft.retranscribe_hotkey.trim();
    const scratchpadTrimmed = draft.scratchpad_hotkey.trim();
    const allHotkeys = [
      ["Dictation", draft.hotkey.trim()],
      ["Edit Mode", draft.edit_mode_hotkey.trim()],
      ["Toggle Pill", toggleDockTrimmed],
      ["Pause / Resume", pauseTrimmed],
      ["Quick-Undo", undoTrimmed],
      ["Copy Last", copyLastTrimmed],
      ["Re-Transcribe", retranscribeTrimmed],
      ["Scratchpad", scratchpadTrimmed],
    ] as const;
    for (let i = 0; i < allHotkeys.length; i += 1) {
      const [labelA, valA] = allHotkeys[i];
      if (!valA) continue;
      for (let j = i + 1; j < allHotkeys.length; j += 1) {
        const [labelB, valB] = allHotkeys[j];
        if (valB && valA.toLowerCase() === valB.toLowerCase()) {
          setFormError(`${labelA} hotkey conflicts with ${labelB} hotkey.`);
          return;
        }
      }
    }
    if (maxSecondsInvalid) {
      setFormError("Max record duration must be between 1 and 600 seconds.");
      return;
    }

    await onSaveConfig({
      ...draft,
      stt_base_url: draft.stt_base_url.trim(),
      stt_model: draft.stt_model.trim(),
      llm_base_url: draft.llm_base_url.trim(),
      llm_model: draft.llm_model.trim(),
      hotkey: draft.hotkey.trim(),
      edit_mode_hotkey: draft.edit_mode_hotkey.trim(),
      toggle_dock_hotkey: toggleDockTrimmed,
      pause_hotkey: pauseTrimmed,
      undo_hotkey: undoTrimmed,
      copy_last_hotkey: copyLastTrimmed,
      retranscribe_hotkey: retranscribeTrimmed,
      scratchpad_hotkey: scratchpadTrimmed,
      dock_idle_opacity: Math.min(100, Math.max(30, Math.round(draft.dock_idle_opacity))),
      cleanup_prompt: draft.cleanup_prompt.trim(),
    });
  }

  const micStatusLabel =
    micLevel <= 0.01
      ? "Idle — press Start Recording or hotkey to test"
      : micLevel < 0.16
        ? "Too quiet"
        : "Good level";

  const selectedModelInstalled =
    whisperStatus?.models?.find((m) => m.id === draft.local_whisper_model)?.installed ??
    (whisperStatus?.model === draft.local_whisper_model ? whisperStatus.model_installed : false);

  const modelBadgeSuffix = (id: LocalWhisperModel) => {
    const info = whisperStatus?.models?.find((m) => m.id === id);
    if (!info) return "";
    return info.installed ? " — ✓ Installed" : " — Not downloaded";
  };

  const addCustomVoiceCommand = (): string | null => {
    const phrase = cmdPhrase.trim();
    if (!phrase) return null;
    const isDup = (draft.custom_voice_commands ?? []).some(
      (r) => r.phrase.trim().toLowerCase() === phrase.toLowerCase(),
    );
    if (isDup) {
      setCmdDupError("Phrase already exists.");
      return null;
    }
    setCmdDupError(null);
    setDraft((prev) => ({
      ...prev,
      custom_voice_commands: [
        ...(prev.custom_voice_commands ?? []),
        { phrase, replacement: cmdReplacement },
      ],
    }));
    setCmdPhrase("");
    setCmdReplacement("");
    cmdPhraseInputRef.current?.focus();
    return phrase;
  };

  const addAndTestCustomVoiceCommand = () => {
    if (!cmdReplacement.trim()) return;
    const added = addCustomVoiceCommand();
    if (!added) return;
    setCopiedPreview(false);
    setPolishPreviewInput(added);
    polishPreviewInputRef.current?.scrollIntoView({
      behavior: "smooth",
      block: "center",
    });
    polishPreviewInputRef.current?.focus();
  };

  const swapAddCustomVoiceCommandInputs = () => {
    if (!cmdPhrase && !cmdReplacement) return;
    setCmdPhrase(cmdReplacement);
    setCmdReplacement(cmdPhrase);
    setCmdDupError(null);
    cmdPhraseInputRef.current?.focus();
  };

  const clearAddCustomVoiceCommandInputs = () => {
    setCmdPhrase("");
    setCmdReplacement("");
    setCmdDupError(null);
    cmdPhraseInputRef.current?.focus();
  };

  const getCustomVoiceCommandFilterState = () => {
    const allRules = draft.custom_voice_commands ?? [];
    const shadowedCount = allRules.filter((r) =>
      BUILTIN_VOICE_COMMAND_PHRASES.has(r.phrase.trim().toLowerCase()),
    ).length;
    const q = cmdFilter.trim().toLowerCase();
    const shadowActive = showShadowedOnly && shadowedCount > 0;
    const isFiltered = Boolean(q) || shadowActive;
    const filteredRules = isFiltered
      ? allRules.filter((rule) => {
          if (
            shadowActive &&
            !BUILTIN_VOICE_COMMAND_PHRASES.has(
              rule.phrase.trim().toLowerCase(),
            )
          ) {
            return false;
          }
          if (!q) return true;
          return (
            rule.phrase.toLowerCase().includes(q) ||
            rule.replacement.toLowerCase().includes(q)
          );
        })
      : allRules;
    return { allRules, isFiltered, filteredRules };
  };

  const loadAllRulesIntoPreview = () => {
    const { allRules, isFiltered, filteredRules } =
      getCustomVoiceCommandFilterState();
    const source = isFiltered ? filteredRules : allRules;
    const phrases = source
      .map((r) => r.phrase.trim())
      .filter((p) => p.length > 0)
      .slice(0, 10);
    if (phrases.length === 0) return;
    setCopiedPreview(false);
    setPolishPreviewInput(phrases.join(" — "));
    polishPreviewInputRef.current?.focus();
  };

  const usePreviewAsCustomVoiceCommand = () => {
    const phrase = polishPreviewInput.trim();
    if (!phrase || !polishPreviewOutput || phrase === polishPreviewOutput) {
      return;
    }
    const normalized = phrase.toLowerCase();
    const allRules = draft.custom_voice_commands ?? [];
    const matchIdx = allRules.findIndex(
      (r) => r.phrase.trim().toLowerCase() === normalized,
    );
    if (matchIdx >= 0) {
      setCmdFilter("");
      setShowShadowedOnly(false);
      startEditCustomVoiceCommand(matchIdx, allRules[matchIdx]);
      window.requestAnimationFrame(() => {
        document
          .getElementById(`custom-voice-rule-${matchIdx}`)
          ?.scrollIntoView({
            behavior: "smooth",
            block: "center",
          });
      });
      return;
    }
    setCmdPhrase(phrase);
    setCmdReplacement(polishPreviewOutput);
    setCmdDupError(null);
    cmdPhraseInputRef.current?.scrollIntoView({
      behavior: "smooth",
      block: "center",
    });
    cmdPhraseInputRef.current?.focus();
  };

  const announcePipelineStatus = (message: string) => {
    setPipelineLiveStatus(message);
    if (pipelineLiveStatusTimerRef.current !== null) {
      window.clearTimeout(pipelineLiveStatusTimerRef.current);
    }
    pipelineLiveStatusTimerRef.current = window.setTimeout(() => {
      setPipelineLiveStatus("");
      pipelineLiveStatusTimerRef.current = null;
    }, 1600);
  };

  const copyPreviewInput = () => {
    if (!tauriAvailable || !polishPreviewInput) return;
    void copyTextToClipboard(polishPreviewInput)
      .then(() => {
        setCopiedPreviewInput(true);
        announcePipelineStatus("Pipeline input copied to clipboard.");
        if (copiedPreviewInputTimerRef.current !== null) {
          window.clearTimeout(copiedPreviewInputTimerRef.current);
        }
        copiedPreviewInputTimerRef.current = window.setTimeout(() => {
          setCopiedPreviewInput(false);
          copiedPreviewInputTimerRef.current = null;
        }, 1600);
      })
      .catch(() => {});
  };

  const copyPreviewOutput = () => {
    if (!tauriAvailable || !polishPreviewOutput) return;
    void copyTextToClipboard(polishPreviewOutput)
      .then(() => {
        setCopiedPreviewOutput(true);
        announcePipelineStatus("Pipeline output copied to clipboard.");
        if (copiedPreviewOutputTimerRef.current !== null) {
          window.clearTimeout(copiedPreviewOutputTimerRef.current);
        }
        copiedPreviewOutputTimerRef.current = window.setTimeout(() => {
          setCopiedPreviewOutput(false);
          copiedPreviewOutputTimerRef.current = null;
        }, 1600);
      })
      .catch(() => {});
  };

  const swapPreviewInputOutput = () => {
    const trimmedIn = polishPreviewInput.trim();
    if (
      !trimmedIn ||
      !polishPreviewOutput ||
      trimmedIn === polishPreviewOutput
    ) {
      return;
    }
    setPolishPreviewInput(polishPreviewOutput);
    setCopiedPreview(false);
    announcePipelineStatus("Swapped pipeline output into input.");
    polishPreviewInputRef.current?.focus();
  };

  const clearPreview = () => {
    setPolishPreviewInput("");
    setPolishPreviewOutput("");
    setCopiedPreview(false);
    announcePipelineStatus("Pipeline test input cleared.");
    polishPreviewInputRef.current?.focus();
  };

  const focusRuleFilter = () => {
    if ((draft.custom_voice_commands?.length ?? 0) === 0) return;
    const input = cmdFilterInputRef.current;
    if (!input) return;
    input.scrollIntoView({ behavior: "smooth", block: "center" });
    input.focus();
    input.select();
  };

  const focusPipelineInput = () => {
    const input = polishPreviewInputRef.current;
    if (!input) return;
    input.scrollIntoView({ behavior: "smooth", block: "center" });
    input.focus();
    input.select();
  };

  const focusNewRuleInput = () => {
    const input = cmdPhraseInputRef.current;
    if (!input || input.disabled) return;
    input.scrollIntoView({ behavior: "smooth", block: "center" });
    input.focus();
    input.select();
  };

  const resetRuleFilters = () => {
    setCmdFilter("");
    setShowShadowedOnly(false);
    window.requestAnimationFrame(() => {
      cmdFilterInputRef.current?.focus();
    });
  };

  const revertVoiceCommandChanges = () => {
    setDraft((prev) => ({
      ...prev,
      enable_voice_commands: config.enable_voice_commands ?? false,
      custom_voice_commands: (config.custom_voice_commands ?? []).map((r) => ({
        ...r,
      })),
    }));
    cancelEditCustomVoiceCommand();
    setLastRemovedCmd(null);
    setConfirmClearCmds(false);
    setConfirmRevertUnsaved(false);
    if (confirmRevertUnsavedTimerRef.current !== null) {
      window.clearTimeout(confirmRevertUnsavedTimerRef.current);
      confirmRevertUnsavedTimerRef.current = null;
    }
    setCmdDupError(null);
    setCopiedCmdIdx(null);
    setCopiedPairIdx(null);
    setCmdIoStatus("Reverted unsaved rule changes.");
    window.setTimeout(() => setCmdIoStatus(null), 1800);
  };

  const moveCustomVoiceCommand = (index: number, delta: -1 | 1) => {
    setDraft((prev) => {
      const list = [...(prev.custom_voice_commands ?? [])];
      const target = index + delta;
      if (
        index < 0 ||
        index >= list.length ||
        target < 0 ||
        target >= list.length
      ) {
        return prev;
      }
      const [item] = list.splice(index, 1);
      list.splice(target, 0, item);
      return { ...prev, custom_voice_commands: list };
    });
  };

  const sortCustomVoiceCommandsAZ = () => {
    const current = draft.custom_voice_commands ?? [];
    if (current.length < 2) return;
    const sortedAsc = [...current].sort((a, b) =>
      a.phrase.localeCompare(b.phrase, undefined, { sensitivity: "base" }),
    );
    const isAlreadyAsc = sortedAsc.every(
      (r, i) =>
        r.phrase === current[i].phrase &&
        r.replacement === current[i].replacement,
    );
    const nextRules = isAlreadyAsc ? [...sortedAsc].reverse() : sortedAsc;
    setCopiedCmdIdx(null);
    setCopiedPairIdx(null);
    cancelEditCustomVoiceCommand();
    setDraft((prev) => ({
      ...prev,
      custom_voice_commands: nextRules,
    }));
    setCmdIoStatus(isAlreadyAsc ? "Sorted rules Z–A." : "Sorted rules A–Z.");
    window.setTimeout(() => setCmdIoStatus(null), 1800);
  };

  const startEditCustomVoiceCommand = (
    idx: number,
    rule: { phrase: string; replacement: string },
  ) => {
    setEditingCmdIdx(idx);
    setEditCmdPhrase(rule.phrase);
    setEditCmdReplacement(rule.replacement);
    setEditCmdError(null);
  };

  const cancelEditCustomVoiceCommand = (restoreFocus = false) => {
    const prevIdx = editingCmdIdx;
    setEditingCmdIdx(null);
    setEditCmdError(null);
    if (restoreFocus && prevIdx !== null) {
      window.requestAnimationFrame(() => {
        const row = document.getElementById(`custom-voice-rule-${prevIdx}`);
        const editBtn = row?.querySelector<HTMLButtonElement>(
          'button[data-rule-edit-btn="true"]',
        );
        editBtn?.focus();
      });
    }
  };

  const swapEditCustomVoiceCommandInputs = () => {
    if (!editCmdPhrase && !editCmdReplacement) return;
    setEditCmdPhrase(editCmdReplacement);
    setEditCmdReplacement(editCmdPhrase);
    setEditCmdError(null);
    editCmdPhraseInputRef.current?.focus();
  };

  const testEditingCustomVoiceCommand = () => {
    const phrase = editCmdPhrase.trim();
    if (!phrase) return;
    setCopiedPreview(false);
    setPolishPreviewInput(phrase);
    polishPreviewInputRef.current?.scrollIntoView({
      behavior: "smooth",
      block: "center",
    });
    polishPreviewInputRef.current?.focus();
  };

  const revertEditCustomVoiceCommandInputs = () => {
    if (editingCmdIdx === null) return;
    const orig = (draft.custom_voice_commands ?? [])[editingCmdIdx];
    if (!orig) return;
    setEditCmdPhrase(orig.phrase);
    setEditCmdReplacement(orig.replacement);
    setEditCmdError(null);
    editCmdPhraseInputRef.current?.focus();
  };

  const saveEditCustomVoiceCommand = () => {
    if (editingCmdIdx === null) return;
    const phrase = editCmdPhrase.trim();
    if (!phrase) {
      setEditCmdError("Phrase cannot be empty.");
      return;
    }
    const isDup = (draft.custom_voice_commands ?? []).some(
      (r, i) =>
        i !== editingCmdIdx &&
        r.phrase.trim().toLowerCase() === phrase.toLowerCase(),
    );
    if (isDup) {
      setEditCmdError("Phrase already exists.");
      return;
    }
    setDraft((prev) => ({
      ...prev,
      custom_voice_commands: (prev.custom_voice_commands ?? []).map((r, i) =>
        i === editingCmdIdx ? { phrase, replacement: editCmdReplacement } : r,
      ),
    }));
    cancelEditCustomVoiceCommand();
  };

  const saveVoiceCommandChangesNow = () => {
    if (!tauriAvailable || savingVoiceCmds) return;
    setSavingVoiceCmds(true);
    setCmdIoError(null);
    void updateConfig({
      ...config,
      enable_voice_commands: draft.enable_voice_commands,
      custom_voice_commands: draft.custom_voice_commands ?? [],
    })
      .then(() => {
        setLastRemovedCmd(null);
        setCmdIoStatus("Saved spoken command settings.");
        setSavedVoiceCmdsFlash(true);
        if (savedVoiceCmdsTimerRef.current !== null) {
          window.clearTimeout(savedVoiceCmdsTimerRef.current);
        }
        savedVoiceCmdsTimerRef.current = window.setTimeout(() => {
          setSavedVoiceCmdsFlash(false);
          savedVoiceCmdsTimerRef.current = null;
        }, 1800);
        window.setTimeout(() => setCmdIoStatus(null), 2200);
        if (polishPreviewInput) {
          void previewProsePolish(polishPreviewInput)
            .then((res) => setPolishPreviewOutput(res))
            .catch(() => {});
        }
      })
      .catch((err) =>
        setCmdIoError(err instanceof Error ? err.message : String(err)),
      )
      .finally(() => setSavingVoiceCmds(false));
  };

  const undoRemoveCustomVoiceCommand = () => {
    if (!lastRemovedCmd) return;
    const { rule, index } = lastRemovedCmd;
    const current = draft.custom_voice_commands ?? [];
    const isDup = current.some(
      (r) => r.phrase.trim().toLowerCase() === rule.phrase.trim().toLowerCase(),
    );
    if (isDup) {
      setLastRemovedCmd(null);
      setCmdDupError("Phrase already exists.");
      return;
    }
    const insertAt = Math.min(Math.max(0, index), current.length);
    const next = [...current];
    next.splice(insertAt, 0, rule);
    setDraft((prev) => ({
      ...prev,
      custom_voice_commands: next,
    }));
    setCmdDupError(null);
    setLastRemovedCmd(null);
  };

  const draftVoiceCmds = draft.custom_voice_commands ?? [];
  const savedVoiceCmds = config.custom_voice_commands ?? [];
  const hasUnsavedVoiceCommandChanges =
    draft.enable_voice_commands !== (config.enable_voice_commands ?? false) ||
    draftVoiceCmds.length !== savedVoiceCmds.length ||
    draftVoiceCmds.some(
      (r, i) =>
        r.phrase !== savedVoiceCmds[i]?.phrase ||
        r.replacement !== savedVoiceCmds[i]?.replacement,
    );

  const jumpToSection = (
    targetSection: "general" | "dictionary",
    anchorId: string,
  ) => {
    const scroll = () => {
      document
        .getElementById(anchorId)
        ?.scrollIntoView({ behavior: "smooth", block: "start" });
    };
    if (section !== targetSection && onSwitchTab) {
      onSwitchTab(targetSection);
      window.setTimeout(scroll, 40);
      return;
    }
    scroll();
  };

  return (
    <form onSubmit={handleSubmit} className="space-y-5">
      <div
        id="settings-jump-header"
        className="sticky top-0 z-10 flex scroll-mt-4 flex-wrap items-center gap-1.5 rounded-xl border border-zinc-800/90 bg-zinc-950/90 px-2.5 py-2 backdrop-blur"
      >
        <span className="mr-1 text-[10px] font-medium text-zinc-500">Jump:</span>
        {(
          [
            ["General", "general", "section-general"],
            ["Audio", "general", "section-audio"],
            ["Scratchpad", "general", "section-scratchpad"],
            ["Snippets", "dictionary", "section-snippets"],
            ["History", "general", "section-history"],
            ["Backup", "general", "section-backup"],
          ] as const
        ).map(([label, targetSection, anchorId]) => (
          <button
            key={label}
            type="button"
            onClick={() => jumpToSection(targetSection, anchorId)}
            className={`rounded-full border px-2.5 py-0.5 text-[10px] font-medium transition-colors ${
              section === targetSection
                ? "border-zinc-700 bg-zinc-900 text-zinc-200 hover:border-zinc-500 hover:text-white"
                : "border-zinc-800 bg-zinc-950 text-zinc-400 hover:border-zinc-600 hover:text-zinc-200"
            }`}
          >
            {label}
          </button>
        ))}
      </div>

      {hotkeysPaused && (
        <div
          role="status"
          className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-amber-600/60 bg-amber-950/40 px-3 py-2 text-[11px] text-amber-200"
        >
          <span>Hotkeys are paused — dictation shortcuts won&apos;t fire.</span>
          <button
            type="button"
            disabled={!tauriAvailable}
            onClick={() => {
              void setHotkeysPaused(false)
                .then((next) => setHotkeysPausedState(next))
                .catch(() => {});
            }}
            className="shrink-0 rounded border border-amber-500/70 bg-amber-900/50 px-2.5 py-0.5 text-[10px] font-medium text-amber-100 hover:bg-amber-800/60 disabled:opacity-45"
          >
            Resume
          </button>
        </div>
      )}

      {section === "general" && (
        <>
          <div id="section-general" className="scroll-mt-14" />
          {!readinessDismissed && (
            <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-zinc-800 bg-zinc-900/70 px-3.5 py-2.5 text-[11px]">
              <div className="flex flex-wrap items-center gap-3">
                <span className="font-semibold text-zinc-200">Readiness</span>
                <span
                  className={
                    inputDevices.length > 0 ? "text-emerald-300" : "text-amber-300"
                  }
                >
                  {inputDevices.length > 0 ? "✓ Mic" : "• No Mic"}
                </span>
                <span
                  className={
                    whisperStatus?.binary_installed && whisperStatus?.model_installed
                      ? "text-emerald-300"
                      : "text-amber-300"
                  }
                >
                  {whisperStatus?.binary_installed && whisperStatus?.model_installed
                    ? "✓ Local Model"
                    : "• Local Model Missing"}
                </span>
                <span
                  className={hotkeysPaused ? "text-amber-300" : "text-emerald-300"}
                >
                  {hotkeysPaused ? "⏸ Hotkeys Paused" : "✓ Hotkeys Active"}
                </span>
              </div>
              <div className="flex items-center gap-2">
                <button
                  type="button"
                  disabled={!tauriAvailable}
                  onClick={() => {
                    void setHotkeysPaused(!hotkeysPaused)
                      .then((next) => setHotkeysPausedState(next))
                      .catch(() => {});
                  }}
                  className={`rounded border px-2 py-0.5 text-[10px] font-medium ${
                    hotkeysPaused
                      ? "border-emerald-600/60 bg-emerald-950/50 text-emerald-200"
                      : "border-zinc-700 bg-zinc-950 text-zinc-200 hover:bg-zinc-800"
                  }`}
                >
                  {hotkeysPaused ? "Resume Hotkeys" : "Pause Hotkeys"}
                </button>
                <button
                  type="button"
                  onClick={() => setReadinessDismissed(true)}
                  className="text-zinc-500 hover:text-zinc-300"
                >
                  Dismiss
                </button>
              </div>
            </div>
          )}
          <section className="rounded-xl border border-zinc-800 bg-zinc-900/70 p-4 space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h2 className="text-sm font-semibold text-zinc-100">
              Speech-to-Text (STT)
            </h2>
            <p className="text-xs text-zinc-400">
              OpenAI-compatible `/audio/transcriptions` endpoint.
            </p>
          </div>
          <div className="flex items-center gap-1.5">
            <button
              type="button"
              onClick={() =>
                setDraft((prev) => ({
                  ...prev,
                  stt_base_url: GROQ_PRESET.stt_base_url,
                  stt_model: GROQ_PRESET.stt_model,
                }))
              }
              className="rounded-md border border-zinc-700 bg-zinc-950 px-2.5 py-1 text-[11px] font-medium text-zinc-300 hover:border-zinc-500 hover:text-white"
            >
              Groq
            </button>
            <button
              type="button"
              onClick={() =>
                setDraft((prev) => ({
                  ...prev,
                  stt_base_url: LOCAL_WHISPER_PRESET.stt_base_url,
                  stt_model: LOCAL_WHISPER_PRESET.stt_model,
                }))
              }
              className="rounded-md border border-emerald-700/60 bg-zinc-950 px-2.5 py-1 text-[11px] font-medium text-emerald-300 hover:border-emerald-500 hover:text-emerald-200"
            >
              Use Local Whisper (Offline)
            </button>
            <button
              type="button"
              onClick={() =>
                setDraft((prev) => ({
                  ...prev,
                  stt_base_url: OLLAMA_PRESET.base_url,
                }))
              }
              className="rounded-md border border-zinc-700 bg-zinc-950 px-2.5 py-1 text-[11px] font-medium text-zinc-300 hover:border-zinc-500 hover:text-white"
            >
              Local Ollama URL
            </button>
          </div>
        </div>

        <div className="grid gap-3 sm:grid-cols-2">
          <div className="space-y-1">
            <label htmlFor="stt-url" className="text-xs font-medium text-zinc-300">
              Base URL
            </label>
            <input
              id="stt-url"
              type="text"
              value={draft.stt_base_url}
              onChange={(e) =>
                setDraft((prev) => ({ ...prev, stt_base_url: e.target.value }))
              }
              className="w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 font-mono text-xs text-zinc-100 focus:border-zinc-400 focus:outline-none"
            />
            {sttUrlError && (
              <p className="text-[11px] text-amber-300">{sttUrlError}</p>
            )}
          </div>

          <div className="space-y-1">
            <label htmlFor="stt-model" className="text-xs font-medium text-zinc-300">
              Model
            </label>
            <input
              id="stt-model"
              type="text"
              value={draft.stt_model}
              onChange={(e) =>
                setDraft((prev) => ({ ...prev, stt_model: e.target.value }))
              }
              className="w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 font-mono text-xs text-zinc-100 focus:border-zinc-400 focus:outline-none"
            />
          </div>
        </div>

        <ApiKeyRow
          label="STT API Key"
          slot="stt_api_key"
          configured={keyStatus.stt_api_key}
          busy={keyBusy.stt_api_key}
          disabled={!tauriAvailable}
          onSaveKey={onSaveKey}
          onDeleteKey={onDeleteKey}
        />

        <div className="space-y-3 border-t border-zinc-800/80 pt-3">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div>
              <h3 className="text-xs font-semibold text-zinc-200">
                Local Offline STT (whisper.cpp)
              </h3>
              <p className="text-[11px] text-zinc-500">
                Runs on <code className="font-mono">127.0.0.1</code> with no cloud API key required.
              </p>
            </div>
            <div className="flex flex-wrap items-center gap-3">
              <label className="inline-flex items-center gap-2 text-xs text-zinc-200">
                <input
                  type="checkbox"
                  aria-label="Use Local Whisper (Offline, No API Key)"
                  checked={draft.local_whisper_enabled}
                  onChange={(e) =>
                    setDraft((prev) => ({
                      ...prev,
                      local_whisper_enabled: e.target.checked,
                    }))
                  }
                  className="h-4 w-4 accent-emerald-500"
                />
                Use Local Whisper (Offline)
              </label>
              <label className="inline-flex items-center gap-2 text-xs text-zinc-300">
                <input
                  type="checkbox"
                  aria-label="Auto-start server on launch"
                  checked={draft.local_whisper_auto_start}
                  onChange={(e) =>
                    setDraft((prev) => ({
                      ...prev,
                      local_whisper_auto_start: e.target.checked,
                    }))
                  }
                  className="h-4 w-4 accent-emerald-500"
                />
                Auto-start server on launch
              </label>
            </div>
          </div>

          <div className="grid gap-3 sm:grid-cols-[1.4fr_0.8fr]">
            <div className="space-y-1">
              <label htmlFor="local-whisper-model" className="text-xs font-medium text-zinc-300">
                Model
              </label>
              <select
                id="local-whisper-model"
                value={draft.local_whisper_model}
                onChange={(e) =>
                  setDraft((prev) => ({
                    ...prev,
                    local_whisper_model: e.target.value as LocalWhisperModel,
                  }))
                }
                className="w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 text-xs text-zinc-100 focus:border-zinc-400 focus:outline-none"
              >
                <option value="tiny.en">tiny.en (~75 MiB, Fast){modelBadgeSuffix("tiny.en")}</option>
                <option value="base.en">base.en (~141 MiB, Balanced){modelBadgeSuffix("base.en")}</option>
                <option value="small.en">small.en (~466 MiB, Accurate){modelBadgeSuffix("small.en")}</option>
                <option value="base">base (~141 MiB, Multilingual){modelBadgeSuffix("base")}</option>
                <option value="small">small (~466 MiB, Multilingual){modelBadgeSuffix("small")}</option>
              </select>
            </div>

            <div className="space-y-1">
              <label htmlFor="local-whisper-port" className="text-xs font-medium text-zinc-300">
                Loopback Port
              </label>
              <input
                id="local-whisper-port"
                type="number"
                min={1024}
                max={65535}
                value={draft.local_whisper_port}
                onChange={(e) =>
                  setDraft((prev) => ({
                    ...prev,
                    local_whisper_port: Number(e.target.value),
                  }))
                }
                className="w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 font-mono text-xs text-zinc-100 focus:border-zinc-400 focus:outline-none"
              />
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-2 text-[11px]">
            <span
              className={`rounded-full border px-2 py-0.5 ${
                whisperStatus?.binary_installed
                  ? "border-emerald-500/40 bg-emerald-950/60 text-emerald-300"
                  : "border-zinc-700 bg-zinc-950 text-zinc-400"
              }`}
            >
              Server Binary: {whisperStatus?.binary_installed ? "Installed" : "Not Installed"}
            </span>
            <span
              className={`rounded-full border px-2 py-0.5 ${
                selectedModelInstalled
                  ? "border-emerald-500/40 bg-emerald-950/60 text-emerald-300"
                  : "border-zinc-700 bg-zinc-950 text-zinc-400"
              }`}
            >
              Model ({draft.local_whisper_model}): {selectedModelInstalled ? "Ready" : "Not Downloaded"}
            </span>
            <span
              className={`rounded-full border px-2 py-0.5 ${
                whisperStatus?.running
                  ? "border-emerald-500/40 bg-emerald-950/60 text-emerald-300"
                  : "border-zinc-700 bg-zinc-950 text-zinc-400"
              }`}
            >
              Server: {whisperStatus?.running ? "Running" : "Stopped"}
            </span>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            {!whisperStatus?.binary_installed && (
              <button
                type="button"
                disabled={!tauriAvailable || whisperBusy}
                onClick={() => void handleInstallWhisperServer()}
                className="rounded-lg border border-sky-600/60 bg-sky-950/60 px-3 py-1.5 text-xs font-medium text-sky-200 hover:bg-sky-900/60 disabled:opacity-45"
              >
                {whisperInstallingServer
                  ? "Installing Server..."
                  : "Install Server (Windows x64)"}
              </button>
            )}
            <button
              type="button"
              disabled={!tauriAvailable || whisperBusy}
              onClick={() => void handleDownloadWhisperModel()}
              className="rounded-lg border border-zinc-700 bg-zinc-800 px-3 py-1.5 text-xs font-medium text-zinc-100 hover:bg-zinc-700 disabled:opacity-45"
            >
              {whisperBusy && whisperProgress ? "Downloading..." : "Download Model"}
            </button>
            <button
              type="button"
              disabled={
                !tauriAvailable ||
                whisperBusy ||
                (!whisperStatus?.running &&
                  (!whisperStatus?.binary_installed || !whisperStatus?.model_installed))
              }
              onClick={() => void handleToggleWhisperServer()}
              className="rounded-lg border border-emerald-600/60 bg-zinc-950 px-3 py-1.5 text-xs font-medium text-emerald-300 hover:bg-emerald-950/50 disabled:opacity-45"
            >
              {whisperStatus?.running ? "Stop Server" : "Start Server"}
            </button>
          </div>

          {(downloadProgress || whisperProgress) && (() => {
            const dl = downloadProgress;
            const downloadedMiB = (
              (dl ? dl.downloaded_bytes : whisperProgress?.downloaded_bytes ?? 0) /
              (1024 * 1024)
            ).toFixed(1);
            const totalRaw = dl ? dl.total_bytes : whisperProgress?.total_bytes ?? 0;
            const totalMiB = totalRaw && totalRaw > 0 ? (totalRaw / (1024 * 1024)).toFixed(1) : null;
            const pct = dl ? dl.percent : whisperProgress?.percent ?? null;
            const label = dl
              ? dl.kind === "binary"
                ? "Downloading whisper-server.exe..."
                : `Downloading ${dl.id}...`
              : `Downloading ${whisperProgress?.model ?? "model"}...`;
            return (
              <div className="space-y-1">
                <div className="flex justify-between font-mono text-[10px] text-zinc-400">
                  <span>{label}</span>
                  <span>
                    {pct !== null ? `${pct}% · ` : ""}
                    {totalMiB ? `${downloadedMiB} / ${totalMiB} MiB` : `${downloadedMiB} MiB`}
                  </span>
                </div>
                <div className="h-1.5 w-full overflow-hidden rounded-full bg-zinc-800">
                  <div
                    style={{ width: `${pct ?? 20}%` }}
                    className={`h-full bg-emerald-500 transition-[width] duration-100 ${
                      pct === null ? "animate-pulse" : ""
                    }`}
                  />
                </div>
              </div>
            );
          })()}

          {whisperStatus?.running && whisperStatus.model !== draft.local_whisper_model && (
            <p className="text-[11px] text-amber-300">
              Model changed to <code className="font-mono">{draft.local_whisper_model}</code>. Save Settings, then stop and start the server to load the new model.
            </p>
          )}

          {whisperError && (
            <p className="text-[11px] text-rose-300">{whisperError}</p>
          )}

          <p className="text-[11px] text-zinc-500">
            Place <code className="font-mono text-zinc-400">whisper-server.exe</code> in{" "}
            <code className="font-mono text-zinc-400">
              {whisperStatus?.install_dir || "%LOCALAPPDATA%\\FlowingPen\\local_whisper\\"}
            </code>{" "}
            if not already installed. Save Settings after changing model or port.
          </p>
        </div>
      </section>

      <section className="rounded-xl border border-zinc-800 bg-zinc-900/70 p-4 space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h2 className="text-sm font-semibold text-zinc-100">
              LLM Cleanup &amp; Edit Mode
            </h2>
            <p className="text-xs text-zinc-400">
              OpenAI-compatible `/chat/completions` endpoint.
            </p>
          </div>
          <div className="flex items-center gap-1.5">
            <button
              type="button"
              onClick={() =>
                setDraft((prev) => ({
                  ...prev,
                  llm_base_url: GROQ_PRESET.llm_base_url,
                  llm_model: GROQ_PRESET.llm_model,
                }))
              }
              className="rounded-md border border-zinc-700 bg-zinc-950 px-2.5 py-1 text-[11px] font-medium text-zinc-300 hover:border-zinc-500 hover:text-white"
            >
              Groq
            </button>
            <button
              type="button"
              onClick={() =>
                setDraft((prev) => ({
                  ...prev,
                  llm_base_url: OLLAMA_PRESET.base_url,
                  llm_model: OLLAMA_PRESET.llm_model,
                }))
              }
              className="rounded-md border border-zinc-700 bg-zinc-950 px-2.5 py-1 text-[11px] font-medium text-zinc-300 hover:border-zinc-500 hover:text-white"
            >
              Local Ollama
            </button>
          </div>
        </div>

        <div className="grid gap-3 sm:grid-cols-2">
          <div className="space-y-1">
            <label htmlFor="llm-url" className="text-xs font-medium text-zinc-300">
              Base URL
            </label>
            <input
              id="llm-url"
              type="text"
              value={draft.llm_base_url}
              onChange={(e) =>
                setDraft((prev) => ({ ...prev, llm_base_url: e.target.value }))
              }
              className="w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 font-mono text-xs text-zinc-100 focus:border-zinc-400 focus:outline-none"
            />
            {llmUrlError && (
              <p className="text-[11px] text-amber-300">{llmUrlError}</p>
            )}
          </div>

          <div className="space-y-1">
            <label htmlFor="llm-model" className="text-xs font-medium text-zinc-300">
              Model
            </label>
            <input
              id="llm-model"
              type="text"
              value={draft.llm_model}
              onChange={(e) =>
                setDraft((prev) => ({ ...prev, llm_model: e.target.value }))
              }
              className="w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 font-mono text-xs text-zinc-100 focus:border-zinc-400 focus:outline-none"
            />
          </div>
        </div>

        <ApiKeyRow
          label="LLM API Key"
          slot="llm_api_key"
          configured={keyStatus.llm_api_key}
          busy={keyBusy.llm_api_key}
          disabled={!tauriAvailable}
          onSaveKey={onSaveKey}
          onDeleteKey={onDeleteKey}
        />
      </section>

      <section className="rounded-xl border border-zinc-800 bg-zinc-900/70 p-4 space-y-4">
        <h2 className="text-sm font-semibold text-zinc-100">General Settings</h2>

        <div className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-zinc-800 bg-zinc-950/70 px-3 py-2">
          <div>
            <p className="text-xs font-medium text-zinc-200">Hotkey Mode</p>
            <p className="text-[11px] text-zinc-500">
              {draft.hotkey_mode === "push_to_talk"
                ? "Hold the dictation hotkey to speak; release to transcribe and paste."
                : "Press once to start recording and press again to stop."}
            </p>
          </div>
          <div className="inline-flex rounded-lg border border-zinc-700 bg-zinc-900 p-0.5">
            {(
              [
                { id: "toggle", label: "Toggle" },
                { id: "push_to_talk", label: "Push-to-Talk" },
              ] as const
            ).map((option) => {
              const active = draft.hotkey_mode === option.id;
              return (
                <button
                  key={option.id}
                  type="button"
                  aria-pressed={active}
                  onClick={() =>
                    setDraft((prev) => ({ ...prev, hotkey_mode: option.id }))
                  }
                  className={`rounded-md px-3 py-1 text-[11px] font-medium transition-colors ${
                    active
                      ? "bg-emerald-600 text-white"
                      : "text-zinc-400 hover:text-zinc-100"
                  }`}
                >
                  {option.label}
                </button>
              );
            })}
          </div>
        </div>

        <div className="grid gap-3 sm:grid-cols-3">
          <div className="space-y-1">
            <label htmlFor="hotkey" className="text-xs font-medium text-zinc-300">
              Dictation Hotkey
            </label>
            <div className="flex gap-1.5">
              <input
                id="hotkey"
                type="text"
                value={draft.hotkey}
                onChange={(e) =>
                  setDraft((prev) => ({ ...prev, hotkey: e.target.value }))
                }
                className="min-w-0 flex-1 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 font-mono text-xs text-zinc-100 focus:border-zinc-400 focus:outline-none"
              />
              <button
                type="button"
                onClick={() =>
                  setRecordingHotkeyField((prev) =>
                    prev === "hotkey" ? null : "hotkey",
                  )
                }
                className={`shrink-0 rounded-lg border px-2.5 py-1.5 text-[11px] font-medium ${
                  recordingHotkeyField === "hotkey"
                    ? "border-emerald-500/70 bg-emerald-950/60 text-emerald-200"
                    : "border-zinc-700 bg-zinc-900 text-zinc-200 hover:bg-zinc-800"
                }`}
              >
                {recordingHotkeyField === "hotkey" ? "Press keys…" : "Record"}
              </button>
            </div>
            <p className="text-[11px] text-zinc-500">
              {recordingHotkeyField === "hotkey"
                ? "Press a combo (Esc to cancel), then Save."
                : "Updates live on save (no restart)."}
            </p>
          </div>

          <div className="space-y-1">
            <label
              htmlFor="edit-hotkey"
              className="text-xs font-medium text-zinc-300"
            >
              Edit Mode Hotkey
            </label>
            <div className="flex gap-1.5">
              <input
                id="edit-hotkey"
                type="text"
                value={draft.edit_mode_hotkey}
                onChange={(e) =>
                  setDraft((prev) => ({
                    ...prev,
                    edit_mode_hotkey: e.target.value,
                  }))
                }
                className="min-w-0 flex-1 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 font-mono text-xs text-zinc-100 focus:border-zinc-400 focus:outline-none"
              />
              <button
                type="button"
                onClick={() =>
                  setRecordingHotkeyField((prev) =>
                    prev === "edit_mode_hotkey" ? null : "edit_mode_hotkey",
                  )
                }
                className={`shrink-0 rounded-lg border px-2.5 py-1.5 text-[11px] font-medium ${
                  recordingHotkeyField === "edit_mode_hotkey"
                    ? "border-emerald-500/70 bg-emerald-950/60 text-emerald-200"
                    : "border-zinc-700 bg-zinc-900 text-zinc-200 hover:bg-zinc-800"
                }`}
              >
                {recordingHotkeyField === "edit_mode_hotkey"
                  ? "Press keys…"
                  : "Record"}
              </button>
            </div>
            <p className="text-[11px] text-zinc-500">
              {recordingHotkeyField === "edit_mode_hotkey"
                ? "Press a combo (Esc to cancel), then Save."
                : "Captures selection via Ctrl+C."}
            </p>
          </div>

          <div className="space-y-1">
            <label
              htmlFor="toggle-dock-hotkey"
              className="text-xs font-medium text-zinc-300"
            >
              Toggle Pill Hotkey{" "}
              <span className="font-normal text-zinc-500">(optional)</span>
            </label>
            <div className="flex gap-1.5">
              <input
                id="toggle-dock-hotkey"
                type="text"
                placeholder="e.g. Ctrl+Shift+D"
                value={draft.toggle_dock_hotkey}
                onChange={(e) =>
                  setDraft((prev) => ({
                    ...prev,
                    toggle_dock_hotkey: e.target.value,
                  }))
                }
                className="min-w-0 flex-1 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 font-mono text-xs text-zinc-100 placeholder:text-zinc-600 focus:border-zinc-400 focus:outline-none"
              />
              <button
                type="button"
                onClick={() =>
                  setRecordingHotkeyField((prev) =>
                    prev === "toggle_dock_hotkey" ? null : "toggle_dock_hotkey",
                  )
                }
                className={`shrink-0 rounded-lg border px-2.5 py-1.5 text-[11px] font-medium ${
                  recordingHotkeyField === "toggle_dock_hotkey"
                    ? "border-emerald-500/70 bg-emerald-950/60 text-emerald-200"
                    : "border-zinc-700 bg-zinc-900 text-zinc-200 hover:bg-zinc-800"
                }`}
              >
                {recordingHotkeyField === "toggle_dock_hotkey"
                  ? "Press keys…"
                  : "Record"}
              </button>
              {draft.toggle_dock_hotkey && (
                <button
                  type="button"
                  onClick={() =>
                    setDraft((prev) => ({ ...prev, toggle_dock_hotkey: "" }))
                  }
                  className="shrink-0 rounded-lg border border-zinc-700 bg-zinc-900 px-2 py-1.5 text-[11px] text-zinc-400 hover:text-zinc-100"
                >
                  Clear
                </button>
              )}
            </div>
            <p className="text-[11px] text-zinc-500">
              {recordingHotkeyField === "toggle_dock_hotkey"
                ? "Press a combo (Esc to cancel), then Save."
                : "Show or hide the floating mic pill during screen shares."}
            </p>
          </div>

          <div className="space-y-1">
            <label
              htmlFor="pause-hotkey"
              className="text-xs font-medium text-zinc-300"
            >
              Pause / Resume Hotkey{" "}
              <span className="font-normal text-zinc-500">(optional)</span>
            </label>
            <div className="flex gap-1.5">
              <input
                id="pause-hotkey"
                type="text"
                placeholder="e.g. Ctrl+Shift+P"
                value={draft.pause_hotkey}
                onChange={(e) =>
                  setDraft((prev) => ({
                    ...prev,
                    pause_hotkey: e.target.value,
                  }))
                }
                className="min-w-0 flex-1 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 font-mono text-xs text-zinc-100 placeholder:text-zinc-600 focus:border-zinc-400 focus:outline-none"
              />
              <button
                type="button"
                onClick={() =>
                  setRecordingHotkeyField((prev) =>
                    prev === "pause_hotkey" ? null : "pause_hotkey",
                  )
                }
                className={`shrink-0 rounded-lg border px-2.5 py-1.5 text-[11px] font-medium ${
                  recordingHotkeyField === "pause_hotkey"
                    ? "border-emerald-500/70 bg-emerald-950/60 text-emerald-200"
                    : "border-zinc-700 bg-zinc-900 text-zinc-200 hover:bg-zinc-800"
                }`}
              >
                {recordingHotkeyField === "pause_hotkey"
                  ? "Press keys…"
                  : "Record"}
              </button>
              {draft.pause_hotkey && (
                <button
                  type="button"
                  onClick={() =>
                    setDraft((prev) => ({ ...prev, pause_hotkey: "" }))
                  }
                  className="shrink-0 rounded-lg border border-zinc-700 bg-zinc-900 px-2 py-1.5 text-[11px] text-zinc-400 hover:text-zinc-100"
                >
                  Clear
                </button>
              )}
            </div>
            <p className="text-[11px] text-zinc-500">
              {recordingHotkeyField === "pause_hotkey"
                ? "Press a combo (Esc to cancel), then Save."
                : "Temporarily pause or resume all global hotkeys."}
            </p>
          </div>

          <div className="space-y-1">
            <label
              htmlFor="undo-hotkey"
              className="text-xs font-medium text-zinc-300"
            >
              Quick-Undo Hotkey{" "}
              <span className="font-normal text-zinc-500">(optional)</span>
            </label>
            <div className="flex gap-1.5">
              <input
                id="undo-hotkey"
                type="text"
                placeholder="e.g. Ctrl+Shift+Z"
                value={draft.undo_hotkey}
                onChange={(e) =>
                  setDraft((prev) => ({
                    ...prev,
                    undo_hotkey: e.target.value,
                  }))
                }
                className="min-w-0 flex-1 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 font-mono text-xs text-zinc-100 placeholder:text-zinc-600 focus:border-zinc-400 focus:outline-none"
              />
              <button
                type="button"
                onClick={() =>
                  setRecordingHotkeyField((prev) =>
                    prev === "undo_hotkey" ? null : "undo_hotkey",
                  )
                }
                className={`shrink-0 rounded-lg border px-2.5 py-1.5 text-[11px] font-medium ${
                  recordingHotkeyField === "undo_hotkey"
                    ? "border-emerald-500/70 bg-emerald-950/60 text-emerald-200"
                    : "border-zinc-700 bg-zinc-900 text-zinc-200 hover:bg-zinc-800"
                }`}
              >
                {recordingHotkeyField === "undo_hotkey"
                  ? "Press keys…"
                  : "Record"}
              </button>
              {draft.undo_hotkey && (
                <button
                  type="button"
                  onClick={() =>
                    setDraft((prev) => ({ ...prev, undo_hotkey: "" }))
                  }
                  className="shrink-0 rounded-lg border border-zinc-700 bg-zinc-900 px-2 py-1.5 text-[11px] text-zinc-400 hover:text-zinc-100"
                >
                  Clear
                </button>
              )}
            </div>
            <p className="text-[11px] text-zinc-500">
              {recordingHotkeyField === "undo_hotkey"
                ? "Press a combo (Esc to cancel), then Save."
                : "Undoes the last dictation & restores previous clipboard."}
            </p>
          </div>

          <div className="space-y-1">
            <label
              htmlFor="copy-last-hotkey"
              className="text-xs font-medium text-zinc-300"
            >
              Copy Last Hotkey{" "}
              <span className="font-normal text-zinc-500">(optional)</span>
            </label>
            <div className="flex gap-1.5">
              <input
                id="copy-last-hotkey"
                type="text"
                placeholder="e.g. Ctrl+Shift+C"
                value={draft.copy_last_hotkey}
                onChange={(e) =>
                  setDraft((prev) => ({
                    ...prev,
                    copy_last_hotkey: e.target.value,
                  }))
                }
                className="min-w-0 flex-1 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 font-mono text-xs text-zinc-100 placeholder:text-zinc-600 focus:border-zinc-400 focus:outline-none"
              />
              <button
                type="button"
                onClick={() =>
                  setRecordingHotkeyField((prev) =>
                    prev === "copy_last_hotkey" ? null : "copy_last_hotkey",
                  )
                }
                className={`shrink-0 rounded-lg border px-2.5 py-1.5 text-[11px] font-medium ${
                  recordingHotkeyField === "copy_last_hotkey"
                    ? "border-emerald-500/70 bg-emerald-950/60 text-emerald-200"
                    : "border-zinc-700 bg-zinc-900 text-zinc-200 hover:bg-zinc-800"
                }`}
              >
                {recordingHotkeyField === "copy_last_hotkey"
                  ? "Press keys…"
                  : "Record"}
              </button>
              {draft.copy_last_hotkey && (
                <button
                  type="button"
                  onClick={() =>
                    setDraft((prev) => ({ ...prev, copy_last_hotkey: "" }))
                  }
                  className="shrink-0 rounded-lg border border-zinc-700 bg-zinc-900 px-2 py-1.5 text-[11px] text-zinc-400 hover:text-zinc-100"
                >
                  Clear
                </button>
              )}
            </div>
            <p className="text-[11px] text-zinc-500">
              {recordingHotkeyField === "copy_last_hotkey"
                ? "Press a combo (Esc to cancel), then Save."
                : "Copies the most recent dictation to clipboard."}
            </p>
          </div>

          <div className="space-y-1">
            <label
              htmlFor="retranscribe-hotkey"
              className="text-xs font-medium text-zinc-300"
            >
              Re-Transcribe Hotkey{" "}
              <span className="font-normal text-zinc-500">(optional)</span>
            </label>
            <div className="flex gap-1.5">
              <input
                id="retranscribe-hotkey"
                type="text"
                placeholder="e.g. Ctrl+Shift+R"
                value={draft.retranscribe_hotkey}
                onChange={(e) =>
                  setDraft((prev) => ({
                    ...prev,
                    retranscribe_hotkey: e.target.value,
                  }))
                }
                className="min-w-0 flex-1 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 font-mono text-xs text-zinc-100 placeholder:text-zinc-600 focus:border-zinc-400 focus:outline-none"
              />
              <button
                type="button"
                onClick={() =>
                  setRecordingHotkeyField((prev) =>
                    prev === "retranscribe_hotkey"
                      ? null
                      : "retranscribe_hotkey",
                  )
                }
                className={`shrink-0 rounded-lg border px-2.5 py-1.5 text-[11px] font-medium ${
                  recordingHotkeyField === "retranscribe_hotkey"
                    ? "border-emerald-500/70 bg-emerald-950/60 text-emerald-200"
                    : "border-zinc-700 bg-zinc-900 text-zinc-200 hover:bg-zinc-800"
                }`}
              >
                {recordingHotkeyField === "retranscribe_hotkey"
                  ? "Press keys…"
                  : "Record"}
              </button>
              {draft.retranscribe_hotkey && (
                <button
                  type="button"
                  onClick={() =>
                    setDraft((prev) => ({ ...prev, retranscribe_hotkey: "" }))
                  }
                  className="shrink-0 rounded-lg border border-zinc-700 bg-zinc-900 px-2 py-1.5 text-[11px] text-zinc-400 hover:text-zinc-100"
                >
                  Clear
                </button>
              )}
            </div>
            <p className="text-[11px] text-zinc-500">
              {recordingHotkeyField === "retranscribe_hotkey"
                ? "Press a combo (Esc to cancel), then Save."
                : "Re-transcribes the last RAM-only audio to clipboard."}
            </p>
          </div>

          <div className="space-y-1">
            <label
              htmlFor="scratchpad-hotkey"
              className="text-xs font-medium text-zinc-300"
            >
              Scratchpad Hotkey{" "}
              <span className="font-normal text-zinc-500">(optional)</span>
            </label>
            <div className="flex gap-1.5">
              <input
                id="scratchpad-hotkey"
                type="text"
                placeholder="e.g. Ctrl+Shift+S"
                value={draft.scratchpad_hotkey}
                onChange={(e) =>
                  setDraft((prev) => ({
                    ...prev,
                    scratchpad_hotkey: e.target.value,
                  }))
                }
                className="min-w-0 flex-1 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 font-mono text-xs text-zinc-100 placeholder:text-zinc-600 focus:border-zinc-400 focus:outline-none"
              />
              <button
                type="button"
                onClick={() =>
                  setRecordingHotkeyField((prev) =>
                    prev === "scratchpad_hotkey" ? null : "scratchpad_hotkey",
                  )
                }
                className={`shrink-0 rounded-lg border px-2.5 py-1.5 text-[11px] font-medium ${
                  recordingHotkeyField === "scratchpad_hotkey"
                    ? "border-emerald-500/70 bg-emerald-950/60 text-emerald-200"
                    : "border-zinc-700 bg-zinc-900 text-zinc-200 hover:bg-zinc-800"
                }`}
              >
                {recordingHotkeyField === "scratchpad_hotkey"
                  ? "Press keys…"
                  : "Record"}
              </button>
              {draft.scratchpad_hotkey && (
                <button
                  type="button"
                  onClick={() =>
                    setDraft((prev) => ({ ...prev, scratchpad_hotkey: "" }))
                  }
                  className="shrink-0 rounded-lg border border-zinc-700 bg-zinc-900 px-2 py-1.5 text-[11px] text-zinc-400 hover:text-zinc-100"
                >
                  Clear
                </button>
              )}
            </div>
            <p className="text-[11px] text-zinc-500">
              {recordingHotkeyField === "scratchpad_hotkey"
                ? "Press a combo (Esc to cancel), then Save."
                : "Toggles Dictate to Scratchpad mode from anywhere."}
            </p>
          </div>

          <div className="flex flex-wrap items-center gap-2 rounded-lg border border-zinc-800 bg-zinc-950/70 px-3 py-1.5 sm:col-span-3">
            <span className="text-[10px] font-medium text-zinc-400">
              Hotkey Health:
            </span>
            {hotkeyHealth.length === 0 ? (
              <span className="rounded border border-emerald-700/50 bg-emerald-950/40 px-2 py-0.5 text-[11px] font-medium text-emerald-300">
                All hotkeys valid
              </span>
            ) : (
              hotkeyHealth.map((msg, idx) => (
                <span
                  key={idx}
                  className="rounded border border-amber-700/60 bg-amber-950/40 px-2 py-0.5 text-[11px] text-amber-200"
                >
                  {msg}
                </span>
              ))
            )}
          </div>

          <div className="space-y-1.5 rounded-lg border border-zinc-800 bg-zinc-950/70 px-3 py-2 sm:col-span-3">
            <div className="flex items-center justify-between gap-2">
              <span className="text-[10px] font-medium text-zinc-400">
                Active Shortcuts
              </span>
              <div className="flex items-center gap-1.5">
                <span className="rounded border border-zinc-700 bg-zinc-900 px-1.5 py-0.5 font-mono text-[10px] text-emerald-300">
                  {draft.hotkey_mode === "push_to_talk" ? "Push-to-Talk" : "Toggle"}
                </span>
                <button
                  type="button"
                  disabled={!tauriAvailable}
                  onClick={() => {
                    const modeLabel =
                      draft.hotkey_mode === "push_to_talk" ? "Push-to-Talk" : "Toggle";
                    const rows = [
                      ["Dictate", draft.hotkey],
                      ["Edit Mode", draft.edit_mode_hotkey],
                      ["Toggle Dock", draft.toggle_dock_hotkey],
                      ["Pause / Resume", draft.pause_hotkey],
                      ["Quick-Undo", draft.undo_hotkey],
                      ["Copy Last", draft.copy_last_hotkey],
                      ["Re-Transcribe", draft.retranscribe_hotkey],
                      ["Scratchpad", draft.scratchpad_hotkey],
                    ]
                      .map(([label, val]) => `- **${label}:** \`${val.trim() || "Unset"}\``)
                      .join("\n");
                    const md = `### Flowing Pen Active Shortcuts\n- **Hotkey Mode:** \`${modeLabel}\`\n${rows}`;
                    void copyTextToClipboard(md)
                      .then(() => {
                        setCopiedShortcuts(true);
                        window.setTimeout(() => setCopiedShortcuts(false), 1800);
                      })
                      .catch(() => {});
                  }}
                  className="rounded border border-zinc-700 bg-zinc-900 px-2 py-0.5 text-[10px] font-medium text-zinc-300 hover:bg-zinc-800 disabled:opacity-45"
                >
                  {copiedShortcuts ? "Copied ✓" : "Copy"}
                </button>
              </div>
            </div>
            <div className="grid grid-cols-2 gap-1.5 text-[10px] sm:grid-cols-4">
              {(
                [
                  ["Dictate", draft.hotkey],
                  ["Edit Mode", draft.edit_mode_hotkey],
                  ["Toggle Dock", draft.toggle_dock_hotkey],
                  ["Pause / Resume", draft.pause_hotkey],
                  ["Quick-Undo", draft.undo_hotkey],
                  ["Copy Last", draft.copy_last_hotkey],
                  ["Re-Transcribe", draft.retranscribe_hotkey],
                  ["Scratchpad", draft.scratchpad_hotkey],
                ] as const
              ).map(([label, binding]) => (
                <div
                  key={label}
                  className="rounded border border-zinc-800/80 bg-zinc-900/60 px-2 py-1"
                >
                  <p className="text-zinc-500">{label}</p>
                  <p className="truncate font-mono text-zinc-200">
                    {binding.trim() || "Unset"}
                  </p>
                </div>
              ))}
            </div>
          </div>

          <div className="space-y-1">
            <label
              htmlFor="max-seconds"
              className="text-xs font-medium text-zinc-300"
            >
              Max Record (sec)
            </label>
            <input
              id="max-seconds"
              type="number"
              min={1}
              max={600}
              value={draft.max_record_seconds}
              onChange={(e) =>
                setDraft((prev) => ({
                  ...prev,
                  max_record_seconds: Number(e.target.value),
                }))
              }
              className="w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 font-mono text-xs text-zinc-100 focus:border-zinc-400 focus:outline-none"
            />
            {maxSecondsInvalid && (
              <p className="text-[11px] text-amber-300">
                Enter a value between 1 and 600.
              </p>
            )}
          </div>
        </div>

        <div className="grid gap-3 border-t border-zinc-800/80 pt-3 sm:grid-cols-2">
          <div className="space-y-1">
            <label
              htmlFor="stt-language"
              className="text-xs font-medium text-zinc-300"
            >
              Speech Language
            </label>
            <select
              id="stt-language"
              value={draft.stt_language}
              onChange={(e) =>
                setDraft((prev) => ({
                  ...prev,
                  stt_language: e.target.value as SttLanguage,
                }))
              }
              className="w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 text-xs text-zinc-100 focus:border-zinc-400 focus:outline-none"
            >
              <option value="en">English (en)</option>
              <option value="auto">Auto-detect (auto)</option>
              <option value="hi">Hindi (hi)</option>
            </select>
            <p className="text-[11px] text-zinc-500">
              English prevents misdetection on short or quiet clips.
            </p>
          </div>

          <div className="space-y-1">
            <label
              htmlFor="hinglish-mode"
              className="text-xs font-medium text-zinc-300"
            >
              Language / Code-Switch Mode
            </label>
            <select
              id="hinglish-mode"
              value={draft.hinglish_mode}
              onChange={(e) =>
                setDraft((prev) => ({
                  ...prev,
                  hinglish_mode: e.target.value as HinglishMode,
                }))
              }
              className="w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 text-xs text-zinc-100 focus:border-zinc-400 focus:outline-none"
            >
              <option value="off">Off</option>
              <option value="preserve">Preserve Hinglish</option>
              <option value="translate_en">Translate Hinglish to English</option>
              <option value="multilingual_preserve">
                Multilingual Preserve (Any Language + Tech Terms)
              </option>
            </select>
            <p className="text-[11px] text-zinc-500">
              Keeps API names, Git branches, identifiers, and numbers verbatim.
            </p>
          </div>

          <div className="space-y-1">
            <label
              htmlFor="output-template"
              className="text-xs font-medium text-zinc-300"
            >
              Output Template
            </label>
            <select
              id="output-template"
              value={draft.output_template}
              onChange={(e) =>
                setDraft((prev) => ({
                  ...prev,
                  output_template: e.target.value as OutputTemplate,
                }))
              }
              className="w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 text-xs text-zinc-100 focus:border-zinc-400 focus:outline-none"
            >
              <option value="plain">Plain Text</option>
              <option value="bullets">Bullet Points</option>
              <option value="commit_message">Commit Message</option>
              <option value="pr_summary">PR Summary</option>
            </select>
            <p className="text-[11px] text-zinc-500">
              Applies during Dictation LLM cleanup only (not Edit Mode).
            </p>
          </div>

          <div className="space-y-1">
            <label
              htmlFor="recording-mode"
              className="text-xs font-medium text-zinc-300"
            >
              Recording Mode
            </label>
            <select
              id="recording-mode"
              value={draft.recording_mode}
              onChange={(e) =>
                setDraft((prev) => ({
                  ...prev,
                  recording_mode: e.target.value as RecordingMode,
                }))
              }
              className="w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 text-xs text-zinc-100 focus:border-zinc-400 focus:outline-none"
            >
              <option value="toggle">Toggle (press to start/stop)</option>
              <option value="hold">Hold to Talk (release to transcribe)</option>
            </select>
            <p className="text-[11px] text-zinc-500">
              Press Esc while recording to cancel in either mode.
            </p>
          </div>

          <div className="space-y-1">
            <div className="flex items-center justify-between gap-2">
              <label
                htmlFor="input-device"
                className="text-xs font-medium text-zinc-300"
              >
                Microphone
              </label>
              <button
                type="button"
                title="Re-scan connected microphones"
                disabled={!tauriAvailable}
                onClick={() => {
                  void listInputDevices()
                    .then((devices) => setInputDevices(devices))
                    .catch(() => {});
                }}
                className="rounded border border-zinc-700 bg-zinc-900 px-2 py-0.5 text-[10px] font-medium text-zinc-300 hover:bg-zinc-800 disabled:opacity-45"
              >
                Refresh
              </button>
            </div>
            <div className="flex items-center gap-1.5">
              <button
                type="button"
                disabled={!tauriAvailable || micTestBusy}
                onClick={() => {
                  setMicTestBusy(true);
                  setMicTestError(null);
                  setMicTestResult(null);
                  void testMicrophoneLevel(1400)
                    .then((res) => setMicTestResult(res))
                    .catch((err) => setMicTestError(formatIpcError(err)))
                    .finally(() => setMicTestBusy(false));
                }}
                className="shrink-0 rounded border border-zinc-700 bg-zinc-900 px-2 py-0.5 text-[10px] font-medium text-zinc-200 hover:bg-zinc-800 disabled:opacity-45"
              >
                {micTestBusy ? "Testing…" : "Test Mic"}
              </button>
              {micTestResult && (() => {
                const peak = Number.isFinite(micTestResult.peak) ? micTestResult.peak : 0;
                const levelClass =
                  peak < 0.01
                    ? "silent"
                    : peak < 0.08
                      ? "quiet"
                      : peak < 0.9
                        ? "good"
                        : "clipping";
                const hint =
                  levelClass === "silent"
                    ? "No signal — check mute/device"
                    : levelClass === "quiet"
                      ? "Signal low"
                      : levelClass === "good"
                        ? "Good level"
                        : "Clipping — lower gain";
                const barColor =
                  levelClass === "good"
                    ? "bg-emerald-400"
                    : levelClass === "quiet"
                      ? "bg-amber-400"
                      : "bg-rose-400";
                const textColor =
                  levelClass === "good"
                    ? "text-emerald-300"
                    : levelClass === "quiet"
                      ? "text-amber-300"
                      : "text-rose-300";
                return (
                  <div className="flex min-w-0 flex-1 items-center gap-1.5">
                    <div className="h-1.5 min-w-0 flex-1 overflow-hidden rounded-full bg-zinc-800">
                      <div
                        className={`h-full transition-all ${barColor}`}
                        style={{
                          width: `${Math.min(100, Math.round(Math.max(0, peak) * 100))}%`,
                        }}
                      />
                    </div>
                    <span className={`shrink-0 font-mono text-[10px] ${textColor}`}>
                      {hint} ({(Math.max(0, peak) * 100).toFixed(0)}%)
                    </span>
                  </div>
                );
              })()}
              {micTestError && (
                <span className="truncate text-[10px] text-rose-300">
                  {micTestError}
                </span>
              )}
            </div>
            <div className="flex items-center gap-2">
              <select
                id="input-device"
                value={draft.input_device_name ?? ""}
                onChange={(e) =>
                  setDraft((prev) => ({
                    ...prev,
                    input_device_name: e.target.value ? e.target.value : null,
                  }))
                }
                className="min-w-0 flex-1 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 text-xs text-zinc-100 focus:border-zinc-400 focus:outline-none"
              >
                <option value="">System Default</option>
                {draft.input_device_name &&
                  !inputDevices.includes(draft.input_device_name) && (
                    <option value={draft.input_device_name}>
                      {draft.input_device_name} (disconnected)
                    </option>
                  )}
                {inputDevices.map((name) => (
                  <option key={name} value={name}>
                    {name}
                  </option>
                ))}
              </select>
              <div
                title={`Live input level: ${Math.round(micLevel * 100)}%`}
                aria-label={`Live input level ${Math.round(micLevel * 100)}%`}
                className="h-2 w-24 shrink-0 overflow-hidden rounded-full border border-zinc-800 bg-zinc-900 sm:w-28"
              >
                <div
                  style={{ width: `${Math.round(micLevel * 100)}%` }}
                  className={`h-full transition-[width] duration-75 ease-out ${
                    micLevel >= 0.16
                      ? "bg-emerald-500"
                      : micLevel > 0.01
                        ? "bg-amber-400"
                        : "bg-zinc-600"
                  }`}
                />
              </div>
            </div>
            <p className="text-[11px] text-zinc-500">
              Falls back to System Default if disconnected.
            </p>
          </div>

          <div className="flex items-center justify-between gap-3 rounded-lg border border-zinc-800 bg-zinc-950/70 px-3 py-2">
            <div>
              <p className="text-xs font-medium text-zinc-200">
                Fast Path for Short Phrases
              </p>
              <p className="text-[11px] text-zinc-500">
                Skip LLM cleanup on 1&ndash;4 word dictation phrases.
              </p>
            </div>
            <input
              type="checkbox"
              aria-label="Fast Path for Short Phrases"
              checked={draft.fast_path_short_phrases}
              onChange={(e) =>
                setDraft((prev) => ({
                  ...prev,
                  fast_path_short_phrases: e.target.checked,
                }))
              }
              className="h-4 w-4 accent-emerald-500"
            />
          </div>

          <div className="flex items-center justify-between gap-3 rounded-lg border border-zinc-800 bg-zinc-950/70 px-3 py-2">
            <div>
              <p className="text-xs font-medium text-zinc-200">
                Sound Cues
              </p>
              <p className="text-[11px] text-zinc-500">
                Subtle chimes on start, stop, cancel, and paste.
              </p>
            </div>
            <div className="flex shrink-0 items-center gap-2">
              <button
                type="button"
                disabled={!tauriAvailable}
                onClick={() => {
                  void playSoundCuePreview("success").catch(() => {});
                }}
                className="rounded border border-zinc-700 bg-zinc-900 px-2 py-1 text-[11px] font-medium text-zinc-300 hover:border-zinc-500 hover:text-zinc-100 disabled:opacity-45"
              >
                Test Cue
              </button>
              <input
                type="checkbox"
                aria-label="Sound Cues"
                checked={draft.sound_cues_enabled}
                onChange={(e) =>
                  setDraft((prev) => ({
                    ...prev,
                    sound_cues_enabled: e.target.checked,
                  }))
                }
                className="h-4 w-4 accent-emerald-500"
              />
            </div>
          </div>

          <div className="flex items-center justify-between gap-3 rounded-lg border border-zinc-800 bg-zinc-950/70 px-3 py-2">
            <div>
              <p className="text-xs font-medium text-zinc-200">
                Auto-Stop on Silence (Toggle Mode)
              </p>
              <p className="text-[11px] text-zinc-500">
                Stops after speaking pauses (ignored in Hold-to-Talk).
              </p>
            </div>
            <input
              type="checkbox"
              aria-label="Auto-Stop on Silence (Toggle Mode)"
              checked={draft.auto_stop_silence_enabled}
              onChange={(e) =>
                setDraft((prev) => ({
                  ...prev,
                  auto_stop_silence_enabled: e.target.checked,
                }))
              }
              className="h-4 w-4 accent-emerald-500"
            />
          </div>

          <div className="space-y-1">
            <label
              htmlFor="auto-stop-ms"
              className="text-xs font-medium text-zinc-300"
            >
              Silence Timeout (ms)
            </label>
            <input
              id="auto-stop-ms"
              type="number"
              min={800}
              max={5000}
              step={100}
              disabled={!draft.auto_stop_silence_enabled}
              value={draft.auto_stop_silence_ms}
              onChange={(e) =>
                setDraft((prev) => ({
                  ...prev,
                  auto_stop_silence_ms: Number(e.target.value),
                }))
              }
              className="w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 font-mono text-xs text-zinc-100 focus:border-zinc-400 focus:outline-none disabled:opacity-45"
            />
            <p className="text-[11px] text-zinc-500">
              Range: 800&ndash;5000 ms (default 1800 ms).
            </p>
          </div>

          <div className="flex items-center justify-between gap-3 rounded-lg border border-zinc-800 bg-zinc-950/70 px-3 py-2">
            <div>
              <p className="text-xs font-medium text-zinc-200">
                Auto-Capture Selected Text (Edit Mode)
              </p>
              <p className="text-[11px] text-zinc-500">
                Snapshots clipboard, sends Ctrl+C, and restores safely.
              </p>
            </div>
            <input
              type="checkbox"
              aria-label="Auto-Capture Selected Text (Edit Mode)"
              checked={draft.auto_capture_selection}
              onChange={(e) =>
                setDraft((prev) => ({
                  ...prev,
                  auto_capture_selection: e.target.checked,
                }))
              }
              className="h-4 w-4 accent-emerald-500"
            />
          </div>

          <div className="flex items-center justify-between gap-3 rounded-lg border border-zinc-800 bg-zinc-950/70 px-3 py-2">
            <div>
              <p className="text-xs font-medium text-zinc-200">
                Include Clipboard Context (Dictation)
              </p>
              <p className="text-[11px] text-zinc-500">
                RAM-only read-only reference; skips secrets &amp; &gt;4,000 chars.
              </p>
            </div>
            <input
              type="checkbox"
              aria-label="Include Clipboard Context (Dictation)"
              checked={draft.clipboard_context_enabled}
              onChange={(e) =>
                setDraft((prev) => ({
                  ...prev,
                  clipboard_context_enabled: e.target.checked,
                }))
              }
              className="h-4 w-4 accent-emerald-500"
            />
          </div>

          <div className="flex items-center justify-between gap-3 rounded-lg border border-zinc-800 bg-zinc-950/70 px-3 py-2">
            <div>
              <p className="text-xs font-medium text-zinc-200">
                Floating Edge Dock Pill
              </p>
              <p className="text-[11px] text-zinc-500">
                Tiny bottom-center click trigger for mouse dictation.
              </p>
            </div>
            <input
              type="checkbox"
              aria-label="Floating Edge Dock Pill"
              checked={draft.dock_pill_enabled}
              onChange={(e) => {
                const checked = e.target.checked;
                setDraft((prev) => ({
                  ...prev,
                  dock_pill_enabled: checked,
                }));
                if (tauriAvailable) {
                  void setDockPillVisible(checked || draft.always_show_dock_pill);
                }
              }}
              className="h-4 w-4 accent-emerald-500"
            />
          </div>

          <div className="flex items-center justify-between gap-3 rounded-lg border border-zinc-800 bg-zinc-950/70 px-3 py-2 sm:col-span-2">
            <div>
              <p className="text-xs font-medium text-zinc-200">
                Always Show Floating Mic Pill
              </p>
              <p className="text-[11px] text-zinc-500">
                Keep the compact Obsidian mic pill visible on startup and after closing Settings. Drag anywhere; right-click for quick actions.
              </p>
            </div>
            <div className="flex shrink-0 items-center gap-2">
              <button
                type="button"
                disabled={!tauriAvailable}
                onClick={() => {
                  setDraft((prev) => ({
                    ...prev,
                    dock_pill_x: null,
                    dock_pill_y: null,
                  }));
                  if (tauriAvailable) {
                    void resetDockPosition()
                      .then(() => {
                        setDockResetDone(true);
                        window.setTimeout(() => setDockResetDone(false), 1800);
                      })
                      .catch(() => {});
                  }
                }}
                className="rounded border border-zinc-700 bg-zinc-900 px-2 py-1 text-[11px] font-medium text-zinc-300 transition-colors hover:border-zinc-500 hover:text-zinc-100 disabled:opacity-50"
              >
                {dockResetDone ? "Reset ✓" : "Reset Position"}
              </button>
              <button
                type="button"
                disabled={!tauriAvailable}
                onClick={() => {
                  setDraft((prev) => ({
                    ...prev,
                    dock_pill_x: null,
                    dock_pill_y: null,
                    dock_idle_opacity: 65,
                    auto_hide_fullscreen: true,
                    always_show_dock_pill: true,
                  }));
                  if (tauriAvailable) {
                    void resetDockVisuals()
                      .then(() => {
                        setDockVisualsResetDone(true);
                        window.setTimeout(
                          () => setDockVisualsResetDone(false),
                          1800,
                        );
                      })
                      .catch(() => {});
                  }
                }}
                className="rounded border border-zinc-700 bg-zinc-900 px-2 py-1 text-[11px] font-medium text-zinc-300 transition-colors hover:border-zinc-500 hover:text-zinc-100 disabled:opacity-50"
              >
                {dockVisualsResetDone ? "Reset ✓" : "Reset Visuals"}
              </button>
              <input
                type="checkbox"
                aria-label="Always Show Floating Mic Pill"
                checked={draft.always_show_dock_pill}
                onChange={(e) => {
                  const checked = e.target.checked;
                  setDraft((prev) => ({
                    ...prev,
                    always_show_dock_pill: checked,
                  }));
                  if (tauriAvailable) {
                    void setDockPillVisible(checked || draft.dock_pill_enabled);
                  }
                }}
                className="h-4 w-4 accent-emerald-500"
              />
            </div>
          </div>

          <div className="flex items-center justify-between gap-3 rounded-lg border border-zinc-800 bg-zinc-950/70 px-3 py-2 sm:col-span-2">
            <div>
              <p className="text-xs font-medium text-zinc-200">
                Auto-Hide in Fullscreen
              </p>
              <p className="text-[11px] text-zinc-500">
                Hides the floating pill over fullscreen games, videos, and presentations.
              </p>
            </div>
            <div className="flex shrink-0 flex-wrap items-center gap-4">
              <label className="flex cursor-pointer items-center gap-1.5 text-[11px] text-zinc-300">
                <input
                  type="checkbox"
                  aria-label="Quiet Hotkeys in Fullscreen"
                  checked={draft.pause_hotkeys_in_fullscreen}
                  onChange={(e) =>
                    setDraft((prev) => ({
                      ...prev,
                      pause_hotkeys_in_fullscreen: e.target.checked,
                    }))
                  }
                  className="h-3.5 w-3.5 accent-emerald-500"
                />
                Quiet Hotkeys in Fullscreen
              </label>
              <input
                type="checkbox"
                aria-label="Auto-Hide in Fullscreen"
                checked={draft.auto_hide_fullscreen}
                onChange={(e) =>
                  setDraft((prev) => ({
                    ...prev,
                    auto_hide_fullscreen: e.target.checked,
                  }))
                }
                className="h-4 w-4 accent-emerald-500"
              />
            </div>
          </div>

          <div className="flex items-center justify-between gap-3 rounded-lg border border-zinc-800 bg-zinc-950/70 px-3 py-2 sm:col-span-2">
            <div>
              <p className="text-xs font-medium text-zinc-200">
                Idle Pill Opacity
              </p>
              <p className="text-[11px] text-zinc-500">
                Dims the pill while idle; restores to 100% on hover, drag, or dictation.
              </p>
            </div>
            <div className="flex shrink-0 items-center gap-2">
              <input
                type="range"
                aria-label="Idle Pill Opacity"
                min={30}
                max={100}
                step={5}
                value={draft.dock_idle_opacity}
                onChange={(e) =>
                  setDraft((prev) => ({
                    ...prev,
                    dock_idle_opacity: Number(e.target.value),
                  }))
                }
                className="w-28 accent-emerald-500"
              />
              <span className="w-9 text-right font-mono text-[11px] text-zinc-300">
                {draft.dock_idle_opacity}%
              </span>
            </div>
          </div>

          <div className="flex items-center justify-between gap-3 rounded-lg border border-zinc-800 bg-zinc-950/70 px-3 py-2 sm:col-span-2">
            <div>
              <p className="text-xs font-medium text-zinc-200">
                Launch on Windows Startup
              </p>
              <p className="text-[11px] text-zinc-500">
                Boots silently into the system tray.
              </p>
            </div>
            <input
              type="checkbox"
              aria-label="Launch on Windows Startup"
              checked={launchOnStartup}
              disabled={!tauriAvailable || startupBusy}
              onChange={(e) => void onToggleStartup(e.target.checked)}
              className="h-4 w-4 accent-emerald-500"
            />
          </div>

          <div className="flex items-center justify-between gap-3 rounded-lg border border-zinc-800 bg-zinc-950/70 px-3 py-2 sm:col-span-2">
            <div>
              <p className="text-xs font-medium text-zinc-200">
                Start with Windows
              </p>
              <p className="text-[11px] text-zinc-500">
                Registers silent tray launch via HKCU Run key.
              </p>
            </div>
            <input
              type="checkbox"
              aria-label="Start with Windows"
              checked={autostartEnabled}
              disabled={!tauriAvailable || autostartBusy}
              onChange={(e) => {
                const next = e.target.checked;
                setAutostartBusy(true);
                void setAutostartStatus(next)
                  .then((confirmed) => setAutostartEnabled(confirmed))
                  .catch(() => {})
                  .finally(() => setAutostartBusy(false));
              }}
              className="h-4 w-4 accent-emerald-500"
            />
          </div>

          <div className="flex items-center justify-between gap-3 rounded-lg border border-zinc-800 bg-zinc-950/70 px-3 py-2 sm:col-span-2">
            <div>
              <p className="text-xs font-medium text-zinc-200">
                Duck audio while dictating
              </p>
              <p className="text-[11px] text-zinc-500">
                Mutes background media during recording and restores on stop or Esc.
              </p>
            </div>
            <input
              type="checkbox"
              aria-label="Duck audio while dictating"
              checked={draft.duck_audio_while_recording}
              onChange={(e) =>
                setDraft((prev) => ({
                  ...prev,
                  duck_audio_while_recording: e.target.checked,
                }))
              }
              className="h-4 w-4 accent-emerald-500"
            />
          </div>

          <div className="space-y-2 rounded-lg border border-zinc-800 bg-zinc-950/70 px-3 py-2 sm:col-span-2">
            <div className="flex items-center justify-between gap-3">
              <div>
                <p className="text-xs font-medium text-zinc-200">
                  Smart App Formatting
                </p>
                <p className="text-[11px] text-zinc-500">
                  Strips trailing periods in terminals &amp; code editors automatically.
                </p>
              </div>
              <input
                type="checkbox"
                aria-label="Smart App Formatting"
                checked={draft.smart_app_formatting}
                onChange={(e) =>
                  setDraft((prev) => ({
                    ...prev,
                    smart_app_formatting: e.target.checked,
                  }))
                }
                className="h-4 w-4 accent-emerald-500"
              />
            </div>

            <div className="flex items-center justify-between gap-3 border-t border-zinc-800/70 pt-2">
              <div>
                <p className="text-xs font-medium text-zinc-200">
                  Remove Filler Words
                </p>
                <p className="text-[11px] text-zinc-500">
                  Strips standalone spoken fillers (um, uh, er, ah) while keeping words, URLs, flags, and quotes.
                </p>
              </div>
              <input
                type="checkbox"
                aria-label="Remove Filler Words"
                checked={draft.remove_filler_words}
                onChange={(e) =>
                  setDraft((prev) => ({
                    ...prev,
                    remove_filler_words: e.target.checked,
                  }))
                }
                className="h-4 w-4 accent-emerald-500"
              />
            </div>

            <div className="flex items-center justify-between gap-3 border-t border-zinc-800/70 pt-2">
              <div>
                <p className="text-xs font-medium text-zinc-200">
                  Ensure Trailing Period
                </p>
                <p className="text-[11px] text-zinc-500">
                  Appends a period when plain dictation ends without punctuation (skipped in Edit Mode, Raw Apps, and smart terminals).
                </p>
              </div>
              <input
                type="checkbox"
                aria-label="Ensure Trailing Period"
                checked={draft.ensure_trailing_period}
                onChange={(e) =>
                  setDraft((prev) => ({
                    ...prev,
                    ensure_trailing_period: e.target.checked,
                  }))
                }
                className="h-4 w-4 accent-emerald-500"
              />
            </div>

            <div className="flex items-center justify-between gap-3 border-t border-zinc-800/70 pt-2">
              <div>
                <p className="text-xs font-medium text-zinc-200">
                  Auto-Capitalize First Letter
                </p>
                <p className="text-[11px] text-zinc-500">
                  Uppercases the first letter of plain dictation (skipped in Edit Mode, Raw Apps, and smart terminals).
                </p>
              </div>
              <input
                type="checkbox"
                aria-label="Auto-Capitalize First Letter"
                checked={draft.auto_capitalize_first}
                onChange={(e) =>
                  setDraft((prev) => ({
                    ...prev,
                    auto_capitalize_first: e.target.checked,
                  }))
                }
                className="h-4 w-4 accent-emerald-500"
              />
            </div>

            <div className="flex items-center justify-between gap-3 border-t border-zinc-800/70 pt-2">
              <div>
                <p className="text-xs font-medium text-zinc-200">
                  Spoken Formatting Commands
                </p>
                <p className="text-[11px] text-zinc-500">
                  Converts &ldquo;new line&rdquo;, &ldquo;new paragraph&rdquo;, &ldquo;open/close paren&rdquo;, &ldquo;period&rdquo;, &ldquo;question mark&rdquo;, &ldquo;exclamation mark&rdquo;, and &ldquo;colon&rdquo; (skipped in Edit Mode, Raw Apps, and smart terminals).
                </p>
              </div>
              <input
                type="checkbox"
                aria-label="Spoken Formatting Commands"
                checked={draft.enable_voice_commands}
                onChange={(e) =>
                  setDraft((prev) => ({
                    ...prev,
                    enable_voice_commands: e.target.checked,
                  }))
                }
                className="h-4 w-4 accent-emerald-500"
              />
            </div>

            <div className="space-y-1 pl-2">
              <div className="flex items-center gap-2">
                <button
                  type="button"
                  aria-expanded={showBuiltinMarkerChips}
                  onClick={() => setShowBuiltinMarkerChips((prev) => !prev)}
                  className="text-[10px] font-medium text-zinc-500 transition hover:text-zinc-200"
                >
                  {showBuiltinMarkerChips ? "Hide markers" : "Show markers"}
                </button>
              </div>
              {showBuiltinMarkerChips && (
                <div className="flex flex-wrap items-center gap-1">
                  {Array.from(BUILTIN_VOICE_COMMAND_PHRASES).map((marker) => (
                    <button
                      key={marker}
                      type="button"
                      title={`Append "${marker}" to Test Rule Pipeline`}
                      onClick={() => {
                        setCopiedPreview(false);
                        setPolishPreviewInput((prev) =>
                          prev.trim() ? `${prev.trimEnd()} ${marker}` : marker,
                        );
                        polishPreviewInputRef.current?.focus();
                      }}
                      className="rounded-full border border-zinc-800 bg-zinc-900/70 px-2 py-0.5 font-mono text-[9px] text-zinc-400 transition hover:border-sky-600/60 hover:text-sky-200"
                    >
                      {marker}
                    </button>
                  ))}
                </div>
              )}
            </div>

            <div
              className="space-y-1.5 pl-2"
              onKeyDown={(e) => {
                if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
                  e.preventDefault();
                  if (hasUnsavedVoiceCommandChanges && !savingVoiceCmds) {
                    saveVoiceCommandChangesNow();
                  }
                } else if (
                  e.key === "Escape" &&
                  (confirmClearCmds || confirmRevertUnsaved)
                ) {
                  e.preventDefault();
                  if (confirmClearCmds) setConfirmClearCmds(false);
                  if (confirmRevertUnsaved) {
                    setConfirmRevertUnsaved(false);
                    if (confirmRevertUnsavedTimerRef.current !== null) {
                      window.clearTimeout(confirmRevertUnsavedTimerRef.current);
                      confirmRevertUnsavedTimerRef.current = null;
                    }
                  }
                }
              }}
            >
              {(() => {
                const allCmds = draft.custom_voice_commands ?? [];
                const shadowedVoiceCommandCount = allCmds.filter((r) =>
                  BUILTIN_VOICE_COMMAND_PHRASES.has(r.phrase.trim().toLowerCase()),
                ).length;
                const q = cmdFilter.trim().toLowerCase();
                const shadowActive =
                  showShadowedOnly && shadowedVoiceCommandCount > 0;
                const isFiltered = Boolean(q) || shadowActive;
                const indexed = allCmds.map((rule, idx) => ({ rule, idx }));
                const visibleCmds = indexed.filter(({ rule }) => {
                  if (
                    shadowActive &&
                    !BUILTIN_VOICE_COMMAND_PHRASES.has(
                      rule.phrase.trim().toLowerCase(),
                    )
                  ) {
                    return false;
                  }
                  if (!q) return true;
                  return (
                    rule.phrase.toLowerCase().includes(q) ||
                    rule.replacement.toLowerCase().includes(q)
                  );
                });
                return (
                  <>
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <p className="flex flex-wrap items-center gap-1.5 text-[10px] font-medium text-zinc-400">
                        <span>
                          Custom Spoken Phrase Replacements
                          {allCmds.length > 0 ? ` (${allCmds.length})` : ""}{" "}
                          <span className="font-normal text-zinc-500">
                            (optional, longest phrase first)
                          </span>
                        </span>
                        {shadowedVoiceCommandCount > 0 && (
                          <button
                            type="button"
                            aria-pressed={shadowActive}
                            aria-label={
                              shadowActive
                                ? "Show all custom voice rules"
                                : "Show only custom voice rules overlapping built-in commands"
                            }
                            title={
                              shadowActive
                                ? "Show all custom rules"
                                : "Filter to rules overlapping built-in commands"
                            }
                            onClick={() =>
                              setShowShadowedOnly((prev) => !prev)
                            }
                            className={`rounded-full border px-1.5 py-0.5 text-[9px] font-medium transition ${
                              shadowActive
                                ? "border-amber-400 bg-amber-900/60 text-amber-100"
                                : "border-amber-600/50 bg-amber-950/40 text-amber-300 hover:border-amber-500/80 hover:text-amber-200"
                            }`}
                          >
                            {shadowedVoiceCommandCount}{" "}
                            {shadowedVoiceCommandCount === 1
                              ? "overlaps"
                              : "overlap"}{" "}
                            built-in
                          </button>
                        )}
                      </p>
                      {allCmds.length > 0 && (
                        <div className="flex flex-wrap items-center gap-1">
                          <span
                            role="status"
                            aria-live="polite"
                            title={
                              shadowedVoiceCommandCount > 0
                                ? `${allCmds.length} custom ${allCmds.length === 1 ? "rule" : "rules"} (${shadowedVoiceCommandCount} overlapping built-in commands)`
                                : `${allCmds.length} custom ${allCmds.length === 1 ? "rule" : "rules"}`
                            }
                            className={`rounded-full border px-1.5 py-0.5 font-mono text-[9px] ${
                              shadowedVoiceCommandCount > 0
                                ? "border-amber-600/40 bg-amber-950/30 text-amber-300"
                                : "border-zinc-800 bg-zinc-900/70 text-zinc-400"
                            }`}
                          >
                            {allCmds.length}{" "}
                            {allCmds.length === 1 ? "rule" : "rules"}
                            {shadowedVoiceCommandCount > 0
                              ? ` · ${shadowedVoiceCommandCount} overlap built-in`
                              : ""}
                          </span>
                          <input
                            ref={cmdFilterInputRef}
                            type="text"
                            value={cmdFilter}
                            onChange={(e) => setCmdFilter(e.target.value)}
                            onKeyDown={(e) => {
                              if (
                                e.key === "Escape" &&
                                (cmdFilter || showShadowedOnly)
                              ) {
                                e.preventDefault();
                                e.stopPropagation();
                                setCmdFilter("");
                                setShowShadowedOnly(false);
                              } else if (
                                e.key === "Enter" &&
                                !e.ctrlKey &&
                                !e.metaKey &&
                                !e.shiftKey &&
                                !e.altKey &&
                                visibleCmds.length > 0
                              ) {
                                e.preventDefault();
                                e.stopPropagation();
                                for (const { idx } of visibleCmds) {
                                  const editBtn = document
                                    .getElementById(`custom-voice-rule-${idx}`)
                                    ?.querySelector<HTMLButtonElement>(
                                      'button[data-rule-edit-btn="true"]',
                                    );
                                  if (editBtn) {
                                    editBtn.focus();
                                    break;
                                  }
                                }
                              } else if (
                                (e.ctrlKey || e.metaKey) &&
                                e.shiftKey &&
                                e.key === "Backspace" &&
                                isFiltered
                              ) {
                                e.preventDefault();
                                e.stopPropagation();
                                resetRuleFilters();
                              } else if (
                                (e.ctrlKey || e.metaKey) &&
                                e.shiftKey &&
                                e.key.toLowerCase() === "p"
                              ) {
                                e.preventDefault();
                                e.stopPropagation();
                                focusPipelineInput();
                              } else if (
                                (e.ctrlKey || e.metaKey) &&
                                e.shiftKey &&
                                e.key.toLowerCase() === "a"
                              ) {
                                e.preventDefault();
                                e.stopPropagation();
                                focusNewRuleInput();
                              }
                            }}
                            placeholder="Filter rules…"
                            title="Filter rules (Enter to edit first match · Esc to clear · Ctrl+Shift+P / Cmd+Shift+P to test pipeline)"
                            aria-label="Filter custom spoken rules"
                            aria-keyshortcuts="Control+Shift+A Control+Shift+P Control+Shift+Backspace Escape"
                            className="w-32 rounded border border-zinc-800 bg-zinc-950 px-2 py-0.5 text-[10px] text-zinc-200 placeholder:text-zinc-500 focus:border-zinc-500 focus:outline-none"
                          />
                          {cmdFilter && (
                            <button
                              type="button"
                              aria-label="Clear rules filter"
                              onClick={() => {
                                setCmdFilter("");
                                cmdFilterInputRef.current?.focus();
                              }}
                              className="rounded border border-zinc-700 bg-zinc-900 px-1.5 py-0.5 text-[10px] text-zinc-400 hover:text-zinc-100"
                            >
                              ×
                            </button>
                          )}
                          {isFiltered && (
                            <span className="inline-flex items-center gap-1 font-mono text-[9px] text-zinc-400">
                              <span
                                role="status"
                                aria-live="polite"
                                className="rounded-full border border-zinc-800 bg-zinc-900/70 px-1.5 py-0.5"
                              >
                                {visibleCmds.length} of {allCmds.length}{" "}
                                {allCmds.length === 1 ? "rule" : "rules"}
                              </span>
                              <button
                                type="button"
                                title="Clear filter and reset shadowed toggle (Ctrl+Shift+Backspace)"
                                aria-label="Clear rule filter and show all rules"
                                onClick={resetRuleFilters}
                                className="rounded border border-zinc-700 bg-zinc-900 px-1 py-0.5 font-sans text-[9px] font-medium text-zinc-300 hover:bg-zinc-800 hover:text-zinc-100"
                              >
                                × Reset
                              </button>
                            </span>
                          )}
                          {isFiltered && visibleCmds.length > 0 && (
                            <button
                              type="button"
                              disabled={!tauriAvailable}
                              onClick={() => {
                                const json = JSON.stringify(
                                  visibleCmds.map(({ rule }) => rule),
                                  null,
                                  2,
                                );
                                void copyTextToClipboard(json)
                                  .then(() => {
                                    setCopiedVisibleCmds(true);
                                    if (
                                      copiedVisibleCmdsTimerRef.current !== null
                                    ) {
                                      window.clearTimeout(
                                        copiedVisibleCmdsTimerRef.current,
                                      );
                                    }
                                    copiedVisibleCmdsTimerRef.current =
                                      window.setTimeout(() => {
                                        setCopiedVisibleCmds(false);
                                        copiedVisibleCmdsTimerRef.current =
                                          null;
                                      }, 1600);
                                  })
                                  .catch(() => {});
                              }}
                              className="shrink-0 rounded border border-zinc-700 bg-zinc-900 px-1.5 py-0.5 text-[10px] font-medium text-zinc-300 hover:bg-zinc-800 disabled:opacity-45"
                            >
                              {copiedVisibleCmds ? "Copied ✓" : "Copy Visible"}
                            </button>
                          )}
                        </div>
                      )}
                    </div>
                    <p className="flex flex-wrap items-center gap-1 text-[9px] text-zinc-500">
                      <kbd className="rounded border border-zinc-800 bg-zinc-900/80 px-1 font-mono text-[9px] text-zinc-400">
                        /
                      </kbd>
                      <span>Filter</span>
                      <span aria-hidden="true">·</span>
                      <kbd className="rounded border border-zinc-800 bg-zinc-900/80 px-1 font-mono text-[9px] text-zinc-400">
                        Alt+N
                      </kbd>
                      <span>New</span>
                      <span aria-hidden="true">·</span>
                      <kbd className="rounded border border-zinc-800 bg-zinc-900/80 px-1 font-mono text-[9px] text-zinc-400">
                        Alt+P
                      </kbd>
                      <span>Preview</span>
                      <span aria-hidden="true">·</span>
                      <kbd className="rounded border border-zinc-800 bg-zinc-900/80 px-1 font-mono text-[9px] text-zinc-400">
                        Esc
                      </kbd>
                      <span>Clear</span>
                    </p>
                    {!draft.enable_voice_commands && (
                      <p className="text-[10px] text-zinc-500">
                        Enable Spoken Formatting Commands above to apply custom phrase replacements.
                      </p>
                    )}
                    <div className="flex flex-wrap gap-1.5">
                      <input
                        ref={cmdPhraseInputRef}
                        type="text"
                        value={cmdPhrase}
                        disabled={!draft.enable_voice_commands}
                        onChange={(e) => {
                          setCmdPhrase(e.target.value);
                          if (cmdDupError) setCmdDupError(null);
                        }}
                        onKeyDown={(e) => {
                          if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
                            e.preventDefault();
                            e.stopPropagation();
                            addCustomVoiceCommand();
                          } else if (e.key === "Enter") {
                            e.preventDefault();
                            addCustomVoiceCommand();
                          } else if (
                            e.key === "Escape" &&
                            !e.ctrlKey &&
                            !e.metaKey &&
                            !e.shiftKey &&
                            !e.altKey &&
                            (cmdPhrase.length > 0 ||
                              cmdReplacement.length > 0 ||
                              Boolean(cmdDupError))
                          ) {
                            e.preventDefault();
                            e.stopPropagation();
                            clearAddCustomVoiceCommandInputs();
                          } else if (
                            (e.ctrlKey || e.metaKey) &&
                            e.shiftKey &&
                            e.key.toLowerCase() === "f" &&
                            (draft.custom_voice_commands?.length ?? 0) > 0
                          ) {
                            e.preventDefault();
                            e.stopPropagation();
                            focusRuleFilter();
                          } else if (
                            (e.ctrlKey || e.metaKey) &&
                            e.shiftKey &&
                            e.key.toLowerCase() === "p"
                          ) {
                            e.preventDefault();
                            e.stopPropagation();
                            focusPipelineInput();
                          }
                        }}
                        placeholder="Spoken phrase (e.g. arrow sign)"
                        title="Spoken phrase to replace (Enter to add · Ctrl+Shift+F to filter · Ctrl+Shift+P to test pipeline)"
                        aria-label="Custom spoken phrase"
                        aria-describedby="custom-rule-add-hint"
                        aria-keyshortcuts="Control+Shift+F Control+Shift+P Escape"
                        className="min-w-[140px] flex-1 rounded border border-zinc-700 bg-zinc-950 px-2 py-1 text-[11px] text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none disabled:opacity-45"
                      />
                      <input
                        type="text"
                        value={cmdReplacement}
                        disabled={!draft.enable_voice_commands}
                        onChange={(e) => setCmdReplacement(e.target.value)}
                        onKeyDown={(e) => {
                          if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
                            e.preventDefault();
                            e.stopPropagation();
                            addCustomVoiceCommand();
                          } else if (e.key === "Enter") {
                            e.preventDefault();
                            addCustomVoiceCommand();
                          } else if (
                            e.key === "Escape" &&
                            !e.ctrlKey &&
                            !e.metaKey &&
                            !e.shiftKey &&
                            !e.altKey &&
                            (cmdPhrase.length > 0 ||
                              cmdReplacement.length > 0 ||
                              Boolean(cmdDupError))
                          ) {
                            e.preventDefault();
                            e.stopPropagation();
                            clearAddCustomVoiceCommandInputs();
                          } else if (
                            (e.ctrlKey || e.metaKey) &&
                            e.shiftKey &&
                            e.key.toLowerCase() === "f" &&
                            (draft.custom_voice_commands?.length ?? 0) > 0
                          ) {
                            e.preventDefault();
                            e.stopPropagation();
                            focusRuleFilter();
                          } else if (
                            (e.ctrlKey || e.metaKey) &&
                            e.shiftKey &&
                            e.key.toLowerCase() === "p"
                          ) {
                            e.preventDefault();
                            e.stopPropagation();
                            focusPipelineInput();
                          }
                        }}
                        placeholder="Replacement (e.g. =>)"
                        title="Replacement text (Enter to add)"
                        aria-label="Spoken replacement text"
                        aria-describedby="custom-rule-add-hint"
                        aria-keyshortcuts="Control+Shift+F Control+Shift+P Escape"
                        className="min-w-[120px] flex-1 rounded border border-zinc-700 bg-zinc-950 px-2 py-1 font-mono text-[11px] text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none disabled:opacity-45"
                      />
                      <button
                        type="button"
                        disabled={!draft.enable_voice_commands || !cmdPhrase.trim()}
                        title="Add custom voice rule (Enter)"
                        onClick={() => addCustomVoiceCommand()}
                        className="shrink-0 rounded border border-zinc-700 bg-zinc-900 px-2.5 py-1 text-[11px] font-medium text-zinc-200 hover:bg-zinc-800 disabled:opacity-45"
                      >
                        Add
                      </button>
                      <button
                        type="button"
                        disabled={
                          !draft.enable_voice_commands ||
                          !cmdPhrase.trim() ||
                          !cmdReplacement.trim()
                        }
                        onClick={addAndTestCustomVoiceCommand}
                        className="shrink-0 rounded border border-sky-700/60 bg-zinc-900 px-2 py-1 text-[11px] font-medium text-sky-300 hover:bg-sky-950/40 disabled:opacity-45"
                      >
                        Add &amp; Test
                      </button>
                      {(cmdPhrase || cmdReplacement) && (
                        <>
                          {cmdPhrase.trim() && cmdReplacement && (
                            <button
                              type="button"
                              disabled={!tauriAvailable}
                              onClick={() => {
                                const pair = `${cmdPhrase.trim()} → ${cmdReplacement}`;
                                void copyTextToClipboard(pair)
                                  .then(() => {
                                    setCopiedDraftPair(true);
                                    if (
                                      copiedDraftPairTimerRef.current !== null
                                    ) {
                                      window.clearTimeout(
                                        copiedDraftPairTimerRef.current,
                                      );
                                    }
                                    copiedDraftPairTimerRef.current =
                                      window.setTimeout(() => {
                                        setCopiedDraftPair(false);
                                        copiedDraftPairTimerRef.current = null;
                                      }, 1600);
                                  })
                                  .catch(() => {});
                              }}
                              className="shrink-0 rounded border border-zinc-700 bg-zinc-900 px-2 py-1 text-[11px] font-medium text-zinc-300 hover:bg-zinc-800 hover:text-zinc-100 disabled:opacity-45"
                            >
                              {copiedDraftPair ? "Copied ✓" : "Copy pair"}
                            </button>
                          )}
                          <button
                            type="button"
                            disabled={
                              !draft.enable_voice_commands ||
                              (!cmdPhrase && !cmdReplacement)
                            }
                            title="Swap phrase and replacement"
                            aria-label="Swap phrase and replacement"
                            onClick={swapAddCustomVoiceCommandInputs}
                            className="shrink-0 rounded border border-zinc-700 bg-zinc-900 px-2 py-1 text-[11px] font-medium text-zinc-300 hover:bg-zinc-800 hover:text-white disabled:opacity-45"
                          >
                            ⇄
                          </button>
                          <button
                            type="button"
                            onClick={clearAddCustomVoiceCommandInputs}
                            className="shrink-0 rounded border border-zinc-700 bg-zinc-900 px-2 py-1 text-[11px] font-medium text-zinc-400 hover:bg-zinc-800 hover:text-zinc-100"
                          >
                            Clear
                          </button>
                        </>
                      )}
                    </div>
                    <p
                      id="custom-rule-add-hint"
                      className="text-[9px] text-zinc-500"
                    >
                      Enter to add · Ctrl+Shift+F to filter · Ctrl+Shift+P to test pipeline · Escape to clear draft
                    </p>
                    {(cmdPhrase.length > 0 || cmdReplacement.length > 0) &&
                      (() => {
                        const phraseUntrimmed = cmdPhrase !== cmdPhrase.trim();
                        const replUntrimmed =
                          cmdReplacement !== cmdReplacement.trim();
                        return (
                          <p className="flex flex-wrap items-center gap-1.5 font-mono text-[10px] text-zinc-500">
                            <span>
                              {cmdPhrase.length} → {cmdReplacement.length} chars
                            </span>
                            {(phraseUntrimmed || replUntrimmed) && (
                              <span role="note" className="text-amber-300/90">
                                {phraseUntrimmed && replUntrimmed
                                  ? "phrase trimmed on add · replacement spaces kept"
                                  : phraseUntrimmed
                                    ? "phrase trimmed on add"
                                    : "leading/trailing spaces kept in replacement"}
                              </span>
                            )}
                          </p>
                        );
                      })()}
                    {cmdDupError && (
                      <p
                        role="alert"
                        aria-live="polite"
                        className="text-[10px] text-amber-300"
                      >
                        {cmdDupError}
                      </p>
                    )}
                    {(() => {
                      const normalizedAddPhrase = cmdPhrase
                        .trim()
                        .toLowerCase();
                      const addDuplicateIndex =
                        normalizedAddPhrase.length > 0
                          ? allCmds.findIndex(
                              (r) =>
                                r.phrase.trim().toLowerCase() ===
                                normalizedAddPhrase,
                            )
                          : -1;
                      if (
                        addDuplicateIndex < 0 ||
                        cmdDupError === "Phrase already exists."
                      ) {
                        return null;
                      }
                      const dupRule = allCmds[addDuplicateIndex];
                      return (
                        <p
                          role="note"
                          className="flex flex-wrap items-center gap-1.5 text-[10px] text-amber-300/90"
                        >
                          <span>
                            Already exists (will trigger duplicate guard)
                          </span>
                          <button
                            type="button"
                            onClick={() => {
                              setCmdFilter("");
                              setShowShadowedOnly(false);
                              startEditCustomVoiceCommand(
                                addDuplicateIndex,
                                dupRule,
                              );
                              window.requestAnimationFrame(() => {
                                document
                                  .getElementById(
                                    `custom-voice-rule-${addDuplicateIndex}`,
                                  )
                                  ?.scrollIntoView({
                                    behavior: "smooth",
                                    block: "center",
                                  });
                              });
                            }}
                            className="rounded border border-amber-500/50 bg-amber-950/40 px-1.5 py-0.5 text-[9px] font-medium text-amber-200 hover:bg-amber-900/50"
                          >
                            Jump to match
                          </button>
                        </p>
                      );
                    })()}
                    {BUILTIN_VOICE_COMMAND_PHRASES.has(
                      cmdPhrase.trim().toLowerCase(),
                    ) && (
                      <p role="note" className="text-[10px] text-amber-300/90">
                        Matches a built-in command — built-in formatting runs first.
                      </p>
                    )}
                    {cmdPhrase.trim().length > 0 &&
                      cmdReplacement.length > 0 &&
                      cmdReplacement.trim() === "" && (
                        <p role="note" className="text-[10px] text-zinc-400">
                          Blank replacement will strip the spoken phrase.
                        </p>
                      )}
                    {allCmds.length === 0 ? (
                      <p
                        role="status"
                        aria-live="polite"
                        title="Add a spoken phrase above and press Enter to create your first custom rule"
                        className="text-[10px] text-zinc-500"
                      >
                        No custom rules yet — add a spoken phrase above and press Enter.
                      </p>
                    ) : visibleCmds.length === 0 ? (
                        <div
                          role="status"
                          aria-live="polite"
                          className="flex flex-wrap items-center gap-2 text-[10px] text-zinc-500"
                        >
                          <span>
                            {q && shadowActive
                              ? <>No rules match &ldquo;{cmdFilter.trim()}&rdquo; among overlapping rules.</>
                              : shadowActive
                                ? "No overlapping built-in rules."
                                : <>No rules match &ldquo;{cmdFilter.trim()}&rdquo;.</>}
                          </span>
                          <button
                            type="button"
                            title="Clear filter and reset shadowed toggle (Ctrl+Shift+Backspace)"
                            aria-label="Clear rule filter and show all rules"
                            onClick={resetRuleFilters}
                            className="rounded border border-zinc-700 bg-zinc-900 px-1.5 py-0.5 text-[10px] font-medium text-zinc-300 hover:bg-zinc-800 focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-sky-400/80"
                          >
                            Reset filter
                          </button>
                        </div>
                      ) : (
                        <ul className="space-y-1 pt-0.5">
                          {visibleCmds.map(({ rule, idx }) => {
                            const isEditing = editingCmdIdx === idx;
                            const normalizedEditPhrase = editCmdPhrase
                              .trim()
                              .toLowerCase();
                            const editDuplicateIndex =
                              isEditing && normalizedEditPhrase.length > 0
                                ? allCmds.findIndex(
                                    (other, otherIdx) =>
                                      otherIdx !== editingCmdIdx &&
                                      other.phrase.trim().toLowerCase() ===
                                        normalizedEditPhrase,
                                  )
                                : -1;
                            return (
                              <li
                                id={`custom-voice-rule-${idx}`}
                                key={`${rule.phrase}-${idx}`}
                                className={`rounded border border-zinc-800 bg-zinc-950/70 px-2 py-1 text-[11px] ${
                                  draft.enable_voice_commands
                                    ? "text-zinc-200"
                                    : "text-zinc-500"
                                }`}
                              >
                                {isEditing ? (
                                  <div className="space-y-1">
                                    <div className="flex flex-wrap items-center gap-1.5">
                                      <input
                                        ref={editCmdPhraseInputRef}
                                        type="text"
                                        value={editCmdPhrase}
                                        onChange={(e) => {
                                          setEditCmdPhrase(e.target.value);
                                          if (editCmdError) setEditCmdError(null);
                                        }}
                                        onKeyDown={(e) => {
                                          if (
                                            (e.ctrlKey || e.metaKey) &&
                                            e.key === "Enter"
                                          ) {
                                            e.preventDefault();
                                            e.stopPropagation();
                                            saveEditCustomVoiceCommand();
                                          } else if (e.key === "Enter") {
                                            e.preventDefault();
                                            saveEditCustomVoiceCommand();
                                          } else if (e.key === "Escape") {
                                            e.preventDefault();
                                            e.stopPropagation();
                                            cancelEditCustomVoiceCommand(true);
                                          } else if (
                                            (e.ctrlKey || e.metaKey) &&
                                            e.shiftKey &&
                                            e.key.toLowerCase() === "t" &&
                                            editCmdPhrase.trim().length > 0
                                          ) {
                                            e.preventDefault();
                                            e.stopPropagation();
                                            testEditingCustomVoiceCommand();
                                          } else if (
                                            (e.ctrlKey || e.metaKey) &&
                                            e.shiftKey &&
                                            e.key.toLowerCase() === "r" &&
                                            (editCmdPhrase !== rule.phrase ||
                                              editCmdReplacement !==
                                                rule.replacement)
                                          ) {
                                            e.preventDefault();
                                            e.stopPropagation();
                                            revertEditCustomVoiceCommandInputs();
                                          } else if (
                                            (e.ctrlKey || e.metaKey) &&
                                            e.shiftKey &&
                                            e.key.toLowerCase() === "f" &&
                                            allCmds.length > 0
                                          ) {
                                            e.preventDefault();
                                            e.stopPropagation();
                                            focusRuleFilter();
                                          } else if (
                                            (e.ctrlKey || e.metaKey) &&
                                            e.shiftKey &&
                                            e.key.toLowerCase() === "p"
                                          ) {
                                            e.preventDefault();
                                            e.stopPropagation();
                                            focusPipelineInput();
                                          } else if (
                                            (e.ctrlKey || e.metaKey) &&
                                            e.shiftKey &&
                                            e.key.toLowerCase() === "a"
                                          ) {
                                            e.preventDefault();
                                            e.stopPropagation();
                                            focusNewRuleInput();
                                          }
                                        }}
                                        aria-label={`Edit spoken phrase for rule "${rule.phrase}"`}
                                        title="Edit spoken phrase (Enter to save · Esc to cancel)"
                                        className="min-w-[120px] flex-1 rounded border border-zinc-600 bg-zinc-950 px-2 py-0.5 text-[11px] text-zinc-100 focus:border-zinc-400 focus:outline-none"
                                      />
                                      <button
                                        type="button"
                                        disabled={
                                          !editCmdPhrase && !editCmdReplacement
                                        }
                                        title="Swap edited phrase and replacement"
                                        aria-label="Swap edited phrase and replacement"
                                        onClick={swapEditCustomVoiceCommandInputs}
                                        className="shrink-0 rounded border border-zinc-700 bg-zinc-900 px-1.5 py-0.5 text-[11px] text-zinc-300 hover:border-zinc-500 hover:text-white disabled:opacity-45"
                                      >
                                        ⇄
                                      </button>
                                      <input
                                        type="text"
                                        value={editCmdReplacement}
                                        onChange={(e) =>
                                          setEditCmdReplacement(e.target.value)
                                        }
                                        onKeyDown={(e) => {
                                          if (
                                            (e.ctrlKey || e.metaKey) &&
                                            e.key === "Enter"
                                          ) {
                                            e.preventDefault();
                                            e.stopPropagation();
                                            saveEditCustomVoiceCommand();
                                          } else if (e.key === "Enter") {
                                            e.preventDefault();
                                            saveEditCustomVoiceCommand();
                                          } else if (e.key === "Escape") {
                                            e.preventDefault();
                                            e.stopPropagation();
                                            cancelEditCustomVoiceCommand(true);
                                          } else if (
                                            (e.ctrlKey || e.metaKey) &&
                                            e.shiftKey &&
                                            e.key.toLowerCase() === "t" &&
                                            editCmdPhrase.trim().length > 0
                                          ) {
                                            e.preventDefault();
                                            e.stopPropagation();
                                            testEditingCustomVoiceCommand();
                                          } else if (
                                            (e.ctrlKey || e.metaKey) &&
                                            e.shiftKey &&
                                            e.key.toLowerCase() === "r" &&
                                            (editCmdPhrase !== rule.phrase ||
                                              editCmdReplacement !==
                                                rule.replacement)
                                          ) {
                                            e.preventDefault();
                                            e.stopPropagation();
                                            revertEditCustomVoiceCommandInputs();
                                          } else if (
                                            (e.ctrlKey || e.metaKey) &&
                                            e.shiftKey &&
                                            e.key.toLowerCase() === "f" &&
                                            allCmds.length > 0
                                          ) {
                                            e.preventDefault();
                                            e.stopPropagation();
                                            focusRuleFilter();
                                          } else if (
                                            (e.ctrlKey || e.metaKey) &&
                                            e.shiftKey &&
                                            e.key.toLowerCase() === "p"
                                          ) {
                                            e.preventDefault();
                                            e.stopPropagation();
                                            focusPipelineInput();
                                          } else if (
                                            (e.ctrlKey || e.metaKey) &&
                                            e.shiftKey &&
                                            e.key.toLowerCase() === "a"
                                          ) {
                                            e.preventDefault();
                                            e.stopPropagation();
                                            focusNewRuleInput();
                                          }
                                        }}
                                        aria-label={`Edit replacement text for rule "${rule.phrase}"`}
                                        title="Edit replacement text (Enter to save · Esc to cancel)"
                                        className="min-w-[100px] flex-1 rounded border border-zinc-600 bg-zinc-950 px-2 py-0.5 font-mono text-[11px] text-zinc-100 focus:border-zinc-400 focus:outline-none"
                                      />
                                      {editCmdPhrase.trim() &&
                                        editCmdReplacement && (
                                          <button
                                            type="button"
                                            disabled={!tauriAvailable}
                                            onClick={() => {
                                              const pair = `${editCmdPhrase.trim()} → ${editCmdReplacement}`;
                                              void copyTextToClipboard(pair)
                                                .then(() => {
                                                  setCopiedEditPair(true);
                                                  if (
                                                    copiedEditPairTimerRef.current !==
                                                    null
                                                  ) {
                                                    window.clearTimeout(
                                                      copiedEditPairTimerRef.current,
                                                    );
                                                  }
                                                  copiedEditPairTimerRef.current =
                                                    window.setTimeout(() => {
                                                      setCopiedEditPair(false);
                                                      copiedEditPairTimerRef.current =
                                                        null;
                                                    }, 1600);
                                                })
                                                .catch(() => {});
                                            }}
                                            className="shrink-0 rounded border border-zinc-700 bg-zinc-900 px-2 py-0.5 text-[10px] font-medium text-zinc-300 hover:bg-zinc-800 hover:text-zinc-100 disabled:opacity-45"
                                          >
                                            {copiedEditPair
                                              ? "Copied ✓"
                                              : "Copy pair"}
                                          </button>
                                        )}
                                      {(editCmdPhrase !== rule.phrase ||
                                        editCmdReplacement !==
                                          rule.replacement) && (
                                        <button
                                          type="button"
                                          title="Revert changes (Ctrl+Shift+R / Cmd+Shift+R)"
                                          aria-label={`Revert changes to rule "${rule.phrase}"`}
                                          onClick={
                                            revertEditCustomVoiceCommandInputs
                                          }
                                          className="shrink-0 rounded border border-zinc-700 bg-zinc-900 px-2 py-0.5 text-[10px] font-medium text-amber-200 hover:bg-zinc-800"
                                        >
                                          Revert
                                        </button>
                                      )}
                                      <button
                                        type="button"
                                        disabled={!editCmdPhrase.trim()}
                                        title="Test phrase in pipeline (Ctrl+Shift+T / Cmd+Shift+T)"
                                        aria-label={`Test rule "${rule.phrase}" in pipeline`}
                                        onClick={testEditingCustomVoiceCommand}
                                        className="shrink-0 rounded border border-zinc-700 bg-zinc-900 px-2 py-0.5 text-[10px] font-medium text-sky-300 hover:bg-zinc-800 disabled:opacity-45"
                                      >
                                        Test
                                      </button>
                                      <button
                                        type="button"
                                        title="Save rule (Enter)"
                                        aria-label={`Save changes to rule "${rule.phrase}"`}
                                        onClick={saveEditCustomVoiceCommand}
                                        className="shrink-0 rounded border border-emerald-600/60 bg-emerald-950/40 px-2 py-0.5 text-[10px] font-medium text-emerald-200 hover:bg-emerald-900/50"
                                      >
                                        Save
                                      </button>
                                      <button
                                        type="button"
                                        title="Cancel editing (Esc)"
                                        aria-label={`Cancel editing rule "${rule.phrase}"`}
                                        onClick={() =>
                                          cancelEditCustomVoiceCommand(true)
                                        }
                                        className="shrink-0 rounded border border-zinc-700 bg-zinc-900 px-2 py-0.5 text-[10px] text-zinc-400 hover:text-zinc-200"
                                      >
                                        Cancel
                                      </button>
                                    </div>
                                    {(editCmdPhrase.length > 0 ||
                                      editCmdReplacement.length > 0) &&
                                      (() => {
                                        const phraseUntrimmed =
                                          editCmdPhrase !==
                                          editCmdPhrase.trim();
                                        const replUntrimmed =
                                          editCmdReplacement !==
                                          editCmdReplacement.trim();
                                        return (
                                          <p className="flex flex-wrap items-center gap-1.5 font-mono text-[10px] text-zinc-500">
                                            <span>
                                              {editCmdPhrase.length} →{" "}
                                              {editCmdReplacement.length} chars
                                            </span>
                                            {(phraseUntrimmed ||
                                              replUntrimmed) && (
                                              <span
                                                role="note"
                                                className="text-amber-300/90"
                                              >
                                                {phraseUntrimmed &&
                                                replUntrimmed
                                                  ? "phrase trimmed on save · replacement spaces kept"
                                                  : phraseUntrimmed
                                                    ? "phrase trimmed on save"
                                                    : "leading/trailing spaces kept in replacement"}
                                              </span>
                                            )}
                                          </p>
                                        );
                                      })()}
                                    {editCmdError && (
                                      <p role="alert" className="text-[10px] text-amber-300">
                                        {editCmdError}
                                      </p>
                                    )}
                                    {editDuplicateIndex >= 0 &&
                                      editCmdError !== "Phrase already exists." && (
                                        <p
                                          role="note"
                                          className="flex flex-wrap items-center gap-1.5 text-[10px] text-amber-300/90"
                                        >
                                          <span>
                                            Matches another existing rule.
                                          </span>
                                          <button
                                            type="button"
                                            onClick={() => {
                                              const dupRule =
                                                allCmds[editDuplicateIndex];
                                              if (!dupRule) return;
                                              setCmdFilter("");
                                              setShowShadowedOnly(false);
                                              startEditCustomVoiceCommand(
                                                editDuplicateIndex,
                                                dupRule,
                                              );
                                              window.requestAnimationFrame(() => {
                                                document
                                                  .getElementById(
                                                    `custom-voice-rule-${editDuplicateIndex}`,
                                                  )
                                                  ?.scrollIntoView({
                                                    behavior: "smooth",
                                                    block: "center",
                                                  });
                                              });
                                            }}
                                            className="rounded border border-amber-500/50 bg-amber-950/40 px-1.5 py-0.5 text-[9px] font-medium text-amber-200 hover:bg-amber-900/50"
                                          >
                                            Jump to match
                                          </button>
                                        </p>
                                      )}
                                    {BUILTIN_VOICE_COMMAND_PHRASES.has(
                                      editCmdPhrase.trim().toLowerCase(),
                                    ) && (
                                      <p role="note" className="text-[10px] text-amber-300/90">
                                        Matches a built-in command — built-in formatting runs first.
                                      </p>
                                    )}
                                    {editCmdPhrase.trim().length > 0 &&
                                      editCmdReplacement.length > 0 &&
                                      editCmdReplacement.trim() === "" && (
                                        <p
                                          role="note"
                                          className="text-[10px] text-zinc-400"
                                        >
                                          Blank replacement will strip the spoken phrase.
                                        </p>
                                      )}
                                    <p className="flex flex-wrap items-center gap-1 pt-0.5 text-[9px] text-zinc-500">
                                      <kbd className="rounded border border-zinc-800 bg-zinc-900/80 px-1 font-mono text-[9px] text-zinc-400">
                                        Enter
                                      </kbd>
                                      <span>/</span>
                                      <kbd className="rounded border border-zinc-800 bg-zinc-900/80 px-1 font-mono text-[9px] text-zinc-400">
                                        Ctrl+Enter
                                      </kbd>
                                      <span>Save</span>
                                      <span aria-hidden="true">·</span>
                                      <kbd className="rounded border border-zinc-800 bg-zinc-900/80 px-1 font-mono text-[9px] text-zinc-400">
                                        Esc
                                      </kbd>
                                      <span>Cancel</span>
                                      <span aria-hidden="true">·</span>
                                      <kbd className="rounded border border-zinc-800 bg-zinc-900/80 px-1 font-mono text-[9px] text-zinc-400">
                                        ⇄
                                      </kbd>
                                      <span>Swap</span>
                                    </p>
                                  </div>
                                ) : (
                                  <div className="flex items-center justify-between gap-2">
                                    <span className="min-w-0 truncate">
                                      <span className="font-medium">
                                        &ldquo;{rule.phrase}&rdquo;
                                      </span>
                                      <span className="mx-1.5 text-zinc-500">→</span>
                                      {rule.replacement ? (
                                        <span className="font-mono">
                                          {rule.replacement}
                                        </span>
                                      ) : (
                                        <span className="italic text-zinc-500">
                                          (empty)
                                        </span>
                                      )}
                                    </span>
                                    <div className="flex shrink-0 items-center gap-2">
                                      <button
                                        type="button"
                                        title="Move rule up"
                                        aria-label={`Move "${rule.phrase}" up`}
                                        disabled={
                                          isFiltered ||
                                          editingCmdIdx !== null ||
                                          savingVoiceCmds ||
                                          idx === 0
                                        }
                                        onClick={() =>
                                          moveCustomVoiceCommand(idx, -1)
                                        }
                                        className="rounded text-[10px] text-zinc-400 hover:text-zinc-100 focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-sky-400/80 disabled:opacity-35"
                                      >
                                        ↑
                                      </button>
                                      <button
                                        type="button"
                                        title="Move rule down"
                                        aria-label={`Move "${rule.phrase}" down`}
                                        disabled={
                                          isFiltered ||
                                          editingCmdIdx !== null ||
                                          savingVoiceCmds ||
                                          idx === allCmds.length - 1
                                        }
                                        onClick={() =>
                                          moveCustomVoiceCommand(idx, 1)
                                        }
                                        className="rounded text-[10px] text-zinc-400 hover:text-zinc-100 focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-sky-400/80 disabled:opacity-35"
                                      >
                                        ↓
                                      </button>
                                      <button
                                        type="button"
                                        title="Test phrase in pipeline"
                                        aria-label={`Test rule "${rule.phrase}" in pipeline`}
                                        onClick={() => {
                                          setCopiedPreview(false);
                                          setPolishPreviewInput(rule.phrase);
                                          polishPreviewInputRef.current?.scrollIntoView(
                                            {
                                              behavior: "smooth",
                                              block: "center",
                                            },
                                          );
                                          polishPreviewInputRef.current?.focus();
                                        }}
                                        className="rounded text-[10px] text-zinc-400 hover:text-sky-200 focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-sky-400/80"
                                      >
                                        Test
                                      </button>
                                      <button
                                        type="button"
                                        disabled={!tauriAvailable || !rule.replacement}
                                        title="Copy replacement text"
                                        aria-label={`Copy replacement for rule "${rule.phrase}"`}
                                        onClick={() => {
                                          void copyTextToClipboard(rule.replacement)
                                            .then(() => {
                                              setCopiedCmdIdx(idx);
                                              window.setTimeout(() => {
                                                setCopiedCmdIdx((cur) =>
                                                  cur === idx ? null : cur,
                                                );
                                              }, 1600);
                                            })
                                            .catch(() => {});
                                        }}
                                        className="rounded text-[10px] text-zinc-400 hover:text-emerald-300 focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-sky-400/80 disabled:opacity-45"
                                      >
                                        {copiedCmdIdx === idx ? "Copied ✓" : "Copy"}
                                      </button>
                                      <button
                                        type="button"
                                        disabled={!tauriAvailable}
                                        title="Copy phrase and replacement pair"
                                        aria-label={`Copy pair for rule "${rule.phrase}"`}
                                        onClick={() => {
                                          void copyTextToClipboard(
                                            `${rule.phrase} => ${rule.replacement}`,
                                          )
                                            .then(() => {
                                              setCopiedPairIdx(idx);
                                              window.setTimeout(() => {
                                                setCopiedPairIdx((cur) =>
                                                  cur === idx ? null : cur,
                                                );
                                              }, 1600);
                                            })
                                            .catch(() => {});
                                        }}
                                        className="rounded text-[10px] text-zinc-400 hover:text-emerald-300 focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-sky-400/80 disabled:opacity-45"
                                      >
                                        {copiedPairIdx === idx
                                          ? "Copied ✓"
                                          : "Copy pair"}
                                      </button>
                                      <button
                                        type="button"
                                        disabled={!draft.enable_voice_commands}
                                        title="Clone rule into add form"
                                        aria-label={`Clone rule "${rule.phrase}" into add form`}
                                        onClick={() => {
                                          setCmdPhrase(`${rule.phrase} copy`);
                                          setCmdReplacement(rule.replacement);
                                          setCmdDupError(null);
                                          cmdPhraseInputRef.current?.focus();
                                        }}
                                        className="rounded text-[10px] text-zinc-400 hover:text-amber-300 focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-sky-400/80 disabled:opacity-45"
                                      >
                                        Clone
                                      </button>
                                      <button
                                        type="button"
                                        data-rule-edit-btn="true"
                                        title="Edit rule inline"
                                        aria-label={`Edit rule "${rule.phrase}" inline`}
                                        onClick={() =>
                                          startEditCustomVoiceCommand(idx, rule)
                                        }
                                        className="rounded text-[10px] text-zinc-400 hover:text-sky-300 focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-sky-400/80"
                                      >
                                        Edit
                                      </button>
                                      <button
                                        type="button"
                                        disabled={savingVoiceCmds}
                                        title="Remove rule (undo available)"
                                        aria-label={`Remove rule "${rule.phrase}"`}
                                        onClick={() => {
                                          setLastRemovedCmd({
                                            rule: { ...rule },
                                            index: idx,
                                          });
                                          setDraft((prev) => ({
                                            ...prev,
                                            custom_voice_commands: (
                                              prev.custom_voice_commands ?? []
                                            ).filter((_, i) => i !== idx),
                                          }));
                                          if (copiedCmdIdx === idx) {
                                            setCopiedCmdIdx(null);
                                          }
                                          if (editingCmdIdx === idx) {
                                            cancelEditCustomVoiceCommand();
                                          } else if (
                                            editingCmdIdx !== null &&
                                            idx < editingCmdIdx
                                          ) {
                                            setEditingCmdIdx(editingCmdIdx - 1);
                                          }
                                          const remainingRules = (
                                            draft.custom_voice_commands ?? []
                                          ).filter((_, i) => i !== idx);
                                          const remainingShadowedCount =
                                            remainingRules.filter((r) =>
                                              BUILTIN_VOICE_COMMAND_PHRASES.has(
                                                r.phrase.trim().toLowerCase(),
                                              ),
                                            ).length;
                                          const remainingShadowActive =
                                            showShadowedOnly &&
                                            remainingShadowedCount > 0;
                                          const remainingFiltered = isFiltered
                                            ? remainingRules.filter((r) => {
                                                if (
                                                  remainingShadowActive &&
                                                  !BUILTIN_VOICE_COMMAND_PHRASES.has(
                                                    r.phrase
                                                      .trim()
                                                      .toLowerCase(),
                                                  )
                                                ) {
                                                  return false;
                                                }
                                                if (!q) return true;
                                                return (
                                                  r.phrase
                                                    .toLowerCase()
                                                    .includes(q) ||
                                                  r.replacement
                                                    .toLowerCase()
                                                    .includes(q)
                                                );
                                              })
                                            : remainingRules;
                                          window.requestAnimationFrame(() => {
                                            if (
                                              isFiltered &&
                                              remainingFiltered.length > 0 &&
                                              cmdFilterInputRef.current
                                            ) {
                                              cmdFilterInputRef.current.focus();
                                            } else {
                                              cmdPhraseInputRef.current?.focus();
                                            }
                                          });
                                        }}
                                        className="rounded text-[10px] text-zinc-400 hover:text-rose-300 focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-sky-400/80 disabled:opacity-45"
                                      >
                                        Remove
                                      </button>
                                    </div>
                                  </div>
                                )}
                              </li>
                            );
                          })}
                        </ul>
                      )}
                    {lastRemovedCmd && (
                      <div
                        role="status"
                        className="flex flex-wrap items-center justify-between gap-2 rounded border border-zinc-800 bg-zinc-900/70 px-2 py-1 text-[10px] text-zinc-300"
                      >
                        <span className="min-w-0 truncate">
                          Removed &ldquo;{lastRemovedCmd.rule.phrase}&rdquo;.
                        </span>
                        <div className="flex shrink-0 items-center gap-1">
                          <button
                            type="button"
                            disabled={savingVoiceCmds}
                            onClick={undoRemoveCustomVoiceCommand}
                            className="rounded border border-sky-600/60 bg-sky-950/40 px-2 py-0.5 text-[10px] font-medium text-sky-200 hover:bg-sky-900/50 disabled:opacity-45"
                          >
                            Undo
                          </button>
                          <button
                            type="button"
                            aria-label="Dismiss undo bar"
                            onClick={() => setLastRemovedCmd(null)}
                            className="rounded border border-zinc-700 bg-zinc-900 px-1.5 py-0.5 text-[10px] text-zinc-400 hover:text-zinc-100"
                          >
                            ×
                          </button>
                        </div>
                      </div>
                    )}
                  </>
                );
              })()}

              <div className="flex flex-wrap items-center gap-1.5 pt-1">
                {(() => {
                  const rules = draft.custom_voice_commands ?? [];
                  const shadowedCount = rules.filter((r) =>
                    BUILTIN_VOICE_COMMAND_PHRASES.has(
                      r.phrase.trim().toLowerCase(),
                    ),
                  ).length;
                  const q = cmdFilter.trim().toLowerCase();
                  const shadowActive = showShadowedOnly && shadowedCount > 0;
                  const isFiltered = Boolean(q) || shadowActive;
                  const filteredRules = isFiltered
                    ? rules.filter((rule) => {
                        if (
                          shadowActive &&
                          !BUILTIN_VOICE_COMMAND_PHRASES.has(
                            rule.phrase.trim().toLowerCase(),
                          )
                        ) {
                          return false;
                        }
                        if (!q) return true;
                        return (
                          rule.phrase.toLowerCase().includes(q) ||
                          rule.replacement.toLowerCase().includes(q)
                        );
                      })
                    : rules;
                  const pairsTarget = isFiltered ? filteredRules : rules;
                  const sortedAsc =
                    rules.length >= 2
                      ? [...rules].sort((a, b) =>
                          a.phrase.localeCompare(b.phrase, undefined, {
                            sensitivity: "base",
                          }),
                        )
                      : rules;
                  const isAlreadyAsc =
                    rules.length >= 2 &&
                    sortedAsc.every(
                      (r, i) =>
                        r.phrase === rules[i].phrase &&
                        r.replacement === rules[i].replacement,
                    );
                  return (
                    <>
                      <button
                        type="button"
                        disabled={
                          rules.length < 2 ||
                          editingCmdIdx !== null ||
                          savingVoiceCmds
                        }
                        onClick={sortCustomVoiceCommandsAZ}
                        className="rounded border border-zinc-700 bg-zinc-900 px-2 py-0.5 text-[10px] font-medium text-zinc-300 hover:bg-zinc-800 disabled:opacity-45"
                      >
                        {isAlreadyAsc ? "Sort Z–A" : "Sort A–Z"}
                      </button>
                      <button
                        type="button"
                        disabled={!tauriAvailable || pairsTarget.length === 0}
                        onClick={() => {
                          const text = pairsTarget
                            .map((r) => `${r.phrase} => ${r.replacement}`)
                            .join("\n");
                          void copyTextToClipboard(text)
                            .then(() => {
                              setCopiedAllPairs(true);
                              if (copiedAllPairsTimerRef.current !== null) {
                                window.clearTimeout(
                                  copiedAllPairsTimerRef.current,
                                );
                              }
                              copiedAllPairsTimerRef.current =
                                window.setTimeout(() => {
                                  setCopiedAllPairs(false);
                                  copiedAllPairsTimerRef.current = null;
                                }, 1600);
                            })
                            .catch(() => {});
                        }}
                        className="rounded border border-zinc-700 bg-zinc-900 px-2 py-0.5 text-[10px] font-medium text-zinc-300 hover:bg-zinc-800 disabled:opacity-45"
                      >
                        {copiedAllPairs
                          ? "Copied ✓"
                          : `${isFiltered ? "Copy visible pairs" : "Copy pairs"}${
                              pairsTarget.length > 0
                                ? ` (${pairsTarget.length})`
                                : ""
                            }`}
                      </button>
                      <button
                        type="button"
                        disabled={!tauriAvailable || pairsTarget.length === 0}
                        onClick={() => {
                          const text = pairsTarget
                            .map((r) => `${r.phrase} → ${r.replacement}`)
                            .join("\n");
                          void copyTextToClipboard(text)
                            .then(() => {
                              setCopiedAllRules(true);
                              if (copiedAllRulesTimerRef.current !== null) {
                                window.clearTimeout(
                                  copiedAllRulesTimerRef.current,
                                );
                              }
                              copiedAllRulesTimerRef.current =
                                window.setTimeout(() => {
                                  setCopiedAllRules(false);
                                  copiedAllRulesTimerRef.current = null;
                                }, 1600);
                            })
                            .catch(() => {});
                        }}
                        className="rounded border border-zinc-700 bg-zinc-900 px-2 py-0.5 text-[10px] font-medium text-zinc-300 hover:bg-zinc-800 disabled:opacity-45"
                      >
                        {copiedAllRules
                          ? "Copied ✓"
                          : `${isFiltered ? "Copy visible rules" : "Copy rules"}${
                              pairsTarget.length > 0
                                ? ` (${pairsTarget.length})`
                                : ""
                            }`}
                      </button>
                    </>
                  );
                })()}
                <button
                  type="button"
                  disabled={!tauriAvailable}
                  onClick={() => {
                    setCmdIoError(null);
                    void exportVoiceCommandsJson()
                      .then((json) => {
                        const count = (JSON.parse(json) as unknown[]).length;
                        setCmdIoStatus(`Copied ${count} custom rule(s) JSON to clipboard.`);
                        window.setTimeout(() => setCmdIoStatus(null), 2200);
                      })
                      .catch((err) =>
                        setCmdIoError(err instanceof Error ? err.message : String(err)),
                      );
                  }}
                  className="rounded border border-zinc-700 bg-zinc-900 px-2 py-0.5 text-[10px] font-medium text-zinc-300 hover:bg-zinc-800 disabled:opacity-45"
                >
                  Export JSON
                </button>
                <button
                  type="button"
                  disabled={!tauriAvailable}
                  onClick={() => {
                    setCmdIoError(null);
                    setShowCmdImport((prev) => !prev);
                  }}
                  className="rounded border border-zinc-700 bg-zinc-900 px-2 py-0.5 text-[10px] font-medium text-zinc-300 hover:bg-zinc-800 disabled:opacity-45"
                >
                  {showCmdImport ? "Close Import" : "Import JSON"}
                </button>
                <button
                  type="button"
                  disabled={
                    !tauriAvailable ||
                    savingVoiceCmds ||
                    (draft.custom_voice_commands ?? []).length === 0
                  }
                  onClick={() => {
                    setCmdIoError(null);
                    if (!confirmClearCmds) {
                      setConfirmClearCmds(true);
                      window.setTimeout(() => setConfirmClearCmds(false), 3000);
                      return;
                    }
                    setConfirmClearCmds(false);
                    const removedCount = (draft.custom_voice_commands ?? [])
                      .length;
                    void updateConfig({
                      ...config,
                      custom_voice_commands: [],
                    })
                      .then(() => {
                        setDraft((prev) => ({
                          ...prev,
                          custom_voice_commands: [],
                        }));
                        setCmdDupError(null);
                        setCmdFilter("");
                        setShowShadowedOnly(false);
                        setLastRemovedCmd(null);
                        cancelEditCustomVoiceCommand();
                        setCmdIoStatus(
                          `Cleared ${removedCount} custom ${removedCount === 1 ? "rule" : "rules"} (saved).`,
                        );
                        window.setTimeout(() => setCmdIoStatus(null), 2200);
                      })
                      .catch((err) =>
                        setCmdIoError(
                          err instanceof Error ? err.message : String(err),
                        ),
                      );
                  }}
                  className={`rounded border px-2 py-0.5 text-[10px] font-medium disabled:opacity-45 ${
                    confirmClearCmds
                      ? "border-rose-500/80 bg-rose-950/70 text-rose-200"
                      : "border-zinc-700 bg-zinc-900 text-rose-300 hover:bg-rose-950/40"
                  }`}
                >
                  {confirmClearCmds ? "Confirm?" : "Clear All"}
                </button>
                {cmdIoStatus && (
                  <span className="text-[10px] text-emerald-400">{cmdIoStatus}</span>
                )}
                {cmdIoError && (
                  <span className="text-[10px] text-rose-300">{cmdIoError}</span>
                )}
              </div>

              {showCmdImport && (
                <div className="space-y-1.5 rounded border border-zinc-800 bg-zinc-950/70 p-2">
                  <textarea
                    rows={3}
                    value={cmdImportRaw}
                    onChange={(e) => setCmdImportRaw(e.target.value)}
                    onKeyDown={(e) => {
                      if (e.key === "Escape") {
                        e.preventDefault();
                        setShowCmdImport(false);
                        setCmdIoError(null);
                      }
                    }}
                    placeholder='[{"phrase": "arrow sign", "replacement": "=>"}]'
                    aria-label="Paste voice commands JSON"
                    className="w-full rounded border border-zinc-700 bg-zinc-950 px-2 py-1 font-mono text-[10px] text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none"
                  />
                  <div className="flex items-center gap-1.5">
                    <button
                      type="button"
                      disabled={!tauriAvailable || !cmdImportRaw.trim()}
                      onClick={() => {
                        setCmdIoError(null);
                        const prevKeys = new Set(
                          (draft.custom_voice_commands ?? []).map((r) =>
                            r.phrase.trim().toLowerCase(),
                          ),
                        );
                        let dupInPayload = 0;
                        try {
                          const rawParsed: unknown = JSON.parse(cmdImportRaw);
                          if (Array.isArray(rawParsed)) {
                            const seen = new Set<string>();
                            for (const item of rawParsed) {
                              const phrase =
                                item &&
                                typeof item === "object" &&
                                typeof (item as { phrase?: unknown }).phrase ===
                                  "string"
                                  ? (item as { phrase: string }).phrase.trim()
                                  : "";
                              if (!phrase) continue;
                              const key = phrase.toLowerCase();
                              if (seen.has(key)) {
                                dupInPayload += 1;
                              } else {
                                seen.add(key);
                              }
                            }
                          }
                        } catch {
                          // Rust validator returns the canonical JSON parse error below.
                        }
                        void importVoiceCommandsJson(cmdImportRaw)
                          .then((rules) => {
                            const newlyAdded = rules.filter(
                              (r) =>
                                !prevKeys.has(r.phrase.trim().toLowerCase()),
                            ).length;
                            const alreadyExisted = rules.length - newlyAdded;
                            const totalSkipped = dupInPayload + alreadyExisted;
                            const ruleLabel = (n: number) =>
                              n === 1 ? "rule" : "rules";
                            const dupLabel = (n: number) =>
                              n === 1 ? "duplicate" : "duplicates";
                            setDraft((prev) => ({
                              ...prev,
                              custom_voice_commands: rules,
                            }));
                            setCmdImportRaw("");
                            setShowCmdImport(false);
                            setCmdFilter("");
                            setLastRemovedCmd(null);
                            cancelEditCustomVoiceCommand();
                            const summary =
                              newlyAdded === 0 && totalSkipped > 0
                                ? `No new rules imported (${totalSkipped} ${dupLabel(totalSkipped)} skipped).`
                                : newlyAdded === 0
                                  ? "No new rules imported."
                                  : totalSkipped > 0
                                    ? `Imported ${newlyAdded} ${ruleLabel(newlyAdded)} (${totalSkipped} ${dupLabel(totalSkipped)} skipped).`
                                    : `Imported ${newlyAdded} ${ruleLabel(newlyAdded)}.`;
                            setCmdIoStatus(summary);
                            window.setTimeout(() => setCmdIoStatus(null), 2400);
                          })
                          .catch((err) =>
                            setCmdIoError(err instanceof Error ? err.message : String(err)),
                          );
                      }}
                      className="rounded border border-emerald-600/60 bg-emerald-950/40 px-2 py-0.5 text-[10px] font-medium text-emerald-200 hover:bg-emerald-900/50 disabled:opacity-45"
                    >
                      Apply Import
                    </button>
                    <button
                      type="button"
                      onClick={() => {
                        setShowCmdImport(false);
                        setCmdIoError(null);
                      }}
                      className="rounded border border-zinc-700 bg-zinc-900 px-2 py-0.5 text-[10px] text-zinc-400 hover:text-zinc-200"
                    >
                      Cancel
                    </button>
                  </div>
                </div>
              )}

              <div className="space-y-1 pt-1">
                <div className="flex flex-wrap items-center gap-2">
                  <label
                    htmlFor="polish-preview-input"
                    className="text-[10px] font-medium text-zinc-400"
                  >
                    Test Rule Pipeline{" "}
                    <span className="font-normal text-zinc-500">(uses saved settings)</span>
                  </label>
                  {(() => {
                    const ruleCount = draft.custom_voice_commands?.length ?? 0;
                    return (
                      <span className="rounded-full border border-zinc-800 bg-zinc-900/70 px-1.5 py-0.5 font-mono text-[9px] text-zinc-400">
                        {ruleCount} {ruleCount === 1 ? "rule" : "rules"}
                      </span>
                    );
                  })()}
                  {polishPreviewInput.length > 0 &&
                    (() => {
                      const trimmedIn = polishPreviewInput.trim();
                      const inputWords = trimmedIn
                        ? trimmedIn.split(/\s+/).length
                        : 0;
                      return (
                        <span className="font-mono text-[9px] text-zinc-500">
                          {inputWords} {inputWords === 1 ? "word" : "words"} ·{" "}
                          {polishPreviewInput.length}{" "}
                          {polishPreviewInput.length === 1 ? "char" : "chars"}
                        </span>
                      );
                    })()}
                  {savedVoiceCmdsFlash && (
                    <span
                      role="status"
                      aria-live="polite"
                      className="rounded-full border border-emerald-600/60 bg-emerald-950/50 px-1.5 py-0.5 text-[9px] font-medium text-emerald-300"
                    >
                      Saved ✓
                    </span>
                  )}
                  <span
                    role="status"
                    aria-live="polite"
                    className="sr-only"
                  >
                    {pipelineLiveStatus}
                  </span>
                </div>
                {hasUnsavedVoiceCommandChanges && (
                  <div
                    role="status"
                    aria-live="polite"
                    className="flex flex-wrap items-center justify-between gap-2 rounded border border-amber-600/50 bg-amber-950/30 px-2 py-1 text-[10px] text-amber-300"
                  >
                    <span>
                      Unsaved rule changes — save settings to reflect them in live preview and dictation.
                    </span>
                    <div className="flex shrink-0 items-center gap-1.5">
                      <button
                        type="button"
                        onClick={() => {
                          polishPreviewInputRef.current?.scrollIntoView({
                            behavior: "smooth",
                            block: "center",
                          });
                          polishPreviewInputRef.current?.focus();
                        }}
                        className="rounded border border-zinc-700 bg-zinc-900 px-2 py-0.5 text-[10px] font-medium text-sky-300 hover:bg-zinc-800"
                      >
                        Preview
                      </button>
                      <button
                        type="button"
                        disabled={savingVoiceCmds}
                        onClick={() => {
                          if (!confirmRevertUnsaved) {
                            setConfirmRevertUnsaved(true);
                            if (confirmRevertUnsavedTimerRef.current !== null) {
                              window.clearTimeout(
                                confirmRevertUnsavedTimerRef.current,
                              );
                            }
                            confirmRevertUnsavedTimerRef.current =
                              window.setTimeout(() => {
                                setConfirmRevertUnsaved(false);
                                confirmRevertUnsavedTimerRef.current = null;
                              }, 3000);
                            return;
                          }
                          revertVoiceCommandChanges();
                        }}
                        className={`rounded border px-2 py-0.5 text-[10px] font-medium disabled:opacity-45 ${
                          confirmRevertUnsaved
                            ? "border-amber-400 bg-amber-900/70 text-amber-100"
                            : "border-zinc-700 bg-zinc-900 text-zinc-200 hover:bg-zinc-800"
                        }`}
                      >
                        {confirmRevertUnsaved ? "Confirm?" : "Revert"}
                      </button>
                      <button
                        type="button"
                        disabled={!tauriAvailable || savingVoiceCmds}
                        onClick={saveVoiceCommandChangesNow}
                        className="rounded border border-amber-500/70 bg-amber-900/50 px-2 py-0.5 text-[10px] font-medium text-amber-100 hover:bg-amber-800/60 disabled:opacity-45"
                      >
                        {savingVoiceCmds ? "Saving…" : "Save now"}
                      </button>
                    </div>
                  </div>
                )}
                <div className="flex gap-1.5">
                  <input
                    ref={polishPreviewInputRef}
                    id="polish-preview-input"
                    type="text"
                    value={polishPreviewInput}
                    onChange={(e) => setPolishPreviewInput(e.target.value)}
                    onKeyDown={(e) => {
                      if (e.key === "Escape" && polishPreviewInput.length > 0) {
                        e.preventDefault();
                        e.stopPropagation();
                        clearPreview();
                      } else if (
                        (e.ctrlKey || e.metaKey) &&
                        e.shiftKey &&
                        e.key.toLowerCase() === "x" &&
                        (polishPreviewInput.length > 0 ||
                          polishPreviewOutput.length > 0)
                      ) {
                        e.preventDefault();
                        e.stopPropagation();
                        clearPreview();
                      } else if (
                        (e.ctrlKey || e.metaKey) &&
                        e.key === "Enter" &&
                        polishPreviewInput.trim().length > 0 &&
                        polishPreviewOutput.length > 0 &&
                        polishPreviewInput.trim() !== polishPreviewOutput
                      ) {
                        e.preventDefault();
                        e.stopPropagation();
                        usePreviewAsCustomVoiceCommand();
                      } else if (
                        (e.ctrlKey || e.metaKey) &&
                        e.shiftKey &&
                        e.key.toLowerCase() === "c" &&
                        polishPreviewOutput.length > 0 &&
                        tauriAvailable
                      ) {
                        e.preventDefault();
                        e.stopPropagation();
                        copyPreviewOutput();
                      } else if (
                        (e.ctrlKey || e.metaKey) &&
                        e.shiftKey &&
                        e.key.toLowerCase() === "i" &&
                        polishPreviewInput.length > 0 &&
                        tauriAvailable
                      ) {
                        e.preventDefault();
                        e.stopPropagation();
                        copyPreviewInput();
                      } else if (
                        (e.ctrlKey || e.metaKey) &&
                        e.shiftKey &&
                        e.key.toLowerCase() === "s" &&
                        polishPreviewInput.trim().length > 0 &&
                        polishPreviewOutput.length > 0 &&
                        polishPreviewInput.trim() !== polishPreviewOutput
                      ) {
                        e.preventDefault();
                        e.stopPropagation();
                        swapPreviewInputOutput();
                      } else if (
                        (e.ctrlKey || e.metaKey) &&
                        e.shiftKey &&
                        e.key.toLowerCase() === "f" &&
                        (draft.custom_voice_commands?.length ?? 0) > 0
                      ) {
                        e.preventDefault();
                        e.stopPropagation();
                        focusRuleFilter();
                      } else if (
                        (e.ctrlKey || e.metaKey) &&
                        e.shiftKey &&
                        e.key.toLowerCase() === "a"
                      ) {
                        e.preventDefault();
                        e.stopPropagation();
                        focusNewRuleInput();
                      }
                    }}
                    placeholder="Try: hello new line arrow sign world"
                    title="Test spoken text against custom rules (Ctrl+Shift+F to filter · Ctrl+Shift+A to add rule · Ctrl+Shift+X to clear)"
                    aria-keyshortcuts="Control+Shift+A Control+Shift+F Control+Shift+X Control+Enter Escape"
                    className="min-w-0 flex-1 rounded border border-zinc-700 bg-zinc-950 px-2 py-1 text-[11px] text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none"
                  />
                  <button
                    type="button"
                    onClick={() => {
                      const firstPhrase = (draft.custom_voice_commands ?? [])[0]?.phrase?.trim();
                      const sample = firstPhrase
                        ? `hello new line open paren quick test close paren ${firstPhrase}`
                        : "hello new line open paren quick test close paren";
                      setCopiedPreview(false);
                      setPolishPreviewInput(sample);
                    }}
                    className="shrink-0 rounded border border-zinc-700 bg-zinc-900 px-2 py-1 text-[10px] font-medium text-sky-300 hover:bg-zinc-800"
                  >
                    Try sample
                  </button>
                  {(() => {
                    const { allRules, isFiltered, filteredRules } =
                      getCustomVoiceCommandFilterState();
                    const source = isFiltered ? filteredRules : allRules;
                    const sampleCount = Math.min(
                      10,
                      source.filter((r) => r.phrase.trim()).length,
                    );
                    return (
                      <button
                        type="button"
                        disabled={sampleCount === 0}
                        title={
                          isFiltered
                            ? "Load up to 10 visible filtered rule phrases into the preview input"
                            : "Load up to 10 custom rule phrases into the preview input"
                        }
                        onClick={loadAllRulesIntoPreview}
                        className="shrink-0 rounded border border-zinc-700 bg-zinc-900 px-2 py-1 text-[10px] font-medium text-sky-300 hover:bg-zinc-800 disabled:opacity-45"
                      >
                        {`${isFiltered ? "Test visible" : "Test all"}${
                          sampleCount > 0 ? ` (${sampleCount})` : ""
                        }`}
                      </button>
                    );
                  })()}
                  <button
                    type="button"
                    disabled={!tauriAvailable || !polishPreviewInput}
                    title="Copy pipeline input (Ctrl+Shift+I / Cmd+Shift+I)"
                    aria-label="Copy pipeline test input"
                    onClick={copyPreviewInput}
                    className="shrink-0 rounded border border-zinc-700 bg-zinc-900 px-2 py-1 text-[10px] font-medium text-zinc-300 hover:bg-zinc-800 disabled:opacity-45"
                  >
                    {copiedPreviewInput ? "Copied ✓" : "Copy input"}
                  </button>
                  <button
                    type="button"
                    disabled={!polishPreviewInput && !polishPreviewOutput}
                    title="Clear input and refocus (Ctrl+Shift+X / Cmd+Shift+X)"
                    aria-label="Clear pipeline test input"
                    onClick={clearPreview}
                    className="shrink-0 rounded border border-zinc-700 bg-zinc-900 px-2 py-1 text-[10px] font-medium text-zinc-300 hover:bg-zinc-800 disabled:opacity-45"
                  >
                    Clear
                  </button>
                </div>
                {polishPreviewInput && (() => {
                  const trimmedOut = polishPreviewOutput.trim();
                  const wordCount = trimmedOut ? trimmedOut.split(/\s+/).length : 0;
                  const charCount = polishPreviewOutput.length;
                  return (
                    <div className="space-y-1">
                      <div className="flex items-start gap-1.5">
                        <pre
                          aria-label="Pipeline transformed output preview"
                          aria-live="polite"
                          title="Live output after applying custom voice rules (Ctrl+Shift+S to swap with input)"
                          className="min-w-0 flex-1 whitespace-pre-wrap break-words rounded border border-zinc-800 bg-zinc-950/80 px-2 py-1 font-mono text-[10px] text-emerald-300"
                        >
                          {polishPreviewOutput || "…"}
                        </pre>
                        <button
                          type="button"
                          disabled={!tauriAvailable || !polishPreviewOutput}
                          onClick={() => {
                            void copyTextToClipboard(polishPreviewOutput)
                              .then(() => {
                                setCopiedPreview(true);
                                announcePipelineStatus(
                                  "Pipeline output copied to clipboard.",
                                );
                                window.setTimeout(() => setCopiedPreview(false), 1600);
                              })
                              .catch(() => {});
                          }}
                          className="shrink-0 rounded border border-zinc-700 bg-zinc-900 px-2 py-1 text-[10px] font-medium text-zinc-300 hover:bg-zinc-800 disabled:opacity-45"
                        >
                          {copiedPreview ? "Copied ✓" : "Copy"}
                        </button>
                      </div>
                      {polishPreviewOutput && (() => {
                        const rulesApplied =
                          polishPreviewOutput !== polishPreviewInput;
                        return (
                          <div className="flex flex-wrap items-center gap-2">
                            <p className="font-mono text-[10px] text-zinc-500">
                              {wordCount} {wordCount === 1 ? "word" : "words"} ·{" "}
                              {polishPreviewInput.length} → {charCount} chars
                            </p>
                            <span
                              role="status"
                              aria-live="polite"
                              className={`rounded-full border px-1.5 py-0.5 text-[9px] font-medium ${
                                rulesApplied
                                  ? "border-emerald-600/50 bg-emerald-950/40 text-emerald-300"
                                  : "border-zinc-700 bg-zinc-900/70 text-zinc-400"
                              }`}
                            >
                              {rulesApplied ? "Rules applied" : "No change"}
                            </span>
                            <button
                              type="button"
                              disabled={!tauriAvailable || !polishPreviewOutput}
                              title="Copy output (Ctrl+Shift+C / Cmd+Shift+C)"
                              onClick={copyPreviewOutput}
                              className="rounded border border-zinc-700 bg-zinc-900 px-1.5 py-0.5 text-[9px] font-medium text-zinc-300 hover:bg-zinc-800 disabled:opacity-45"
                            >
                              {copiedPreviewOutput ? "Copied ✓" : "Copy output"}
                            </button>
                            {polishPreviewOutput.length > 0 &&
                              (() => {
                                const trimmedIn = polishPreviewInput.trim();
                                const inputWords = trimmedIn
                                  ? trimmedIn.split(/\s+/).length
                                  : 0;
                                const wordDelta = wordCount - inputWords;
                                const charDelta =
                                  polishPreviewOutput.length -
                                  polishPreviewInput.length;
                                const deltaLabel =
                                  trimmedIn === polishPreviewOutput
                                    ? "unchanged"
                                    : wordDelta !== 0
                                      ? `${wordDelta > 0 ? "+" : ""}${wordDelta} ${Math.abs(wordDelta) === 1 ? "word" : "words"}`
                                      : `${charDelta > 0 ? "+" : ""}${charDelta} ${Math.abs(charDelta) === 1 ? "char" : "chars"}`;
                                return (
                                  <span className="font-mono text-[9px] text-zinc-500">
                                    {wordCount}{" "}
                                    {wordCount === 1 ? "word" : "words"} ·{" "}
                                    {polishPreviewOutput.length}{" "}
                                    {polishPreviewOutput.length === 1
                                      ? "char"
                                      : "chars"}{" "}
                                    · {deltaLabel}
                                  </span>
                                );
                              })()}
                            {polishPreviewInput.trim().length > 0 &&
                              polishPreviewInput.trim() !==
                                polishPreviewOutput && (
                                <>
                                  <button
                                    type="button"
                                    title="Use as rule (Ctrl+Enter / Cmd+Enter)"
                                    onClick={usePreviewAsCustomVoiceCommand}
                                    className="rounded border border-zinc-700 bg-zinc-900 px-1.5 py-0.5 text-[9px] font-medium text-sky-300 hover:bg-zinc-800"
                                  >
                                    Use as rule
                                  </button>
                                  <button
                                    type="button"
                                    title="Swap input and output (Ctrl+Shift+S / Cmd+Shift+S)"
                                    aria-label="Swap pipeline test input and output"
                                    onClick={swapPreviewInputOutput}
                                    className="rounded border border-zinc-700 bg-zinc-900 px-1.5 py-0.5 text-[9px] font-medium text-zinc-300 hover:bg-zinc-800"
                                  >
                                    ⇅ Swap
                                  </button>
                                </>
                              )}
                          </div>
                        );
                      })()}
                    </div>
                  );
                })()}
              </div>
            </div>

            <div className="space-y-1 border-t border-zinc-800/70 pt-2">
              <label
                htmlFor="custom-fillers"
                className="text-[10px] font-medium text-zinc-400"
              >
                Custom Filler Words{" "}
                <span className="font-normal text-zinc-500">(optional, comma-separated)</span>
              </label>
              <div className="flex gap-1.5">
                <input
                  id="custom-fillers"
                  type="text"
                  value={fillerInput}
                  onChange={(e) => {
                    const raw = e.target.value;
                    setFillerInput(raw);
                    const parsed = raw
                      .split(",")
                      .map((s) => s.trim())
                      .filter(Boolean);
                    setDraft((prev) => ({
                      ...prev,
                      custom_filler_words: parsed,
                    }));
                  }}
                  placeholder="Defaults: um, uh, umm, uhh, er, ah"
                  className="min-w-0 flex-1 rounded border border-zinc-700 bg-zinc-950 px-2 py-1 font-mono text-[11px] text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none"
                />
                <button
                  type="button"
                  disabled={
                    (draft.custom_filler_words ?? []).length === 0 &&
                    !fillerInput.trim()
                  }
                  onClick={() => {
                    setFillerInput("");
                    setDraft((prev) => ({
                      ...prev,
                      custom_filler_words: [],
                    }));
                  }}
                  className="shrink-0 rounded border border-zinc-700 bg-zinc-900 px-2.5 py-1 text-[11px] font-medium text-zinc-300 hover:bg-zinc-800 disabled:opacity-45"
                >
                  Reset Defaults
                </button>
              </div>
            </div>

            <div className="space-y-1.5 border-t border-zinc-800/70 pt-2">
              <div className="flex items-center justify-between gap-2">
                <span className="text-[10px] font-medium text-zinc-400">
                  Smart App Executables
                </span>
                <button
                  type="button"
                  onClick={() =>
                    setDraft((prev) => ({
                      ...prev,
                      smart_app_list: [...DEFAULT_SMART_APP_LIST],
                    }))
                  }
                  className="text-[10px] text-zinc-400 hover:text-zinc-200"
                >
                  Reset Defaults
                </button>
              </div>
              <div className="flex flex-wrap gap-1">
                {(draft.smart_app_list ?? []).map((exe) => (
                  <span
                    key={exe}
                    className="inline-flex items-center gap-1 rounded border border-zinc-700 bg-zinc-900 px-1.5 py-0.5 font-mono text-[10px] text-zinc-200"
                  >
                    {exe}
                    <button
                      type="button"
                      aria-label={`Remove ${exe}`}
                      onClick={() =>
                        setDraft((prev) => ({
                          ...prev,
                          smart_app_list: (prev.smart_app_list ?? []).filter(
                            (x) => x !== exe,
                          ),
                        }))
                      }
                      className="text-zinc-500 hover:text-rose-300"
                    >
                      &times;
                    </button>
                  </span>
                ))}
              </div>
              <div className="flex gap-1.5">
                <input
                  type="text"
                  value={smartAppInput}
                  onChange={(e) => setSmartAppInput(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter") {
                      e.preventDefault();
                      const val = smartAppInput.trim();
                      if (!val) return;
                      setDraft((prev) => ({
                        ...prev,
                        smart_app_list: (prev.smart_app_list ?? []).some(
                          (x) => x.toLowerCase() === val.toLowerCase(),
                        )
                          ? prev.smart_app_list
                          : [...(prev.smart_app_list ?? []), val],
                      }));
                      setSmartAppInput("");
                    }
                  }}
                  placeholder="Add executable (e.g., warp.exe)"
                  className="min-w-0 flex-1 rounded border border-zinc-700 bg-zinc-950 px-2 py-1 font-mono text-[11px] text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none"
                />
                <button
                  type="button"
                  onClick={() => {
                    const val = smartAppInput.trim();
                    if (!val) return;
                    setDraft((prev) => ({
                      ...prev,
                      smart_app_list: (prev.smart_app_list ?? []).some(
                        (x) => x.toLowerCase() === val.toLowerCase(),
                      )
                        ? prev.smart_app_list
                        : [...(prev.smart_app_list ?? []), val],
                    }));
                    setSmartAppInput("");
                  }}
                  className="rounded border border-zinc-700 bg-zinc-800 px-2.5 py-1 text-[11px] font-medium text-zinc-100 hover:bg-zinc-700"
                >
                  Add
                </button>
              </div>
            </div>

            <div className="space-y-1.5 border-t border-zinc-800/70 pt-2">
              <div className="flex items-center justify-between gap-2">
                <span className="text-[10px] font-medium text-zinc-400">
                  Preserve Raw Apps (skip filler cleanup &amp; auto-punctuation)
                </span>
              </div>
              <div className="flex flex-wrap gap-1">
                {(draft.preserve_raw_apps ?? []).map((entry) => (
                  <span
                    key={entry}
                    className="inline-flex items-center gap-1 rounded border border-zinc-700 bg-zinc-900 px-1.5 py-0.5 font-mono text-[10px] text-amber-200"
                  >
                    {entry}
                    <button
                      type="button"
                      aria-label={`Remove raw app ${entry}`}
                      onClick={() =>
                        setDraft((prev) => ({
                          ...prev,
                          preserve_raw_apps: (prev.preserve_raw_apps ?? []).filter(
                            (x) => x !== entry,
                          ),
                        }))
                      }
                      className="text-zinc-500 hover:text-rose-300"
                    >
                      &times;
                    </button>
                  </span>
                ))}
              </div>
              <div className="flex gap-1.5">
                <input
                  type="text"
                  value={preserveRawInput}
                  onChange={(e) => setPreserveRawInput(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter") {
                      e.preventDefault();
                      const val = preserveRawInput.trim();
                      if (!val) return;
                      setDraft((prev) => ({
                        ...prev,
                        preserve_raw_apps: (prev.preserve_raw_apps ?? []).some(
                          (x) => x.toLowerCase() === val.toLowerCase(),
                        )
                          ? prev.preserve_raw_apps
                          : [...(prev.preserve_raw_apps ?? []), val],
                      }));
                      setPreserveRawInput("");
                    }
                  }}
                  placeholder="Exe or window title (e.g., Code.exe, vim)"
                  className="min-w-0 flex-1 rounded border border-zinc-700 bg-zinc-950 px-2 py-1 font-mono text-[11px] text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none"
                />
                <button
                  type="button"
                  onClick={() => {
                    const val = preserveRawInput.trim();
                    if (!val) return;
                    setDraft((prev) => ({
                      ...prev,
                      preserve_raw_apps: (prev.preserve_raw_apps ?? []).some(
                        (x) => x.toLowerCase() === val.toLowerCase(),
                      )
                        ? prev.preserve_raw_apps
                        : [...(prev.preserve_raw_apps ?? []), val],
                    }));
                    setPreserveRawInput("");
                  }}
                  className="rounded border border-zinc-700 bg-zinc-800 px-2.5 py-1 text-[11px] font-medium text-zinc-100 hover:bg-zinc-700"
                >
                  Add
                </button>
              </div>
            </div>

            <div className="space-y-1.5 border-t border-zinc-800/70 pt-2">
              <div className="flex items-center justify-between gap-2">
                <span className="text-[10px] font-medium text-zinc-400">
                  Ignored Apps (suppress hotkeys even in windowed mode)
                </span>
              </div>
              <div className="flex flex-wrap gap-1">
                {(draft.ignored_apps ?? []).map((entry) => (
                  <span
                    key={entry}
                    className="inline-flex items-center gap-1 rounded border border-zinc-700 bg-zinc-900 px-1.5 py-0.5 font-mono text-[10px] text-rose-200"
                  >
                    {entry}
                    <button
                      type="button"
                      aria-label={`Remove ignored app ${entry}`}
                      onClick={() =>
                        setDraft((prev) => ({
                          ...prev,
                          ignored_apps: (prev.ignored_apps ?? []).filter(
                            (x) => x !== entry,
                          ),
                        }))
                      }
                      className="text-zinc-500 hover:text-rose-300"
                    >
                      &times;
                    </button>
                  </span>
                ))}
              </div>
              <div className="flex gap-1.5">
                <input
                  type="text"
                  value={ignoredAppInput}
                  onChange={(e) => setIgnoredAppInput(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter") {
                      e.preventDefault();
                      const val = ignoredAppInput.trim();
                      if (!val) return;
                      setDraft((prev) => ({
                        ...prev,
                        ignored_apps: (prev.ignored_apps ?? []).some(
                          (x) => x.toLowerCase() === val.toLowerCase(),
                        )
                          ? prev.ignored_apps
                          : [...(prev.ignored_apps ?? []), val],
                      }));
                      setIgnoredAppInput("");
                    }
                  }}
                  placeholder="e.g. mstsc.exe or Remote Desktop"
                  className="min-w-0 flex-1 rounded border border-zinc-700 bg-zinc-950 px-2 py-1 font-mono text-[11px] text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none"
                />
                <button
                  type="button"
                  onClick={() => {
                    const val = ignoredAppInput.trim();
                    if (!val) return;
                    setDraft((prev) => ({
                      ...prev,
                      ignored_apps: (prev.ignored_apps ?? []).some(
                        (x) => x.toLowerCase() === val.toLowerCase(),
                      )
                        ? prev.ignored_apps
                        : [...(prev.ignored_apps ?? []), val],
                    }));
                    setIgnoredAppInput("");
                  }}
                  className="rounded border border-zinc-700 bg-zinc-800 px-2.5 py-1 text-[11px] font-medium text-zinc-100 hover:bg-zinc-700"
                >
                  Add
                </button>
              </div>
            </div>

            <div className="flex flex-wrap items-center justify-between gap-2 border-t border-zinc-800/70 pt-2">
              <div className="min-w-0 flex-1 text-[10px]">
                <span className="font-medium text-zinc-400">Last App: </span>
                {lastAppCtx?.filter_hint ? (
                  <code
                    title={lastAppCtx.window_title || lastAppCtx.app_name}
                    className="rounded border border-zinc-800 bg-zinc-900 px-1.5 py-0.5 font-mono text-sky-300"
                  >
                    {lastAppCtx.filter_hint}
                  </code>
                ) : (
                  <span className="text-zinc-500">
                    None yet — trigger a hotkey once
                  </span>
                )}
              </div>
              <div className="flex shrink-0 items-center gap-1.5">
                <button
                  type="button"
                  disabled={!tauriAvailable}
                  onClick={() => {
                    void getLastAppContext()
                      .then((ctx) => setLastAppCtx(ctx))
                      .catch(() => {});
                  }}
                  className="rounded border border-zinc-700 bg-zinc-900 px-2 py-0.5 text-[10px] font-medium text-zinc-300 hover:bg-zinc-800 disabled:opacity-45"
                >
                  Refresh
                </button>
                <button
                  type="button"
                  disabled={!tauriAvailable || !lastAppCtx?.filter_hint}
                  onClick={() => {
                    if (!lastAppCtx?.filter_hint) return;
                    void copyTextToClipboard(lastAppCtx.filter_hint)
                      .then(() => {
                        setLastAppCopied(true);
                        window.setTimeout(() => setLastAppCopied(false), 1800);
                      })
                      .catch(() => {});
                  }}
                  className="rounded border border-zinc-700 bg-zinc-900 px-2 py-0.5 text-[10px] font-medium text-zinc-200 hover:bg-zinc-800 disabled:opacity-45"
                >
                  {lastAppCopied ? "Copied ✓" : "Copy"}
                </button>
                {(
                  [
                    ["raw", "+ Raw", "preserve_raw_apps", "border-amber-700/60 text-amber-200 hover:bg-amber-950/40"],
                    ["pad", "+ Pad", "scratchpad_apps", "border-sky-700/60 text-sky-200 hover:bg-sky-950/40"],
                    ["ignore", "+ Ignore", "ignored_apps", "border-rose-700/60 text-rose-200 hover:bg-rose-950/40"],
                  ] as const
                ).map(([chipKey, label, field, tone]) => {
                  const hint = lastAppCtx?.filter_hint?.trim() ?? "";
                  const alreadyIn =
                    hint.length > 0 &&
                    (draft[field] ?? []).some(
                      (item) => item.toLowerCase() === hint.toLowerCase(),
                    );
                  return (
                    <button
                      key={chipKey}
                      type="button"
                      disabled={!hint || alreadyIn}
                      title={
                        alreadyIn
                          ? `${hint} is already in ${field}`
                          : `Add ${hint || "last app"} to ${field} (click Save Settings to persist)`
                      }
                      onClick={() => {
                        if (!hint || alreadyIn) return;
                        setDraft((prev) => ({
                          ...prev,
                          [field]: [...(prev[field] ?? []), hint],
                        }));
                        setAddedAppChip(chipKey);
                        window.setTimeout(() => {
                          setAddedAppChip((cur) => (cur === chipKey ? null : cur));
                        }, 1600);
                      }}
                      className={`rounded border bg-zinc-900 px-2 py-0.5 text-[10px] font-medium disabled:opacity-45 ${tone}`}
                    >
                      {addedAppChip === chipKey ? "Added ✓" : label}
                    </button>
                  );
                })}
              </div>
            </div>
          </div>
        </div>

        <div id="section-audio" className="scroll-mt-14 space-y-1.5 border-t border-zinc-800/80 pt-3">
          <div className="flex flex-wrap items-center justify-between gap-2 text-xs">
            <div className="flex items-center gap-2">
              <span className="font-medium text-zinc-300">Live Mic Check</span>
              <button
                type="button"
                disabled={!tauriAvailable}
                onClick={() => {
                  if (testingMic) {
                    setTestingMic(false);
                    void cancelRecording().catch(() => {});
                  } else {
                    setTestingMic(true);
                    void startRecording().catch(() => setTestingMic(false));
                  }
                }}
                className="rounded border border-zinc-700 bg-zinc-900 px-2 py-0.5 text-[10px] font-medium text-zinc-200 hover:bg-zinc-800 disabled:opacity-45"
              >
                {testingMic ? "Stop Test" : "Test Mic"}
              </button>
            </div>
            <span
              className={
                micLevel >= 0.16
                  ? "text-emerald-300"
                  : micLevel > 0.01
                    ? "text-amber-300"
                    : "text-zinc-500"
              }
            >
              {micStatusLabel}
            </span>
          </div>
          <div className="h-2 w-full overflow-hidden rounded-full border border-zinc-800 bg-zinc-950">
            <div
              style={{ width: `${Math.round(micLevel * 100)}%` }}
              className={`h-full transition-[width] duration-75 ${
                micLevel >= 0.16 ? "bg-emerald-500" : "bg-amber-400"
              }`}
            />
          </div>
        </div>

        <div className="grid gap-3 border-t border-zinc-800/80 pt-3 sm:grid-cols-2">
          <div className="space-y-1.5 rounded-lg border border-zinc-800 bg-zinc-950/70 p-3">
            <div className="flex items-center justify-between gap-2">
              <span className="text-xs font-medium text-zinc-200">Last Dictation</span>
              <div className="flex items-center gap-1.5">
                {lastMetrics && (
                  <span className="rounded border border-zinc-700 bg-zinc-900 px-1.5 py-0.5 font-mono text-[10px] text-zinc-300">
                    {lastMetrics.route}
                  </span>
                )}
                <button
                  type="button"
                  disabled={!tauriAvailable}
                  onClick={() => {
                    void getDiagnosticsSnapshot()
                      .then((snap) =>
                        copyTextToClipboard(JSON.stringify(snap, null, 2)),
                      )
                      .then(() => {
                        setDiagCopied(true);
                        window.setTimeout(() => setDiagCopied(false), 1800);
                      })
                      .catch(() => {});
                  }}
                  className="rounded border border-zinc-700 bg-zinc-900 px-2 py-0.5 text-[10px] font-medium text-zinc-300 hover:bg-zinc-800 disabled:opacity-45"
                >
                  {diagCopied ? "Copied!" : "Copy Diagnostics"}
                </button>
              </div>
            </div>
            {lastMetrics ? (
              <div className="space-y-1 font-mono text-[11px] text-zinc-400">
                <p>
                  Audio <span className="text-zinc-100">{lastMetrics.audio_ms ?? 0}ms</span>{" "}
                  &middot; STT <span className="text-zinc-100">{lastMetrics.stt_ms}ms</span>{" "}
                  &middot; Cleanup <span className="text-zinc-100">{lastMetrics.llm_ms}ms</span>{" "}
                  &middot; Total <span className="text-zinc-100">{lastMetrics.total_ms}ms</span>
                </p>
                <p>
                  Engine: <span className="text-zinc-200">{lastMetrics.engine || "STT"}</span>{" "}
                  &middot; Mode: <span className="text-zinc-200">{lastMetrics.smart_mode || "general"}</span>
                </p>
                <p>
                  Paste: <span className="text-zinc-200">{lastMetrics.paste_mode}</span>{" "}
                  &middot; Diff Guard:{" "}
                  <span
                    className={
                      lastMetrics.diff_guard_triggered
                        ? "text-amber-300"
                        : "text-emerald-300"
                    }
                  >
                    {lastMetrics.diff_guard_triggered ? "Triggered" : "OK"}
                  </span>
                </p>
              </div>
            ) : (
              <p className="text-[11px] text-zinc-500">
                No runs recorded yet in this session (RAM-only).
              </p>
            )}
          </div>

          <div className="flex flex-col justify-between gap-2 rounded-lg border border-zinc-800 bg-zinc-950/70 p-3">
            <div className="flex items-center justify-between gap-2">
              <div>
                <p className="text-xs font-medium text-zinc-200">Updates</p>
                <p className="text-[11px] text-zinc-500">
                  On-demand check against GitHub Releases.
                </p>
              </div>
              <div className="flex flex-wrap shrink-0 items-center justify-end gap-1.5">
                <button
                  type="button"
                  disabled={!tauriAvailable}
                  onClick={() => {
                    void exportDiagnosticsSummary()
                      .then(() => {
                        setDiagMdCopied(true);
                        window.setTimeout(() => setDiagMdCopied(false), 1800);
                      })
                      .catch(() => {});
                  }}
                  className="shrink-0 rounded-lg border border-zinc-700 bg-zinc-900 px-2.5 py-1 text-[11px] font-medium text-zinc-200 hover:bg-zinc-800 disabled:opacity-45"
                >
                  {diagMdCopied ? "Copied ✓" : "Copy Diagnostics"}
                </button>
                <button
                  type="button"
                  disabled={!tauriAvailable}
                  title={
                    diagSavedFile
                      ? `Saved ${diagSavedFile}`
                      : "Save secret-free diagnostics JSON to config folder"
                  }
                  onClick={() => {
                    setDiagSaveError(null);
                    void saveDiagnosticsBundleToFile()
                      .then((filename) => {
                        setDiagSavedFile(filename);
                        window.setTimeout(() => setDiagSavedFile(null), 2600);
                      })
                      .catch((err) => {
                        setDiagSaveError(formatIpcError(err));
                      });
                  }}
                  className="shrink-0 rounded-lg border border-zinc-700 bg-zinc-900 px-2.5 py-1 text-[11px] font-medium text-zinc-200 hover:bg-zinc-800 disabled:opacity-45"
                >
                  {diagSavedFile ? "Saved ✓" : "Save Report"}
                </button>
                <button
                  type="button"
                  disabled={!tauriAvailable}
                  onClick={() => {
                    void getDiagnosticsSummaryText()
                      .then((summary) => copyTextToClipboard(summary))
                      .then(() => {
                        setDiagSummaryCopied(true);
                        window.setTimeout(() => setDiagSummaryCopied(false), 1800);
                      })
                      .catch(() => {});
                  }}
                  className="shrink-0 rounded-lg border border-zinc-700 bg-zinc-900 px-2.5 py-1 text-[11px] font-medium text-zinc-200 hover:bg-zinc-800 disabled:opacity-45"
                >
                  {diagSummaryCopied ? "Copied ✓" : "Copy Summary"}
                </button>
                <button
                  type="button"
                  disabled={!tauriAvailable || checkingUpdate}
                  onClick={() => void handleCheckForUpdates()}
                  className="shrink-0 rounded-lg border border-zinc-700 bg-zinc-900 px-2.5 py-1 text-[11px] font-medium text-zinc-200 hover:bg-zinc-800 disabled:opacity-45"
                >
                  {checkingUpdate ? "Checking..." : "Check for Updates"}
                </button>
              </div>
            </div>
            {diagSaveError && (
              <p className="text-[11px] text-rose-300">{diagSaveError}</p>
            )}
            {diagSavedFile && !diagSaveError && (
              <div className="flex flex-wrap items-center gap-2 text-[10px]">
                <span className="font-mono text-emerald-300">
                  Saved {diagSavedFile} to config folder
                </span>
                <button
                  type="button"
                  disabled={!tauriAvailable}
                  onClick={() => void openConfigFolder().catch(() => {})}
                  className="text-sky-300 underline hover:text-sky-200 disabled:opacity-45"
                >
                  Open Folder
                </button>
                <button
                  type="button"
                  disabled={!tauriAvailable}
                  onClick={() => {
                    void getConfigDirPath()
                      .then((dir) => copyTextToClipboard(dir))
                      .then(() => {
                        setConfigPathCopied("diag");
                        window.setTimeout(() => {
                          setConfigPathCopied((cur) => (cur === "diag" ? null : cur));
                        }, 1800);
                      })
                      .catch(() => {});
                  }}
                  className="text-zinc-300 underline hover:text-zinc-100 disabled:opacity-45"
                >
                  {configPathCopied === "diag" ? "Copied ✓" : "Copy Path"}
                </button>
              </div>
            )}
            {updateError && (
              <p className="text-[11px] text-rose-300">{updateError}</p>
            )}
            {updateInfo && !updateError && (
              <p className="text-[11px] text-zinc-300">
                {updateInfo.update_available ? (
                  <>
                    Update available:{" "}
                    <a
                      href={updateInfo.release_url}
                      target="_blank"
                      rel="noreferrer"
                      className="font-mono text-emerald-300 underline hover:text-emerald-200"
                    >
                      v{updateInfo.latest_version}
                    </a>{" "}
                    (current v{updateInfo.current_version})
                  </>
                ) : (
                  <span className="text-emerald-300">
                    Up to date (v{updateInfo.current_version})
                  </span>
                )}
              </p>
            )}
          </div>
        </div>

        <div id="section-backup" className="scroll-mt-14 space-y-2 rounded-lg border border-zinc-800 bg-zinc-950/70 p-3">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div>
              <span className="text-xs font-medium text-zinc-200">
                Settings Backup (Non-Secret JSON)
              </span>
              <p className="text-[10px] text-zinc-500">
                Exports preferences, dictionary, snippets, and rules without API keys.
              </p>
            </div>
            <div className="flex items-center gap-1.5">
              <button
                type="button"
                disabled={!tauriAvailable || backupBusy}
                onClick={() => {
                  setBackupBusy(true);
                  setBackupError(null);
                  setBackupMessage(null);
                  void exportNonSecretConfig()
                    .then((json) => {
                      const blob = new Blob([json], { type: "application/json" });
                      const url = URL.createObjectURL(blob);
                      const a = document.createElement("a");
                      a.href = url;
                      a.download = "flowing-pen-config-backup.json";
                      a.click();
                      URL.revokeObjectURL(url);
                      setBackupMessage("Exported non-secret settings backup.");
                    })
                    .catch((err) =>
                      setBackupError(
                        err instanceof Error ? err.message : String(err),
                      ),
                    )
                    .finally(() => setBackupBusy(false));
                }}
                className="rounded border border-zinc-700 bg-zinc-900 px-2.5 py-1 text-[11px] font-medium text-zinc-200 hover:bg-zinc-800 disabled:opacity-45"
              >
                Export Settings
              </button>
              <button
                type="button"
                disabled={!tauriAvailable || backupBusy}
                onClick={() => {
                  setBackupBusy(true);
                  setBackupError(null);
                  setBackupMessage(null);
                  void exportSafeSettings()
                    .then(() => {
                      setExportCopied(true);
                      setBackupMessage("Copied safe JSON settings backup to clipboard.");
                      window.setTimeout(() => setExportCopied(false), 1800);
                    })
                    .catch((err) =>
                      setBackupError(
                        err instanceof Error ? err.message : String(err),
                      ),
                    )
                    .finally(() => setBackupBusy(false));
                }}
                className="rounded border border-zinc-700 bg-zinc-900 px-2.5 py-1 text-[11px] font-medium text-zinc-200 hover:bg-zinc-800 disabled:opacity-45"
              >
                {exportCopied ? "Exported ✓" : "Copy Safe JSON"}
              </button>
              <button
                type="button"
                disabled={!tauriAvailable || backupBusy}
                onClick={() => {
                  setShowPasteImport((prev) => !prev);
                  setBackupError(null);
                }}
                className="rounded border border-zinc-700 bg-zinc-900 px-2.5 py-1 text-[11px] font-medium text-zinc-200 hover:bg-zinc-800 disabled:opacity-45"
              >
                {showPasteImport ? "Close Paste" : "Paste JSON"}
              </button>
              <button
                type="button"
                disabled={!tauriAvailable || backupBusy}
                onClick={() => backupFileInputRef.current?.click()}
                className="rounded border border-zinc-700 bg-zinc-900 px-2.5 py-1 text-[11px] font-medium text-zinc-200 hover:bg-zinc-800 disabled:opacity-45"
              >
                Import Settings
              </button>
              <button
                type="button"
                disabled={!tauriAvailable || backupBusy}
                onClick={() => {
                  setBackupBusy(true);
                  setBackupError(null);
                  setBackupMessage(null);
                  void restorePreviousConfigBackup()
                    .then((restored) => {
                      setDraft((prev) => ({ ...prev, ...restored }));
                      setBackupMessage("Restored previous config backup (config.bak.1.json).");
                      void getConfigBackupStatus()
                        .then((s) => setBackupStatus(s))
                        .catch(() => {});
                    })
                    .catch((err) =>
                      setBackupError(
                        err instanceof Error ? err.message : String(err),
                      ),
                    )
                    .finally(() => setBackupBusy(false));
                }}
                className="rounded border border-amber-700/60 bg-zinc-900 px-2.5 py-1 text-[11px] font-medium text-amber-200 hover:bg-amber-950/50 disabled:opacity-45"
              >
                Restore Backup
              </button>
              {backupStatus && (
                <span
                  title={
                    backupStatus.latest_modified_unix_secs
                      ? `Latest backup: ${new Date(backupStatus.latest_modified_unix_secs * 1000).toLocaleString()}`
                      : "Save settings to create your first rolling backup"
                  }
                  className="font-mono text-[10px] text-zinc-400"
                >
                  {backupStatus.count === 0
                    ? "No backup yet"
                    : `${backupStatus.count} ${backupStatus.count === 1 ? "backup" : "backups"} ready`}
                </span>
              )}
              <button
                type="button"
                disabled={!tauriAvailable}
                onClick={() => {
                  void openConfigFolder().catch((err) =>
                    setBackupError(
                      err instanceof Error ? err.message : String(err),
                    ),
                  );
                }}
                className="rounded border border-zinc-700 bg-zinc-900 px-2.5 py-1 text-[11px] font-medium text-zinc-200 hover:bg-zinc-800 disabled:opacity-45"
              >
                Open Config Folder
              </button>
              <button
                type="button"
                disabled={!tauriAvailable}
                onClick={() => {
                  void getConfigDirPath()
                    .then((dir) => copyTextToClipboard(dir))
                    .then(() => {
                      setConfigPathCopied("backup");
                      window.setTimeout(() => {
                        setConfigPathCopied((cur) => (cur === "backup" ? null : cur));
                      }, 1800);
                    })
                    .catch((err) =>
                      setBackupError(
                        err instanceof Error ? err.message : String(err),
                      ),
                    );
                }}
                className="rounded border border-zinc-700 bg-zinc-900 px-2.5 py-1 text-[11px] font-medium text-zinc-200 hover:bg-zinc-800 disabled:opacity-45"
              >
                {configPathCopied === "backup" ? "Copied ✓" : "Copy Path"}
              </button>
              <input
                ref={backupFileInputRef}
                type="file"
                accept=".json,application/json"
                className="hidden"
                onChange={(e) => {
                  const file = e.target.files?.[0];
                  e.target.value = "";
                  if (!file) return;
                  setBackupBusy(true);
                  setBackupError(null);
                  setBackupMessage(null);
                  void file
                    .text()
                    .then((raw) => importNonSecretConfig(raw))
                    .then((next) => {
                      setDraft((prev) => ({ ...prev, ...next }));
                      setBackupMessage("Imported settings backup successfully.");
                      void getConfigBackupStatus()
                        .then((s) => setBackupStatus(s))
                        .catch(() => {});
                    })
                    .catch((err) =>
                      setBackupError(
                        err instanceof Error ? err.message : String(err),
                      ),
                    )
                    .finally(() => setBackupBusy(false));
                }}
              />
            </div>
          </div>
          {showPasteImport && (
            <div className="space-y-2 border-t border-zinc-800/70 pt-2">
              <textarea
                rows={4}
                value={pasteImportJson}
                onChange={(e) => setPasteImportJson(e.target.value)}
                placeholder="Paste exported Flowing Pen settings JSON here…"
                className="w-full rounded-lg border border-zinc-700 bg-zinc-950 p-2 font-mono text-[11px] text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none"
              />
              <div className="flex justify-end gap-2">
                <button
                  type="button"
                  disabled={!tauriAvailable || backupBusy || !pasteImportJson.trim()}
                  onClick={() => {
                    setBackupBusy(true);
                    setBackupError(null);
                    setBackupMessage(null);
                    void importSafeSettings(pasteImportJson)
                      .then((next) => {
                        setDraft((prev) => ({ ...prev, ...next }));
                        setPasteImportJson("");
                        setShowPasteImport(false);
                        setBackupMessage("Applied pasted settings backup successfully.");
                        void getConfigBackupStatus()
                          .then((s) => setBackupStatus(s))
                          .catch(() => {});
                      })
                      .catch((err) =>
                        setBackupError(
                          err instanceof Error ? err.message : String(err),
                        ),
                      )
                      .finally(() => setBackupBusy(false));
                  }}
                  className="rounded border border-emerald-600/70 bg-emerald-950/60 px-3 py-1 text-[11px] font-medium text-emerald-200 hover:bg-emerald-900/60 disabled:opacity-45"
                >
                  Apply
                </button>
              </div>
            </div>
          )}
          {backupMessage && (
            <p className="text-[11px] text-emerald-300">{backupMessage}</p>
          )}
          {backupError && (
            <p className="text-[11px] text-rose-300">{backupError}</p>
          )}
          <div className="flex flex-wrap items-center justify-between gap-2 border-t border-zinc-800/70 pt-2 text-[10px]">
            <div className="min-w-0 flex-1 space-y-1 font-mono text-zinc-400">
              {backupFiles.length === 0 ? (
                <span className="text-zinc-500">No backups yet</span>
              ) : (
                <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
                  <span className="text-zinc-400">Backups:</span>
                  {backupFiles.map((b) => {
                    const sizeLabel =
                      b.size_bytes >= 1024
                        ? `${(b.size_bytes / 1024).toFixed(1)} KB`
                        : `${b.size_bytes} B`;
                    const tsTitle = b.modified_epoch_secs
                      ? new Date(b.modified_epoch_secs * 1000).toLocaleString()
                      : "Unknown modified time";
                    const isConfirming = confirmRestoreSlot === b.name;
                    return (
                      <span
                        key={b.name}
                        title={tsTitle}
                        className="inline-flex items-center gap-1 rounded border border-zinc-800 bg-zinc-900/70 px-1.5 py-0.5"
                      >
                        <span className="text-zinc-200">{b.name}</span>
                        <span>({sizeLabel})</span>
                        <button
                          type="button"
                          disabled={!tauriAvailable || backupBusy}
                          onClick={() => {
                            if (!isConfirming) {
                              setConfirmRestoreSlot(b.name);
                              window.setTimeout(() => {
                                setConfirmRestoreSlot((cur) =>
                                  cur === b.name ? null : cur,
                                );
                              }, 3000);
                              return;
                            }
                            setConfirmRestoreSlot(null);
                            setBackupBusy(true);
                            setBackupError(null);
                            setBackupMessage(null);
                            void restoreConfigBackup(b.name)
                              .then((restored) => {
                                setDraft((prev) => ({ ...prev, ...restored }));
                                setBackupMessage(`Restored backup slot ${b.name}.`);
                                void getConfigBackupStatus()
                                  .then((s) => setBackupStatus(s))
                                  .catch(() => {});
                                void getConfigBackupsInfo()
                                  .then((files) => setBackupFiles(files))
                                  .catch(() => {});
                              })
                              .catch((err) =>
                                setBackupError(
                                  err instanceof Error ? err.message : String(err),
                                ),
                              )
                              .finally(() => setBackupBusy(false));
                          }}
                          className={`rounded border px-1.5 py-0.5 font-sans text-[9px] font-medium disabled:opacity-45 ${
                            isConfirming
                              ? "border-amber-500/80 bg-amber-950/70 text-amber-200"
                              : "border-zinc-700 bg-zinc-950 text-amber-200 hover:bg-amber-950/40"
                          }`}
                        >
                          {isConfirming ? "Confirm?" : "Restore"}
                        </button>
                      </span>
                    );
                  })}
                </div>
              )}
            </div>
            <button
              type="button"
              disabled={!tauriAvailable}
              onClick={() => {
                void getConfigBackupStatus()
                  .then((s) => setBackupStatus(s))
                  .catch(() => {});
                void getConfigBackupsInfo()
                  .then((files) => setBackupFiles(files))
                  .catch(() => {});
              }}
              className="shrink-0 rounded border border-zinc-700 bg-zinc-900 px-2 py-0.5 text-[10px] font-medium text-zinc-300 hover:bg-zinc-800 disabled:opacity-45"
            >
              Refresh
            </button>
          </div>
        </div>

        <div className="space-y-2 rounded-lg border border-zinc-800 bg-zinc-950/70 p-3">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div>
              <span className="text-xs font-medium text-zinc-200">
                Dictation Stats
              </span>
              <p className="text-[10px] text-zinc-500">
                Local-only productivity metrics (vs. 40 WPM typing baseline).
              </p>
            </div>
            <button
              type="button"
              disabled={!tauriAvailable}
              onClick={() => {
                void resetStats()
                  .then((fresh) => {
                    setStats(fresh);
                    setSessionStats({
                      dictations: 0,
                      words: 0,
                      recording_ms: 0,
                      avg_wpm: 0,
                    });
                  })
                  .catch(() => {});
              }}
              className="rounded border border-zinc-700 bg-zinc-900 px-2 py-1 text-[11px] font-medium text-zinc-300 hover:bg-zinc-800 disabled:opacity-45"
            >
              Reset Stats
            </button>
          </div>
          <div className="grid grid-cols-2 gap-2 sm:grid-cols-4">
            <div className="rounded border border-zinc-800/80 bg-zinc-900/60 px-2.5 py-1.5">
              <p className="text-[10px] text-zinc-500">Total Words</p>
              <p className="font-mono text-sm font-semibold text-zinc-100">
                {stats?.total_words ?? 0}
              </p>
            </div>
            <div className="rounded border border-zinc-800/80 bg-zinc-900/60 px-2.5 py-1.5">
              <p className="text-[10px] text-zinc-500">Minutes Saved</p>
              <p className="font-mono text-sm font-semibold text-emerald-300">
                {((stats?.total_words ?? 0) / 40).toFixed(1)}
              </p>
            </div>
            <div className="rounded border border-zinc-800/80 bg-zinc-900/60 px-2.5 py-1.5">
              <p className="text-[10px] text-zinc-500">Dictations</p>
              <p className="font-mono text-sm font-semibold text-zinc-100">
                {stats?.total_dictations ?? 0}
              </p>
            </div>
            <div className="rounded border border-zinc-800/80 bg-zinc-900/60 px-2.5 py-1.5">
              <p className="text-[10px] text-zinc-500">Day Streak</p>
              <p className="font-mono text-sm font-semibold text-sky-300">
                {stats?.streak_days ?? 0}
              </p>
            </div>
          </div>
          <div className="flex flex-wrap items-center gap-2 border-t border-zinc-800/70 pt-2 text-[11px]">
            <span className="text-[10px] font-medium text-zinc-400">
              This Session:
            </span>
            <span className="rounded border border-zinc-800 bg-zinc-900/70 px-2 py-0.5 font-mono text-zinc-200">
              {sessionStats?.dictations ?? 0} dictations
            </span>
            <span className="rounded border border-zinc-800 bg-zinc-900/70 px-2 py-0.5 font-mono text-zinc-200">
              {sessionStats?.words ?? 0} words
            </span>
            <span className="rounded border border-zinc-800 bg-zinc-900/70 px-2 py-0.5 font-mono text-emerald-300">
              {sessionStats?.avg_wpm ?? 0} Avg WPM
            </span>
            <button
              type="button"
              disabled={!tauriAvailable}
              onClick={() => {
                void resetSessionStats()
                  .then((fresh) => setSessionStats(fresh))
                  .catch(() => {});
              }}
              className="rounded border border-zinc-700 bg-zinc-900 px-2 py-0.5 text-[10px] font-medium text-zinc-300 hover:bg-zinc-800 disabled:opacity-45"
            >
              Reset
            </button>
          </div>
        </div>

        <div className="space-y-2 rounded-lg border border-zinc-800 bg-zinc-950/70 p-3">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div>
              <span className="text-xs font-medium text-zinc-200">
                Transcribe Audio File (.wav)
              </span>
              <p className="text-[10px] text-zinc-500">
                Drop or pick a local .wav file to transcribe offline via whisper.cpp.
              </p>
            </div>
            <button
              type="button"
              disabled={!tauriAvailable || wavBusy}
              onClick={() => wavFileInputRef.current?.click()}
              className="rounded border border-zinc-700 bg-zinc-900 px-2.5 py-1 text-[11px] font-medium text-zinc-200 hover:bg-zinc-800 disabled:opacity-45"
            >
              Choose .wav
            </button>
            <input
              ref={wavFileInputRef}
              type="file"
              accept=".wav,audio/wav"
              className="hidden"
              onChange={(e) => {
                const file = e.target.files?.[0];
                e.target.value = "";
                if (!file) return;
                setWavBusy(true);
                setWavError(null);
                setWavResult(null);
                void file
                  .arrayBuffer()
                  .then((buf) =>
                    transcribeAudioBytes(file.name, Array.from(new Uint8Array(buf))),
                  )
                  .then((text) => setWavResult(text))
                  .catch((err) =>
                    setWavError(err instanceof Error ? err.message : String(err)),
                  )
                  .finally(() => setWavBusy(false));
              }}
            />
          </div>

          <div
            onDragOver={(e) => {
              e.preventDefault();
              setWavDragOver(true);
            }}
            onDragLeave={() => setWavDragOver(false)}
            onDrop={(e) => {
              e.preventDefault();
              setWavDragOver(false);
              const file = e.dataTransfer.files?.[0];
              if (!file) return;
              setWavBusy(true);
              setWavError(null);
              setWavResult(null);
              void file
                .arrayBuffer()
                .then((buf) =>
                  transcribeAudioBytes(file.name, Array.from(new Uint8Array(buf))),
                )
                .then((text) => setWavResult(text))
                .catch((err) =>
                  setWavError(err instanceof Error ? err.message : String(err)),
                )
                .finally(() => setWavBusy(false));
            }}
            className={`rounded-lg border border-dashed px-3 py-2 text-center text-[11px] transition ${
              wavDragOver
                ? "border-emerald-400 bg-emerald-950/30 text-emerald-200"
                : "border-zinc-700 bg-zinc-900/40 text-zinc-400"
            }`}
          >
            {wavBusy ? "Transcribing audio file…" : "Drag & drop a .wav file here"}
          </div>

          <div className="flex gap-1.5">
            <input
              type="text"
              value={wavPath}
              onChange={(e) => setWavPath(e.target.value)}
              placeholder="Or paste .wav path (e.g., C:\audio\note.wav)"
              className="min-w-0 flex-1 rounded-lg border border-zinc-700 bg-zinc-950 px-2.5 py-1 font-mono text-[11px] text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none"
            />
            <button
              type="button"
              disabled={!tauriAvailable || wavBusy || !wavPath.trim()}
              onClick={() => {
                setWavBusy(true);
                setWavError(null);
                setWavResult(null);
                void transcribeAudioFile(wavPath)
                  .then((text) => setWavResult(text))
                  .catch((err) =>
                    setWavError(err instanceof Error ? err.message : String(err)),
                  )
                  .finally(() => setWavBusy(false));
              }}
              className="rounded-lg border border-zinc-700 bg-zinc-800 px-2.5 py-1 text-[11px] font-medium text-zinc-100 hover:bg-zinc-700 disabled:opacity-45"
            >
              Transcribe
            </button>
          </div>

          {wavError && <p className="text-[11px] text-rose-300">{wavError}</p>}
          {wavResult !== null && (
            <div className="space-y-1.5 rounded border border-zinc-800 bg-zinc-900/70 p-2.5">
              <div className="flex items-center justify-between gap-2">
                <span className="text-[10px] font-medium text-emerald-300">
                  Transcript Ready
                </span>
                <button
                  type="button"
                  onClick={() => {
                    void copyTextToClipboard(wavResult)
                      .then(() => {
                        setWavCopied(true);
                        window.setTimeout(() => setWavCopied(false), 1500);
                      })
                      .catch(() => {});
                  }}
                  className="rounded border border-zinc-700 bg-zinc-950 px-2 py-0.5 text-[10px] text-zinc-200 hover:bg-zinc-800"
                >
                  {wavCopied ? "Copied!" : "Copy"}
                </button>
              </div>
              <p className="max-h-32 overflow-y-auto whitespace-pre-wrap text-[11px] text-zinc-200">
                {wavResult || "(Empty transcript)"}
              </p>
            </div>
          )}
        </div>

        <div className="space-y-2 rounded-lg border border-zinc-800 bg-zinc-950/70 p-3">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div>
              <span className="text-xs font-medium text-zinc-200">
                Custom Dictionary (Auto-Replace)
              </span>
              <p className="text-[10px] text-zinc-500">
                Case-insensitive word/phrase replacements applied after transcription (save to persist).
              </p>
            </div>
          </div>
          <div className="flex flex-wrap items-center gap-1.5">
            <input
              type="text"
              value={replaceFrom}
              onChange={(e) => setReplaceFrom(e.target.value)}
              placeholder="From (e.g., flowing pen)"
              className="min-w-[140px] flex-1 rounded-lg border border-zinc-700 bg-zinc-950 px-2.5 py-1 text-[11px] text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none"
            />
            <span className="text-xs text-zinc-500">&rarr;</span>
            <input
              type="text"
              value={replaceTo}
              onChange={(e) => setReplaceTo(e.target.value)}
              placeholder="To (e.g., Flowing Pen)"
              className="min-w-[140px] flex-1 rounded-lg border border-zinc-700 bg-zinc-950 px-2.5 py-1 text-[11px] text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none"
            />
            <button
              type="button"
              onClick={() => {
                const from = replaceFrom.trim();
                if (!from) return;
                const nextRule: ReplacementRule = { from, to: replaceTo };
                setDraft((prev) => ({
                  ...prev,
                  custom_replacements: [
                    ...(prev.custom_replacements ?? []).filter(
                      (r) => r.from.toLowerCase() !== from.toLowerCase(),
                    ),
                    nextRule,
                  ],
                }));
                setReplaceFrom("");
                setReplaceTo("");
              }}
              className="rounded-lg border border-zinc-700 bg-zinc-800 px-2.5 py-1 text-[11px] font-medium text-zinc-100 hover:bg-zinc-700"
            >
              Add
            </button>
          </div>
          <div className="flex items-center gap-1.5">
            <input
              type="text"
              value={dictFilter}
              onChange={(e) => setDictFilter(e.target.value)}
              placeholder="Search replacements & snippets…"
              aria-label="Search replacements and snippets"
              className="min-w-0 flex-1 rounded-lg border border-zinc-700 bg-zinc-950 px-2.5 py-1 text-[11px] text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none"
            />
            {dictFilter && (
              <button
                type="button"
                aria-label="Clear filter"
                onClick={() => setDictFilter("")}
                className="rounded-lg border border-zinc-700 bg-zinc-900 px-2 py-1 text-[11px] text-zinc-400 hover:text-zinc-100"
              >
                ×
              </button>
            )}
          </div>
          {(draft.custom_replacements ?? []).length > 0 && (
            <ul className="space-y-1">
              {(draft.custom_replacements ?? [])
                .map((rule, idx) => ({ rule, idx }))
                .filter(({ rule }) => {
                  const q = dictFilter.trim().toLowerCase();
                  if (!q) return true;
                  return (
                    rule.from.toLowerCase().includes(q) ||
                    rule.to.toLowerCase().includes(q)
                  );
                })
                .map(({ rule, idx }) => (
                <li
                  key={`${rule.from}-${idx}`}
                  className="flex flex-wrap items-center gap-1.5 rounded border border-zinc-800/80 bg-zinc-900/60 px-2 py-1"
                >
                  <input
                    type="text"
                    value={rule.from}
                    onChange={(e) => {
                      const val = e.target.value;
                      setDraft((prev) => ({
                        ...prev,
                        custom_replacements: (prev.custom_replacements ?? []).map(
                          (r, i) => (i === idx ? { ...r, from: val } : r),
                        ),
                      }));
                    }}
                    className="min-w-[110px] flex-1 rounded border border-zinc-700/80 bg-zinc-950 px-2 py-0.5 text-[11px] text-zinc-200 focus:border-zinc-500 focus:outline-none"
                  />
                  <span className="text-[11px] text-zinc-500">&rarr;</span>
                  <input
                    type="text"
                    value={rule.to}
                    onChange={(e) => {
                      const val = e.target.value;
                      setDraft((prev) => ({
                        ...prev,
                        custom_replacements: (prev.custom_replacements ?? []).map(
                          (r, i) => (i === idx ? { ...r, to: val } : r),
                        ),
                      }));
                    }}
                    className="min-w-[110px] flex-1 rounded border border-zinc-700/80 bg-zinc-950 px-2 py-0.5 text-[11px] text-emerald-200 focus:border-zinc-500 focus:outline-none"
                  />
                  <button
                    type="button"
                    onClick={() =>
                      setDraft((prev) => ({
                        ...prev,
                        custom_replacements: (prev.custom_replacements ?? []).filter(
                          (_, i) => i !== idx,
                        ),
                      }))
                    }
                    className="text-[11px] text-zinc-400 hover:text-rose-300"
                  >
                    Remove
                  </button>
                </li>
              ))}
            </ul>
          )}
        </div>

        <div id="section-scratchpad" className="scroll-mt-14 space-y-2 rounded-lg border border-zinc-800 bg-zinc-950/70 p-3">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <button
              type="button"
              onClick={() => setScratchpadOpen((prev) => !prev)}
              aria-expanded={scratchpadOpen}
              className="flex items-center gap-2 text-left"
            >
              <span className="text-[10px] text-zinc-400">
                {scratchpadOpen ? "▾" : "▸"}
              </span>
              <div>
                <span className="text-xs font-medium text-zinc-200">
                  Scratchpad (RAM-only)
                </span>
                <p className="text-[10px] text-zinc-500">
                  Quick multi-sentence notes in memory only — never written to disk.
                </p>
              </div>
            </button>
            <div className="flex flex-wrap items-center gap-2">
              <label className="flex cursor-pointer items-center gap-1.5 rounded border border-zinc-700/80 bg-zinc-900 px-2 py-0.5 text-[10px] text-zinc-200 hover:bg-zinc-800">
                <input
                  type="checkbox"
                  checked={dictateToScratchpad}
                  disabled={!tauriAvailable}
                  onChange={(e) => {
                    const next = e.target.checked;
                    setDictateToScratchpadState(next);
                    if (tauriAvailable) {
                      void setDictateToScratchpad(next)
                        .then((applied) => setDictateToScratchpadState(applied))
                        .catch(() => setDictateToScratchpadState(!next));
                    }
                  }}
                  className="h-3 w-3 accent-sky-400"
                />
                <span>Dictate to Scratchpad</span>
              </label>
              {!scratchpadOpen && scratchpadText.trim().length > 0 && (
                <span className="rounded border border-zinc-800 bg-zinc-900 px-1.5 py-0.5 font-mono text-[10px] text-zinc-400">
                  {scratchpadText.trim().split(/\s+/).length} words
                </span>
              )}
            </div>
          </div>
          {scratchpadOpen && (
            <div className="space-y-2 pt-1">
              <textarea
                rows={4}
                value={scratchpadText}
                disabled={!tauriAvailable}
                placeholder="Draft or paste multi-sentence notes here (kept strictly in RAM until cleared or app exit)..."
                onChange={(e) => {
                  const next = e.target.value;
                  setScratchpadText(next);
                  if (tauriAvailable) {
                    void setScratchpad(next).catch(() => {});
                  }
                }}
                className="w-full resize-y rounded-lg border border-zinc-700/80 bg-zinc-900/80 px-2.5 py-2 text-xs text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-500 focus:outline-none disabled:opacity-45"
              />
              <div className="flex flex-wrap items-center justify-between gap-2">
                <span className="font-mono text-[10px] text-zinc-500">
                  {scratchpadText.trim()
                    ? scratchpadText.trim().split(/\s+/).length
                    : 0}{" "}
                  words &middot; {scratchpadText.length} chars
                </span>
                <div className="flex items-center gap-1.5">
                  <button
                    type="button"
                    disabled={!tauriAvailable || scratchpadText.length === 0}
                    onClick={() => {
                      void copyScratchpad()
                        .then((count) => {
                          if (count > 0) {
                            setScratchpadCopied(true);
                            window.setTimeout(() => setScratchpadCopied(false), 1800);
                          }
                        })
                        .catch(() => {});
                    }}
                    className="rounded-lg border border-zinc-700 bg-zinc-900 px-2.5 py-1 text-[11px] font-medium text-zinc-200 hover:bg-zinc-800 disabled:opacity-45"
                  >
                    {scratchpadCopied ? "Copied ✓" : "Copy"}
                  </button>
                  <button
                    type="button"
                    disabled={!tauriAvailable || scratchpadText.length === 0}
                    onClick={() => {
                      void copyAndClearScratchpad()
                        .then((count) => {
                          if (count > 0) {
                            setScratchpadText("");
                            setCanUndoClearScratchpad(true);
                            setScratchpadCopied(false);
                            setScratchpadCopiedCleared(true);
                            window.setTimeout(
                              () => setScratchpadCopiedCleared(false),
                              1800,
                            );
                          }
                        })
                        .catch(() => {});
                    }}
                    className="rounded-lg border border-sky-700/60 bg-zinc-900 px-2.5 py-1 text-[11px] font-medium text-sky-300 hover:bg-sky-950/40 disabled:opacity-45"
                  >
                    {scratchpadCopiedCleared ? "Copied & Cleared ✓" : "Copy & Clear"}
                  </button>
                  <button
                    type="button"
                    disabled={!tauriAvailable || scratchpadText.length === 0}
                    onClick={() => {
                      if (scratchpadText.length > 0) {
                        setCanUndoClearScratchpad(true);
                      }
                      setScratchpadText("");
                      setScratchpadCopied(false);
                      setScratchpadCopiedCleared(false);
                      void clearScratchpad().catch(() => {});
                    }}
                    className="rounded-lg border border-zinc-700 bg-zinc-900 px-2.5 py-1 text-[11px] font-medium text-zinc-300 hover:bg-zinc-800 disabled:opacity-45"
                  >
                    Clear
                  </button>
                  {canUndoClearScratchpad && (
                    <button
                      type="button"
                      disabled={!tauriAvailable}
                      onClick={() => {
                        void restoreClearedScratchpad()
                          .then((restored) => {
                            setScratchpadText(restored);
                            setCanUndoClearScratchpad(false);
                          })
                          .catch(() => {
                            setCanUndoClearScratchpad(false);
                          });
                      }}
                      className="rounded-lg border border-amber-700/60 bg-zinc-900 px-2.5 py-1 text-[11px] font-medium text-amber-200 hover:bg-amber-950/40 disabled:opacity-45"
                    >
                      Undo Clear
                    </button>
                  )}
                </div>
              </div>
              <div className="space-y-1.5 border-t border-zinc-800/70 pt-2">
                <p className="text-[10px] font-medium text-zinc-400">
                  Auto-Scratchpad Apps{" "}
                  <span className="font-normal text-zinc-500">
                    (exe basename or window title — click Save Settings to persist)
                  </span>
                </p>
                {(draft.scratchpad_apps ?? []).length > 0 && (
                  <div className="flex flex-wrap gap-1">
                    {(draft.scratchpad_apps ?? []).map((entry) => (
                      <span
                        key={entry}
                        className="inline-flex items-center gap-1 rounded border border-sky-700/50 bg-sky-950/30 px-2 py-0.5 font-mono text-[10px] text-sky-200"
                      >
                        {entry}
                        <button
                          type="button"
                          aria-label={`Remove ${entry}`}
                          onClick={() =>
                            setDraft((prev) => ({
                              ...prev,
                              scratchpad_apps: (prev.scratchpad_apps ?? []).filter(
                                (item) => item !== entry,
                              ),
                            }))
                          }
                          className="text-sky-300/70 hover:text-rose-300"
                        >
                          ×
                        </button>
                      </span>
                    ))}
                  </div>
                )}
                <div className="flex gap-1.5">
                  <input
                    type="text"
                    value={scratchpadAppInput}
                    placeholder="e.g. SumatraPDF.exe or Netflix"
                    onChange={(e) => setScratchpadAppInput(e.target.value)}
                    onKeyDown={(e) => {
                      if (e.key === "Enter") {
                        e.preventDefault();
                        const val = scratchpadAppInput.trim();
                        if (!val) return;
                        setDraft((prev) => ({
                          ...prev,
                          scratchpad_apps: (prev.scratchpad_apps ?? []).some(
                            (item) => item.toLowerCase() === val.toLowerCase(),
                          )
                            ? prev.scratchpad_apps
                            : [...(prev.scratchpad_apps ?? []), val],
                        }));
                        setScratchpadAppInput("");
                      }
                    }}
                    className="min-w-0 flex-1 rounded border border-zinc-700/80 bg-zinc-900 px-2 py-1 font-mono text-[11px] text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-500 focus:outline-none"
                  />
                  <button
                    type="button"
                    onClick={() => {
                      const val = scratchpadAppInput.trim();
                      if (!val) return;
                      setDraft((prev) => ({
                        ...prev,
                        scratchpad_apps: (prev.scratchpad_apps ?? []).some(
                          (item) => item.toLowerCase() === val.toLowerCase(),
                        )
                          ? prev.scratchpad_apps
                          : [...(prev.scratchpad_apps ?? []), val],
                      }));
                      setScratchpadAppInput("");
                    }}
                    className="rounded border border-zinc-700 bg-zinc-900 px-2.5 py-1 text-[11px] font-medium text-zinc-200 hover:bg-zinc-800"
                  >
                    Add
                  </button>
                </div>
              </div>
            </div>
          )}
        </div>

        <div id="section-history" className="scroll-mt-14 space-y-2 rounded-lg border border-zinc-800 bg-zinc-950/70 p-3">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div>
              <span className="text-xs font-medium text-zinc-200">
                Recent Dictations (RAM-only)
              </span>
              <p className="text-[10px] text-zinc-500">
                Last 10 dictations in memory only — pinned entries survive eviction.
              </p>
            </div>
            <div className="flex flex-wrap items-center gap-1.5">
              <button
                type="button"
                title={
                  hasBufferedAudio
                    ? "Re-run STT & dictionary rules on the last audio buffer in RAM"
                    : "No audio buffered in RAM yet"
                }
                disabled={!tauriAvailable || !hasBufferedAudio || retranscribing}
                onClick={() => {
                  setRetranscribing(true);
                  setRecentStatus("Re-transcribing last audio from RAM…");
                  void retranscribeLastAudio()
                    .then((text) =>
                      copyTextToClipboard(text).then(() =>
                        setRecentStatus("Re-transcribed & copied to clipboard."),
                      ),
                    )
                    .catch((err) =>
                      setRecentStatus(
                        err instanceof Error ? err.message : String(err),
                      ),
                    )
                    .finally(() => setRetranscribing(false));
                }}
                className="rounded border border-sky-600/60 bg-zinc-900 px-2 py-1 text-[11px] font-medium text-sky-300 hover:bg-sky-950/50 disabled:opacity-45"
              >
                {retranscribing ? "Re-Transcribing…" : "Re-Transcribe Last"}
              </button>
              <button
                type="button"
                disabled={!tauriAvailable || (recentDictations.length === 0 && !hasBufferedAudio)}
                onClick={() => {
                  void undoLastDictation()
                    .then((msg) => {
                      setRecentStatus(msg);
                      return getRecentDictations().then((list) =>
                        setRecentDictations(list),
                      );
                    })
                    .catch((err) =>
                      setRecentStatus(
                        err instanceof Error ? err.message : String(err),
                      ),
                    );
                }}
                className="rounded border border-amber-600/60 bg-zinc-900 px-2 py-1 text-[11px] font-medium text-amber-300 hover:bg-amber-950/50 disabled:opacity-45"
              >
                Undo Last
              </button>
              <button
                type="button"
                disabled={recentDictations.length === 0}
                onClick={() => {
                  const q = recentSearch.trim().toLowerCase();
                  const visible = recentDictations.filter((entry) => {
                    if (!q) return true;
                    return (
                      entry.text.toLowerCase().includes(q) ||
                      entry.smart_mode.toLowerCase().includes(q) ||
                      entry.engine.toLowerCase().includes(q)
                    );
                  });
                  const content = visible
                    .map((entry) => {
                      const tag = entry.pinned ? "[PINNED] " : "";
                      return `${tag}[${entry.smart_mode} | ${entry.engine}]\n${entry.text}`;
                    })
                    .join("\n\n---\n\n");
                  const blob = new Blob([content], { type: "text/plain;charset=utf-8" });
                  const url = URL.createObjectURL(blob);
                  const a = document.createElement("a");
                  a.href = url;
                  a.download = "flowing-pen-recent-dictations.txt";
                  a.click();
                  URL.revokeObjectURL(url);
                  setRecentStatus(`Exported ${visible.length} dictation(s) to .txt.`);
                }}
                className="rounded border border-zinc-700 bg-zinc-900 px-2 py-1 text-[11px] font-medium text-zinc-300 hover:bg-zinc-800 disabled:opacity-45"
              >
                Export (.txt)
              </button>
              <button
                type="button"
                disabled={!tauriAvailable || recentDictations.length === 0}
                onClick={() => {
                  void copyHistoryExport("md")
                    .then((count) => {
                      setCopiedExportMd(true);
                      setRecentStatus(`Copied ${count} dictation(s) as Markdown.`);
                      window.setTimeout(() => setCopiedExportMd(false), 1800);
                    })
                    .catch((err) =>
                      setRecentStatus(
                        err instanceof Error ? err.message : String(err),
                      ),
                    );
                }}
                className="rounded border border-zinc-700 bg-zinc-900 px-2 py-1 text-[11px] font-medium text-zinc-300 hover:bg-zinc-800 disabled:opacity-45"
              >
                {copiedExportMd ? "Copied ✓" : "Copy MD"}
              </button>
              <button
                type="button"
                disabled={!tauriAvailable || recentDictations.length === 0}
                onClick={() => {
                  void exportHistoryMarkdown()
                    .then((filename) => {
                      setExportedHistoryFile(filename);
                      setRecentStatus(`Saved ${filename} to config folder.`);
                    })
                    .catch((err) => {
                      setExportedHistoryFile(null);
                      setRecentStatus(
                        err instanceof Error ? err.message : String(err),
                      );
                    });
                }}
                className="rounded border border-zinc-700 bg-zinc-900 px-2 py-1 text-[11px] font-medium text-zinc-200 hover:bg-zinc-800 disabled:opacity-45"
              >
                Export MD
              </button>
              <button
                type="button"
                disabled={!tauriAvailable || recentDictations.length === 0}
                onClick={() => {
                  void repasteLastDictation()
                    .then(() => setRecentStatus("Re-pasted last dictation."))
                    .catch((err) =>
                      setRecentStatus(
                        err instanceof Error ? err.message : String(err),
                      ),
                    );
                }}
                className="rounded border border-emerald-600/60 bg-zinc-900 px-2 py-1 text-[11px] font-medium text-emerald-300 hover:bg-emerald-950/50 disabled:opacity-45"
              >
                Re-paste Last
              </button>
              <button
                type="button"
                disabled={
                  !tauriAvailable || !recentDictations.some((e) => !e.pinned)
                }
                onClick={() => {
                  void clearUnpinnedHistory()
                    .then((remaining) => {
                      setRecentDictations(remaining);
                      setConfirmClearAll(false);
                      setCanUndoClearHistory(true);
                      setRecentStatus(
                        remaining.length > 0
                          ? `Cleared unpinned history (${remaining.length} pinned kept).`
                          : "Cleared unpinned history.",
                      );
                    })
                    .catch(() => {});
                }}
                className="rounded border border-zinc-700 bg-zinc-900 px-2 py-1 text-[11px] font-medium text-zinc-300 hover:bg-zinc-800 disabled:opacity-45"
              >
                Clear Unpinned
              </button>
              {canUndoClearHistory && (
                <button
                  type="button"
                  disabled={!tauriAvailable}
                  onClick={() => {
                    void undoClearHistory()
                      .then((restored) => {
                        setRecentDictations(restored);
                        setCanUndoClearHistory(false);
                        setRecentStatus(
                          `Restored ${restored.length} dictation(s).`,
                        );
                      })
                      .catch(() => setCanUndoClearHistory(false));
                  }}
                  className="rounded border border-amber-700/60 bg-zinc-900 px-2 py-1 text-[11px] font-medium text-amber-200 hover:bg-amber-950/40 disabled:opacity-45"
                >
                  Undo Clear
                </button>
              )}
              <button
                type="button"
                disabled={!tauriAvailable || recentDictations.length === 0}
                onClick={() => {
                  if (!confirmClearAll) {
                    setConfirmClearAll(true);
                    window.setTimeout(() => setConfirmClearAll(false), 3000);
                    return;
                  }
                  setConfirmClearAll(false);
                  void clearRecentDictations(true)
                    .then(() => {
                      setRecentDictations([]);
                      setCanUndoClearHistory(false);
                      setRecentStatus("Cleared all history including pinned items.");
                    })
                    .catch(() => {});
                }}
                className={`rounded border px-2 py-1 text-[11px] font-medium disabled:opacity-45 ${
                  confirmClearAll
                    ? "border-rose-500/80 bg-rose-950/70 text-rose-200"
                    : "border-zinc-700 bg-zinc-900 text-rose-300 hover:bg-rose-950/40"
                }`}
              >
                {confirmClearAll ? "Confirm?" : "Clear All"}
              </button>
            </div>
          </div>

          {(() => {
            const q = recentSearch.trim().toLowerCase();
            const pinnedCount = recentDictations.filter((entry) => entry.pinned).length;
            const hasFilter = Boolean(q) || pinnedOnly;
            const filtered = recentDictations.filter((entry) => {
              if (pinnedOnly && !entry.pinned) return false;
              if (!q) return true;
              return (
                entry.text.toLowerCase().includes(q) ||
                entry.smart_mode.toLowerCase().includes(q) ||
                entry.engine.toLowerCase().includes(q)
              );
            });
            return (
              <>
                <div className="flex flex-wrap items-center gap-1.5">
                  <input
                    type="text"
                    value={recentSearch}
                    onChange={(e) => setRecentSearch(e.target.value)}
                    onKeyDown={(e) => {
                      if (e.key === "Escape") {
                        setRecentSearch("");
                      }
                    }}
                    placeholder="Search recent dictations…"
                    aria-label="Search recent dictations"
                    className="min-w-0 flex-1 rounded border border-zinc-800 bg-zinc-900/70 px-2.5 py-1 text-[11px] text-zinc-200 placeholder:text-zinc-500 focus:border-zinc-500 focus:outline-none"
                  />
                  {recentSearch && (
                    <button
                      type="button"
                      aria-label="Clear history search"
                      onClick={() => setRecentSearch("")}
                      className="rounded border border-zinc-700 bg-zinc-900 px-2 py-1 text-[11px] text-zinc-400 hover:text-zinc-100"
                    >
                      ×
                    </button>
                  )}
                  <button
                    type="button"
                    aria-pressed={pinnedOnly}
                    onClick={() => setPinnedOnly((prev) => !prev)}
                    className={`shrink-0 rounded border px-2 py-1 text-[10px] font-medium transition-colors ${
                      pinnedOnly
                        ? "border-amber-500/70 bg-amber-950/60 text-amber-200"
                        : "border-zinc-700 bg-zinc-900 text-zinc-300 hover:bg-zinc-800"
                    }`}
                  >
                    {pinnedCount > 0 ? `Pinned only (${pinnedCount})` : "Pinned only"}
                  </button>
                  <button
                    type="button"
                    disabled={
                      !tauriAvailable ||
                      pinnedCount === 0
                    }
                    onClick={() => {
                      void copyPinnedDictations()
                        .then((count) => {
                          setCopiedPinnedCount(count);
                          setRecentStatus(`Copied ${count} pinned dictation(s).`);
                          window.setTimeout(() => setCopiedPinnedCount(null), 1800);
                        })
                        .catch((err) =>
                          setRecentStatus(
                            err instanceof Error ? err.message : String(err),
                          ),
                        );
                    }}
                    className="shrink-0 rounded border border-amber-600/60 bg-zinc-900 px-2 py-1 text-[10px] font-medium text-amber-200 hover:bg-amber-950/50 disabled:opacity-45"
                  >
                    {copiedPinnedCount !== null ? "Copied ✓" : "Copy Pinned"}
                  </button>
                  {hasFilter && (
                    <span className="shrink-0 font-mono text-[10px] text-zinc-400">
                      Showing {filtered.length} of {recentDictations.length}
                    </span>
                  )}
                </div>

                {recentStatus && (
                  <div className="flex flex-wrap items-center gap-2 text-[10px] text-zinc-400">
                    <span>{recentStatus}</span>
                    {exportedHistoryFile && (
                      <button
                        type="button"
                        disabled={!tauriAvailable}
                        onClick={() => void openConfigFolder().catch(() => {})}
                        className="text-sky-300 underline hover:text-sky-200 disabled:opacity-45"
                      >
                        Open Folder
                      </button>
                    )}
                  </div>
                )}

                {recentDictations.length > 0 ? (
                  filtered.length === 0 && hasFilter ? (
                    <div className="flex flex-wrap items-center justify-between gap-2 rounded border border-zinc-800/80 bg-zinc-900/40 px-3 py-2 text-[11px]">
                      <span className="text-zinc-400">
                        {pinnedOnly && !q
                          ? "No pinned dictations yet."
                          : pinnedOnly
                            ? `No pinned dictations match "${recentSearch.trim()}"`
                            : `No dictations match "${recentSearch.trim()}"`}
                      </span>
                      <button
                        type="button"
                        onClick={() => {
                          setRecentSearch("");
                          setPinnedOnly(false);
                        }}
                        className="rounded border border-zinc-700 bg-zinc-900 px-2 py-0.5 text-[10px] font-medium text-zinc-200 hover:bg-zinc-800"
                      >
                        Reset Filters
                      </button>
                    </div>
                  ) : (
                  <ul className="max-h-48 space-y-1.5 overflow-y-auto pr-1">
                    {filtered.map((entry) => {
                      const isLong = entry.text.length > 180;
                      const isExpanded = Boolean(expandedEntryIds[entry.id]);
                      return (
                  <li
                    key={entry.id}
                    className={`flex items-start justify-between gap-2 rounded border px-2.5 py-1.5 ${
                      entry.pinned
                        ? "border-amber-500/40 bg-amber-950/15"
                        : "border-zinc-800/80 bg-zinc-900/60"
                    }`}
                  >
                    <div className="min-w-0 flex-1 space-y-0.5">
                      <div className="flex flex-wrap items-center gap-1 text-[9px] font-mono">
                        {entry.pinned && (
                          <span className="rounded border border-amber-500/50 bg-amber-950/60 px-1 py-0.5 text-amber-200">
                            pinned
                          </span>
                        )}
                        <span className="rounded border border-zinc-700 bg-zinc-950 px-1 py-0.5 text-zinc-300">
                          {entry.smart_mode}
                        </span>
                        <span className="rounded border border-zinc-700 bg-zinc-950 px-1 py-0.5 text-zinc-400">
                          {entry.engine}
                        </span>
                      </div>
                      <p
                        className={`text-[11px] text-zinc-200 ${
                          isLong && !isExpanded
                            ? "line-clamp-2 break-words"
                            : isExpanded
                              ? "whitespace-pre-wrap break-words"
                              : "truncate"
                        }`}
                      >
                        {isLong && !isExpanded
                          ? `${entry.text.slice(0, 180)}…`
                          : entry.text}
                      </p>
                      {isLong && (
                        <button
                          type="button"
                          onClick={() =>
                            setExpandedEntryIds((prev) => ({
                              ...prev,
                              [entry.id]: !prev[entry.id],
                            }))
                          }
                          className="text-[10px] font-medium text-sky-300 hover:text-sky-200"
                        >
                          {isExpanded ? "Show less" : "Show more"}
                        </button>
                      )}
                    </div>
                    <div className="flex shrink-0 items-center gap-1">
                      <button
                        type="button"
                        title="Append to RAM-only Scratchpad"
                        onClick={() => {
                          void appendToScratchpad(entry.text)
                            .then((updated) => {
                              setScratchpadText(updated);
                              setAddedPadId(entry.id);
                              window.setTimeout(() => {
                                setAddedPadId((cur) => (cur === entry.id ? null : cur));
                              }, 1600);
                            })
                            .catch(() => {});
                        }}
                        className="rounded border border-sky-700/60 bg-zinc-950 px-2 py-0.5 text-[10px] text-sky-300 hover:bg-sky-950/40"
                      >
                        {addedPadId === entry.id ? "Added ✓" : "+ Pad"}
                      </button>
                      <button
                        type="button"
                        onClick={() => {
                          void togglePinRecentDictation(entry.id)
                            .then((next) => setRecentDictations(next))
                            .catch(() => {});
                        }}
                        className="rounded border border-zinc-700 bg-zinc-950 px-2 py-0.5 text-[10px] text-zinc-300 hover:bg-zinc-800"
                      >
                        {entry.pinned ? "Unpin" : "Pin"}
                      </button>
                      <button
                        type="button"
                        onClick={() => {
                          void copyTextToClipboard(entry.text)
                            .then(() => {
                              setCopiedEntryId(entry.id);
                              setRecentStatus("Copied to clipboard.");
                              window.setTimeout(() => {
                                setCopiedEntryId((cur) =>
                                  cur === entry.id ? null : cur,
                                );
                              }, 1600);
                            })
                            .catch(() => {});
                        }}
                        className="rounded border border-zinc-700 bg-zinc-950 px-2 py-0.5 text-[10px] text-zinc-300 hover:bg-zinc-800"
                      >
                        {copiedEntryId === entry.id ? "Copied ✓" : "Copy"}
                      </button>
                    </div>
                  </li>
                      );
                    })}
            </ul>
                  )
          ) : (
            <p className="text-[11px] text-zinc-500">
              No dictations recorded yet in this session.
            </p>
          )}
              </>
            );
          })()}
        </div>

        <div className="space-y-1 border-t border-zinc-800/80 pt-3">
          <label
            htmlFor="cleanup-prompt"
            className="text-xs font-medium text-zinc-300"
          >
            Cleanup Prompt
          </label>
          <textarea
            id="cleanup-prompt"
            rows={4}
            value={draft.cleanup_prompt}
            onChange={(e) =>
              setDraft((prev) => ({ ...prev, cleanup_prompt: e.target.value }))
            }
            className="w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-xs leading-5 text-zinc-100 focus:border-zinc-400 focus:outline-none"
          />
        </div>
      </section>
        </>
      )}

      {section === "dictionary" && (
        <section className="rounded-xl border border-zinc-800 bg-zinc-900/70 p-4 space-y-4">
        <div className="space-y-2 border-b border-zinc-800/80 pb-3">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div>
              <h3 className="text-xs font-semibold text-zinc-200">
                Per-App Smart Modes
              </h3>
              <p className="text-[11px] text-zinc-500">
                Auto-adapt tone for Code (VS Code, Antigravity, Terminal), Chat (Slack, Discord, WhatsApp), and Formal (Gmail, Docs, LinkedIn, Word, Notion).
              </p>
            </div>
            <label className="inline-flex items-center gap-2 text-xs text-zinc-200">
              <input
                type="checkbox"
                aria-label="Auto-adapt tone for Code, Chat, and Formal apps"
                checked={draft.smart_modes_enabled}
                onChange={(e) =>
                  setDraft((prev) => ({
                    ...prev,
                    smart_modes_enabled: e.target.checked,
                  }))
                }
                className="h-4 w-4 accent-emerald-500"
              />
              Enabled
            </label>
          </div>

          <div className="space-y-1.5 pt-1">
            <span className="text-[11px] font-medium text-zinc-300">
              Custom App Mode Overrides
            </span>
            <div className="flex flex-wrap items-center gap-2">
              <input
                type="text"
                value={customRuleProc}
                onChange={(e) => setCustomRuleProc(e.target.value)}
                placeholder="Process name (e.g., obsidian.exe, warp.exe)"
                className="min-w-[180px] flex-1 rounded-lg border border-zinc-700 bg-zinc-950 px-2.5 py-1 font-mono text-xs text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none"
              />
              <select
                value={customRuleCategory}
                onChange={(e) =>
                  setCustomRuleCategory(e.target.value as CustomAppRule["category"])
                }
                className="rounded-lg border border-zinc-700 bg-zinc-950 px-2.5 py-1 text-xs text-zinc-100 focus:border-zinc-400 focus:outline-none"
              >
                <option value="code_terminal">Code</option>
                <option value="chat">Chat</option>
                <option value="email_pro">Formal</option>
                <option value="general">General</option>
              </select>
              <button
                type="button"
                onClick={() => {
                  const proc = customRuleProc.trim();
                  if (!proc) return;
                  setDraft((prev) => ({
                    ...prev,
                    custom_app_rules: [
                      ...prev.custom_app_rules.filter(
                        (r) => r.process_name.toLowerCase() !== proc.toLowerCase(),
                      ),
                      { process_name: proc, category: customRuleCategory },
                    ],
                  }));
                  setCustomRuleProc("");
                }}
                className="rounded-lg border border-zinc-700 bg-zinc-800 px-2.5 py-1 text-xs font-medium text-zinc-100 hover:bg-zinc-700"
              >
                Add
              </button>
            </div>
            {draft.custom_app_rules.length > 0 && (
              <ul className="space-y-1">
                {draft.custom_app_rules.map((rule) => (
                  <li
                    key={rule.process_name}
                    className="flex items-center justify-between gap-2 rounded border border-zinc-800 bg-zinc-950/70 px-2.5 py-1 text-[11px]"
                  >
                    <span className="font-mono text-zinc-200">
                      {rule.process_name} &rarr;{" "}
                      <span className="text-emerald-300">{rule.category}</span>
                    </span>
                    <button
                      type="button"
                      onClick={() =>
                        setDraft((prev) => ({
                          ...prev,
                          custom_app_rules: prev.custom_app_rules.filter(
                            (r) => r.process_name !== rule.process_name,
                          ),
                        }))
                      }
                      className="text-zinc-400 hover:text-rose-300"
                    >
                      Remove
                    </button>
                  </li>
                ))}
              </ul>
            )}
          </div>
        </div>
        <div className="space-y-2">
          <label htmlFor="vocab-input" className="text-xs font-medium text-zinc-300">
            Personal Dictionary (Custom Vocabulary)
          </label>
          <div className="flex gap-2">
            <input
              id="vocab-input"
              type="text"
              value={vocabInput}
              onChange={(e) => setVocabInput(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  addVocabTerm();
                }
              }}
              placeholder="Comma-separated terms (e.g., Flowing Pen, Tauri, SRMU)"
              className="min-w-0 flex-1 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 text-xs text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none"
            />
            <button
              type="button"
              onClick={addVocabTerm}
              className="rounded-lg border border-zinc-700 bg-zinc-800 px-3 py-1.5 text-xs font-medium text-zinc-100 hover:bg-zinc-700"
            >
              Add
            </button>
          </div>

          {draft.custom_vocabulary.length > 0 ? (
            <ul className="flex flex-wrap gap-1.5 pt-1">
              {draft.custom_vocabulary.map((term) => (
                <li
                  key={term}
                  className="inline-flex items-center gap-1.5 rounded-full border border-zinc-700 bg-zinc-950 px-2.5 py-0.5 text-xs text-zinc-200"
                >
                  <span>{term}</span>
                  <button
                    type="button"
                    onClick={() => removeVocabTerm(term)}
                    aria-label={`Remove ${term}`}
                    className="text-zinc-400 hover:text-rose-300"
                  >
                    &times;
                  </button>
                </li>
              ))}
            </ul>
          ) : (
            <p className="text-[11px] text-zinc-500">No custom terms added.</p>
          )}
        </div>

        <div className="space-y-2 border-t border-zinc-800/80 pt-3">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div>
              <h3 id="section-snippets" className="scroll-mt-14 text-xs font-medium text-zinc-300">Voice Snippets</h3>
              <p className="text-[11px] text-zinc-500">
                Exact spoken trigger expands automatically after dictation (case-insensitive).
              </p>
            </div>
            <div className="flex shrink-0 items-center gap-1.5">
              <button
                type="button"
                disabled={!tauriAvailable}
                onClick={() => {
                  setSnippetImportErr(null);
                  void exportSnippetsJson()
                    .then((count) => {
                      setSnippetsExportCount(count);
                      setSnippetImportMsg(`Exported ${count} snippet(s) to clipboard.`);
                      window.setTimeout(() => setSnippetsExportCount(null), 1800);
                    })
                    .catch((err) => setSnippetImportErr(formatIpcError(err)));
                }}
                className="rounded border border-zinc-700 bg-zinc-900 px-2 py-1 text-[11px] font-medium text-zinc-200 hover:bg-zinc-800 disabled:opacity-45"
              >
                {snippetsExportCount !== null
                  ? `Copied ${snippetsExportCount} ✓`
                  : "Export Snippets"}
              </button>
              <button
                type="button"
                disabled={!tauriAvailable}
                onClick={() => {
                  setShowSnippetImport((prev) => !prev);
                  setSnippetImportErr(null);
                }}
                className="rounded border border-zinc-700 bg-zinc-900 px-2 py-1 text-[11px] font-medium text-zinc-200 hover:bg-zinc-800 disabled:opacity-45"
              >
                {showSnippetImport ? "Close Import" : "Import Snippets"}
              </button>
            </div>
          </div>
          {showSnippetImport && (
            <div className="space-y-1.5 rounded-lg border border-zinc-800 bg-zinc-950/70 p-2.5">
              <textarea
                rows={4}
                value={snippetImportJson}
                onChange={(e) => setSnippetImportJson(e.target.value)}
                placeholder='Paste JSON array (e.g. [{"trigger":"sig","replacement":"Cheers","app_filter":"slack"}])'
                className="w-full rounded border border-zinc-700 bg-zinc-950 p-2 font-mono text-[11px] text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none"
              />
              <div className="flex justify-end">
                <button
                  type="button"
                  disabled={!tauriAvailable || !snippetImportJson.trim()}
                  onClick={() => {
                    setSnippetImportErr(null);
                    setSnippetImportMsg(null);
                    void importSnippetsJson(snippetImportJson)
                      .then((added) =>
                        getConfig().then((nextCfg) => {
                          setDraft((prev) => ({
                            ...prev,
                            voice_snippets: nextCfg.voice_snippets ?? [],
                          }));
                          setSnippetImportJson("");
                          setShowSnippetImport(false);
                          setSnippetImportMsg(`Imported ${added} new snippet(s).`);
                        }),
                      )
                      .catch((err) => setSnippetImportErr(formatIpcError(err)));
                  }}
                  className="rounded border border-emerald-600/70 bg-emerald-950/60 px-3 py-1 text-[11px] font-medium text-emerald-200 hover:bg-emerald-900/60 disabled:opacity-45"
                >
                  Apply
                </button>
              </div>
            </div>
          )}
          {snippetImportMsg && (
            <p className="text-[11px] text-emerald-300">{snippetImportMsg}</p>
          )}
          {snippetImportErr && (
            <p className="text-[11px] text-rose-300">{snippetImportErr}</p>
          )}
          <div className="grid gap-2 sm:grid-cols-[0.9fr_1.2fr_0.9fr_auto]">
            <input
              type="text"
              value={snippetTrigger}
              onChange={(e) => setSnippetTrigger(e.target.value)}
              placeholder="Trigger (e.g., my email)"
              className="min-w-0 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 text-xs text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none"
            />
            <input
              type="text"
              value={snippetReplacement}
              onChange={(e) => setSnippetReplacement(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  addSnippet();
                }
              }}
              placeholder="Replacement text"
              className="min-w-0 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 text-xs text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none"
            />
            <input
              type="text"
              value={snippetAppFilter}
              onChange={(e) => setSnippetAppFilter(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  addSnippet();
                }
              }}
              placeholder="App filter (e.g. code.exe or Slack)"
              className="min-w-0 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 font-mono text-xs text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none"
            />
            <button
              type="button"
              onClick={addSnippet}
              className="rounded-lg border border-zinc-700 bg-zinc-800 px-3 py-1.5 text-xs font-medium text-zinc-100 hover:bg-zinc-700"
            >
              Add
            </button>
          </div>

          {(() => {
            const seen = new Set<string>();
            const dupWarnings: string[] = [];
            for (const s of draft.voice_snippets) {
              const t = s.trigger.trim();
              if (!t) continue;
              const f = (s.app_filter ?? "").trim();
              const k = `${t.toLowerCase()}::${f.toLowerCase()}`;
              if (seen.has(k)) {
                dupWarnings.push(
                  f
                    ? `Duplicate snippet '${t}' for app '${f}'.`
                    : `Duplicate global snippet '${t}'.`,
                );
              } else {
                seen.add(k);
              }
            }
            if (dupWarnings.length === 0) return null;
            return (
              <div className="space-y-1 rounded-lg border border-amber-700/60 bg-amber-950/35 px-3 py-1.5 text-[11px] text-amber-200">
                {dupWarnings.map((w, idx) => (
                  <p key={idx}>{w}</p>
                ))}
              </div>
            );
          })()}

          {draft.voice_snippets.length > 0 ? (
            <ul className="space-y-1.5 pt-1">
              {draft.voice_snippets
                .filter((snippet) => {
                  const q = dictFilter.trim().toLowerCase();
                  if (!q) return true;
                  return (
                    snippet.trigger.toLowerCase().includes(q) ||
                    snippet.replacement.toLowerCase().includes(q) ||
                    (snippet.app_filter ?? "").toLowerCase().includes(q)
                  );
                })
                .map((snippet) => (
                <li
                  key={`${snippet.trigger}::${snippet.app_filter ?? ""}`}
                  className="flex items-center justify-between gap-2 rounded-lg border border-zinc-800 bg-zinc-950/80 px-3 py-1.5 text-xs text-zinc-200"
                >
                  <div className="min-w-0 truncate">
                    <span className="font-mono text-zinc-300">{snippet.trigger}</span>
                    {snippet.app_filter?.trim() && (
                      <span className="ml-1.5 rounded border border-sky-700/60 bg-sky-950/50 px-1.5 py-0.5 font-mono text-[10px] text-sky-200">
                        {snippet.app_filter.trim()}
                      </span>
                    )}
                    <span className="mx-2 text-zinc-500">&rarr;</span>
                    <span className="text-zinc-100">{snippet.replacement}</span>
                  </div>
                  <div className="flex shrink-0 items-center gap-2">
                    <button
                      type="button"
                      disabled={!tauriAvailable}
                      onClick={() => {
                        const key = `${snippet.trigger}::${snippet.app_filter ?? ""}`;
                        void copyTextToClipboard(snippet.replacement)
                          .then(() => {
                            setCopiedSnippetKey(key);
                            window.setTimeout(() => {
                              setCopiedSnippetKey((cur) => (cur === key ? null : cur));
                            }, 1500);
                          })
                          .catch(() => {});
                      }}
                      aria-label={`Copy snippet ${snippet.trigger}`}
                      className="text-zinc-400 hover:text-emerald-300 disabled:opacity-45"
                    >
                      {copiedSnippetKey === `${snippet.trigger}::${snippet.app_filter ?? ""}`
                        ? "Copied ✓"
                        : "Copy"}
                    </button>
                    <button
                      type="button"
                      onClick={() => removeSnippet(snippet.trigger, snippet.app_filter ?? "")}
                      aria-label={`Remove snippet ${snippet.trigger}`}
                      className="text-zinc-400 hover:text-rose-300"
                    >
                      Remove
                    </button>
                  </div>
                </li>
              ))}
            </ul>
          ) : (
            <p className="text-[11px] text-zinc-500">No voice snippets configured.</p>
          )}
        </div>

        <div className="space-y-2 border-t border-zinc-800/80 pt-3">
          <div>
            <h3 className="text-xs font-medium text-zinc-300">Instant Voice Macros</h3>
            <p className="text-[11px] text-zinc-500">
              Matched against the raw transcript before any LLM call for zero-latency paste.
            </p>
          </div>
          <div className="grid gap-2 sm:grid-cols-[1fr_1.4fr_auto]">
            <input
              type="text"
              value={macroTrigger}
              onChange={(e) => setMacroTrigger(e.target.value)}
              placeholder="Trigger (e.g., my github)"
              className="min-w-0 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 text-xs text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none"
            />
            <input
              type="text"
              value={macroExpansion}
              onChange={(e) => setMacroExpansion(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  addMacro();
                }
              }}
              placeholder="Expansion (e.g., https://github.com/mahitss)"
              className="min-w-0 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 text-xs text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none"
            />
            <button
              type="button"
              onClick={addMacro}
              className="rounded-lg border border-zinc-700 bg-zinc-800 px-3 py-1.5 text-xs font-medium text-zinc-100 hover:bg-zinc-700"
            >
              Add Macro
            </button>
          </div>

          {draft.voice_macros.length > 0 ? (
            <ul className="space-y-1.5 pt-1">
              {draft.voice_macros.map((macro) => (
                <li
                  key={macro.trigger}
                  className="flex items-center justify-between gap-2 rounded-lg border border-zinc-800 bg-zinc-950/80 px-3 py-1.5 text-xs text-zinc-200"
                >
                  <div className="min-w-0 truncate">
                    <span className="font-mono text-zinc-300">{macro.trigger}</span>
                    <span className="mx-2 text-zinc-500">&rarr;</span>
                    <span className="text-zinc-100">{macro.expansion}</span>
                  </div>
                  <button
                    type="button"
                    onClick={() => removeMacro(macro.trigger)}
                    aria-label={`Remove macro ${macro.trigger}`}
                    className="shrink-0 text-zinc-400 hover:text-rose-300"
                  >
                    Remove
                  </button>
                </li>
              ))}
            </ul>
          ) : (
            <p className="text-[11px] text-zinc-500">No voice macros configured.</p>
          )}
        </div>

        <div className="space-y-2 border-t border-zinc-800/80 pt-3">
          <div>
            <h3 className="text-xs font-medium text-zinc-300">Per-App Formatting Rules</h3>
            <p className="text-[11px] text-zinc-500">
              Match by foreground executable (e.g., <code className="font-mono">Code.exe</code>,{" "}
              <code className="font-mono">Discord.exe</code>). Saved in non-secret backups.
            </p>
          </div>
          <div className="grid gap-2 sm:grid-cols-[1fr_1.4fr_auto]">
            <input
              type="text"
              value={ruleExe}
              onChange={(e) => setRuleExe(e.target.value)}
              placeholder="Executable (e.g., Code.exe)"
              className="min-w-0 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 font-mono text-xs text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none"
            />
            <input
              type="text"
              value={ruleStyleHint}
              onChange={(e) => setRuleStyleHint(e.target.value)}
              placeholder="Optional style hint"
              className="min-w-0 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 text-xs text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none"
            />
            <button
              type="button"
              onClick={addAppRule}
              className="rounded-lg border border-zinc-700 bg-zinc-800 px-3 py-1.5 text-xs font-medium text-zinc-100 hover:bg-zinc-700"
            >
              Add Rule
            </button>
          </div>
          <div className="flex flex-wrap items-center gap-4 text-[11px] text-zinc-300">
            <label className="inline-flex items-center gap-1.5">
              <input
                type="checkbox"
                checked={ruleNoPeriod}
                onChange={(e) => setRuleNoPeriod(e.target.checked)}
                className="accent-emerald-500"
              />
              No trailing period
            </label>
            <label className="inline-flex items-center gap-1.5">
              <input
                type="checkbox"
                checked={ruleLowercase}
                onChange={(e) => setRuleLowercase(e.target.checked)}
                className="accent-emerald-500"
              />
              Force lowercase
            </label>
            <label className="inline-flex items-center gap-1.5">
              <input
                type="checkbox"
                checked={ruleSkipLlm}
                onChange={(e) => setRuleSkipLlm(e.target.checked)}
                className="accent-emerald-500"
              />
              Skip LLM cleanup
            </label>
            <label className="inline-flex items-center gap-1.5">
              <span>Paste Mode:</span>
              <select
                value={rulePasteMode}
                onChange={(e) => setRulePasteMode(e.target.value as PasteMode)}
                className="rounded border border-zinc-700 bg-zinc-950 px-2 py-0.5 text-[11px] text-zinc-100 focus:border-zinc-400 focus:outline-none"
              >
                <option value="ctrl_v">Ctrl+V</option>
                <option value="shift_insert">Shift+Insert (Terminal)</option>
                <option value="copy_only">Copy Only</option>
              </select>
            </label>
          </div>

          {draft.app_rules.length > 0 ? (
            <ul className="space-y-1.5 pt-1">
              {draft.app_rules.map((rule) => (
                <li
                  key={rule.exe_name}
                  className="space-y-1.5 rounded-lg border border-zinc-800 bg-zinc-950/80 px-3 py-2 text-xs text-zinc-200"
                >
                  <div className="flex items-center justify-between gap-2">
                    <span className="font-mono font-medium text-zinc-100">
                      {rule.exe_name}
                    </span>
                    <button
                      type="button"
                      onClick={() => removeAppRule(rule.exe_name)}
                      className="text-zinc-400 hover:text-rose-300"
                    >
                      Remove
                    </button>
                  </div>
                  <div className="flex flex-wrap items-center gap-3 text-[11px] text-zinc-400">
                    <label className="inline-flex items-center gap-1">
                      <input
                        type="checkbox"
                        checked={rule.no_trailing_period}
                        onChange={() =>
                          toggleAppRuleFlag(rule.exe_name, "no_trailing_period")
                        }
                        className="accent-emerald-500"
                      />
                      No trailing period
                    </label>
                    <label className="inline-flex items-center gap-1">
                      <input
                        type="checkbox"
                        checked={rule.force_lowercase}
                        onChange={() =>
                          toggleAppRuleFlag(rule.exe_name, "force_lowercase")
                        }
                        className="accent-emerald-500"
                      />
                      Lowercase
                    </label>
                    <label className="inline-flex items-center gap-1">
                      <input
                        type="checkbox"
                        checked={rule.skip_llm_cleanup}
                        onChange={() =>
                          toggleAppRuleFlag(rule.exe_name, "skip_llm_cleanup")
                        }
                        className="accent-emerald-500"
                      />
                      Skip LLM
                    </label>
                    <label className="inline-flex items-center gap-1">
                      <span>Paste:</span>
                      <select
                        value={rule.paste_mode ?? "ctrl_v"}
                        onChange={(e) =>
                          updateAppRulePasteMode(
                            rule.exe_name,
                            e.target.value as PasteMode,
                          )
                        }
                        className="rounded border border-zinc-700 bg-zinc-900 px-1.5 py-0.5 text-[10px] text-zinc-200 focus:border-zinc-400 focus:outline-none"
                      >
                        <option value="ctrl_v">Ctrl+V</option>
                        <option value="shift_insert">Shift+Insert</option>
                        <option value="copy_only">Copy Only</option>
                      </select>
                    </label>
                  </div>
                  {rule.style_hint && (
                    <p className="text-[11px] text-zinc-500">
                      Hint: {rule.style_hint}
                    </p>
                  )}
                </li>
              ))}
            </ul>
          ) : (
            <p className="text-[11px] text-zinc-500">No per-app rules configured.</p>
          )}
        </div>

        <div className="space-y-2 border-t border-zinc-800/80 pt-3">
          <div>
            <h3 className="text-xs font-medium text-zinc-300">Project Dictionaries</h3>
            <p className="text-[11px] text-zinc-500">
              Named profiles merged with your global dictionary. Auto-matches foreground
              window title substring first, or falls back to the active profile (also
              switchable from the system tray).
            </p>
          </div>
          <div className="grid gap-2 sm:grid-cols-2">
            <input
              type="text"
              value={projDictName}
              onChange={(e) => setProjDictName(e.target.value)}
              placeholder="Profile name (e.g., Veil402)"
              className="min-w-0 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 text-xs text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none"
            />
            <input
              type="text"
              value={projDictMatch}
              onChange={(e) => setProjDictMatch(e.target.value)}
              placeholder="Window title match (optional, e.g., Flowing_Pen)"
              className="min-w-0 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 font-mono text-xs text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none"
            />
          </div>
          <div className="flex gap-2">
            <input
              type="text"
              value={projDictTerms}
              onChange={(e) => setProjDictTerms(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  addProjectDictionary();
                }
              }}
              placeholder="Comma-separated terms (e.g., x402, Facilitator, feat/)"
              className="min-w-0 flex-1 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 text-xs text-zinc-100 placeholder:text-zinc-500 focus:border-zinc-400 focus:outline-none"
            />
            <button
              type="button"
              onClick={addProjectDictionary}
              className="rounded-lg border border-zinc-700 bg-zinc-800 px-3 py-1.5 text-xs font-medium text-zinc-100 hover:bg-zinc-700"
            >
              Add Profile
            </button>
          </div>

          {draft.project_dictionaries.length > 0 ? (
            <ul className="space-y-1.5 pt-1">
              {draft.project_dictionaries.map((dict) => {
                const isActive =
                  draft.active_project_dictionary?.toLowerCase() ===
                  dict.name.toLowerCase();
                return (
                  <li
                    key={dict.name}
                    className={`space-y-1 rounded-lg border px-3 py-2 text-xs ${
                      isActive
                        ? "border-emerald-500/50 bg-emerald-950/20 text-zinc-100"
                        : "border-zinc-800 bg-zinc-950/80 text-zinc-200"
                    }`}
                  >
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <div className="min-w-0">
                        <span className="font-medium text-zinc-100">
                          {dict.name}
                        </span>
                        {dict.window_title_match && (
                          <span className="ml-2 rounded border border-zinc-700 bg-zinc-900 px-1.5 py-0.5 font-mono text-[10px] text-zinc-400">
                            title: {dict.window_title_match}
                          </span>
                        )}
                      </div>
                      <div className="flex items-center gap-2 text-[11px]">
                        <button
                          type="button"
                          onClick={() =>
                            setActiveProjectDict(isActive ? null : dict.name)
                          }
                          className={`rounded border px-2 py-0.5 ${
                            isActive
                              ? "border-emerald-500/50 bg-emerald-900/40 text-emerald-200"
                              : "border-zinc-700 bg-zinc-900 text-zinc-300 hover:bg-zinc-800"
                          }`}
                        >
                          {isActive ? "Active" : "Set Active"}
                        </button>
                        <button
                          type="button"
                          onClick={() => removeProjectDictionary(dict.name)}
                          className="text-zinc-400 hover:text-rose-300"
                        >
                          Remove
                        </button>
                      </div>
                    </div>
                    {dict.terms.length > 0 && (
                      <p className="text-[11px] text-zinc-400">
                        {dict.terms.join(", ")}
                      </p>
                    )}
                  </li>
                );
              })}
            </ul>
          ) : (
            <p className="text-[11px] text-zinc-500">
              No project dictionaries configured.
            </p>
          )}
        </div>
      </section>
      )}

      {formError && (
        <p className="rounded-lg border border-rose-500/40 bg-rose-950/50 px-3 py-2 text-xs text-rose-200">
          {formError}
        </p>
      )}

      <div className="flex items-center justify-between gap-3">
        <button
          type="button"
          onClick={() =>
            document
              .getElementById("settings-jump-header")
              ?.scrollIntoView({ behavior: "smooth", block: "start" })
          }
          className="text-[11px] text-zinc-500 transition hover:text-zinc-200"
        >
          ↑ Back to top
        </button>
        <button
          type="submit"
          disabled={!tauriAvailable || savingConfig}
          className="rounded-lg border border-zinc-200 bg-zinc-100 px-4 py-2 text-xs font-semibold text-zinc-950 transition hover:bg-white disabled:cursor-not-allowed disabled:opacity-45"
        >
          {savingConfig ? "Saving..." : "Save Settings"}
        </button>
      </div>
    </form>
  );
}
