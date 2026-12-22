import { useEffect, useRef, useState } from "react";
import {
  listInputDevices,
  onAudioLevel,
  type ApiKeySlot,
  type AppConfig,
} from "../lib/tauri";

interface OnboardingWizardProps {
  config: AppConfig;
  keyStatus: Record<ApiKeySlot, boolean | null>;
  tauriAvailable: boolean;
  keyBusy: Record<ApiKeySlot, boolean>;
  onSaveKey: (slot: ApiKeySlot, key: string) => Promise<boolean>;
  onSaveConfig: (next: AppConfig) => Promise<void>;
  onFinishAndHide: () => Promise<void>;
  onClose: () => void;
}

export function OnboardingWizard({
  config,
  keyStatus,
  tauriAvailable,
  keyBusy,
  onSaveKey,
  onSaveConfig,
  onFinishAndHide,
  onClose,
}: OnboardingWizardProps) {
  const [step, setStep] = useState<1 | 2 | 3>(1);
  const [inputDevices, setInputDevices] = useState<string[]>([]);
  const [selectedMic, setSelectedMic] = useState<string | null>(
    config.input_device_name ?? null,
  );
  const [micLevel, setMicLevel] = useState(0);
  const [scratchpad, setScratchpad] = useState("");
  const [localMsg, setLocalMsg] = useState<string | null>(null);
  const sttRef = useRef<HTMLInputElement | null>(null);
  const llmRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    if (!tauriAvailable || step !== 2) return;
    let disposed = false;
    let unlisten: (() => void) | null = null;

    void listInputDevices()
      .then((devices) => {
        if (!disposed) setInputDevices(devices);
      })
      .catch(() => {});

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
  }, [tauriAvailable, step]);

  async function saveKeyInput(slot: ApiKeySlot, ref: React.RefObject<HTMLInputElement | null>) {
    const raw = ref.current?.value.trim() ?? "";
    if (!raw) {
      setLocalMsg("Enter an API key before saving.");
      return;
    }
    const ok = await onSaveKey(slot, raw);
    if (ref.current) {
      ref.current.value = "";
    }
    setLocalMsg(
      ok
        ? `Saved ${slot === "stt_api_key" ? "STT" : "LLM"} key to Windows Credential Manager.`
        : "Failed to save key.",
    );
  }

  async function handleSaveMicAndContinue() {
    if (selectedMic !== config.input_device_name) {
      await onSaveConfig({ ...config, input_device_name: selectedMic });
    }
    setLocalMsg(null);
    setStep(3);
  }

  const micLabel =
    micLevel <= 0.01
      ? `Press ${config.hotkey} to test your mic`
      : micLevel < 0.16
        ? "Too quiet"
        : "Good level";

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-label="Flowing Pen Setup Wizard"
      className="fixed inset-0 z-50 flex items-center justify-center bg-zinc-950/85 p-4 backdrop-blur-sm"
    >
      <div className="w-full max-w-lg rounded-2xl border border-zinc-800 bg-zinc-900 p-6 shadow-2xl space-y-5">
        <div className="flex items-start justify-between gap-3 border-b border-zinc-800 pb-3">
          <div>
            <h2 className="text-base font-semibold text-zinc-50">
              Welcome to Flowing Pen
            </h2>
            <p className="text-xs text-zinc-400">
              Step {step} of 3 &mdash;{" "}
              {step === 1
                ? "API Keys"
                : step === 2
                  ? "Microphone Test"
                  : "Try It Now"}
            </p>
          </div>
          <button
            type="button"
            onClick={onClose}
            className="rounded-lg border border-zinc-700 px-2.5 py-1 text-[11px] text-zinc-400 hover:bg-zinc-800 hover:text-zinc-100"
          >
            Skip
          </button>
        </div>

        <div className="flex gap-1.5" aria-hidden="true">
          {[1, 2, 3].map((n) => (
            <div
              key={n}
              className={`h-1 flex-1 rounded-full ${
                n <= step ? "bg-emerald-500" : "bg-zinc-800"
              }`}
            />
          ))}
        </div>

        {step === 1 && (
          <div className="space-y-4">
            <p className="text-xs leading-5 text-zinc-300">
              Keys are stored strictly inside Windows Credential Manager &mdash;
              never written to <code className="font-mono text-zinc-200">config.json</code>.
            </p>

            <div className="space-y-1.5">
              <div className="flex items-center justify-between text-xs">
                <label htmlFor="wiz-stt-key" className="font-medium text-zinc-200">
                  Groq / STT API Key (required)
                </label>
                <span className={keyStatus.stt_api_key ? "text-emerald-300" : "text-zinc-500"}>
                  {keyStatus.stt_api_key ? "Configured" : "Not set"}
                </span>
              </div>
              <div className="flex gap-2">
                <input
                  id="wiz-stt-key"
                  ref={sttRef}
                  type="password"
                  autoComplete="off"
                  spellCheck={false}
                  placeholder="gsk_..."
                  className="min-w-0 flex-1 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 font-mono text-xs text-zinc-100 focus:border-zinc-400 focus:outline-none"
                />
                <button
                  type="button"
                  disabled={!tauriAvailable || keyBusy.stt_api_key}
                  onClick={() => void saveKeyInput("stt_api_key", sttRef)}
                  className="rounded-lg border border-zinc-600 bg-zinc-800 px-3 py-1.5 text-xs font-medium text-zinc-100 hover:bg-zinc-700 disabled:opacity-45"
                >
                  Save
                </button>
              </div>
            </div>

            <div className="space-y-1.5">
              <div className="flex items-center justify-between text-xs">
                <label htmlFor="wiz-llm-key" className="font-medium text-zinc-200">
                  LLM API Key (optional)
                </label>
                <span className={keyStatus.llm_api_key ? "text-emerald-300" : "text-zinc-500"}>
                  {keyStatus.llm_api_key ? "Configured" : "Optional"}
                </span>
              </div>
              <div className="flex gap-2">
                <input
                  id="wiz-llm-key"
                  ref={llmRef}
                  type="password"
                  autoComplete="off"
                  spellCheck={false}
                  placeholder="Same Groq key or OpenAI-compatible key"
                  className="min-w-0 flex-1 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 font-mono text-xs text-zinc-100 focus:border-zinc-400 focus:outline-none"
                />
                <button
                  type="button"
                  disabled={!tauriAvailable || keyBusy.llm_api_key}
                  onClick={() => void saveKeyInput("llm_api_key", llmRef)}
                  className="rounded-lg border border-zinc-600 bg-zinc-800 px-3 py-1.5 text-xs font-medium text-zinc-100 hover:bg-zinc-700 disabled:opacity-45"
                >
                  Save
                </button>
              </div>
            </div>
          </div>
        )}

        {step === 2 && (
          <div className="space-y-4">
            <div className="space-y-1.5">
              <label htmlFor="wiz-mic" className="text-xs font-medium text-zinc-200">
                Choose Microphone
              </label>
              <select
                id="wiz-mic"
                value={selectedMic ?? ""}
                onChange={(e) =>
                  setSelectedMic(e.target.value ? e.target.value : null)
                }
                className="w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 text-xs text-zinc-100 focus:border-zinc-400 focus:outline-none"
              >
                <option value="">System Default</option>
                {inputDevices.map((name) => (
                  <option key={name} value={name}>
                    {name}
                  </option>
                ))}
              </select>
            </div>

            <div className="space-y-1.5 rounded-lg border border-zinc-800 bg-zinc-950/70 p-3">
              <div className="flex items-center justify-between text-xs">
                <span className="font-medium text-zinc-300">Live Mic Level</span>
                <span
                  className={
                    micLevel >= 0.16
                      ? "text-emerald-300"
                      : micLevel > 0.01
                        ? "text-amber-300"
                        : "text-zinc-500"
                  }
                >
                  {micLabel}
                </span>
              </div>
              <div className="h-2.5 w-full overflow-hidden rounded-full border border-zinc-800 bg-zinc-900">
                <div
                  style={{ width: `${Math.round(micLevel * 100)}%` }}
                  className={`h-full transition-[width] duration-75 ${
                    micLevel >= 0.16 ? "bg-emerald-500" : "bg-amber-400"
                  }`}
                />
              </div>
            </div>
          </div>
        )}

        {step === 3 && (
          <div className="space-y-3">
            <p className="text-xs leading-5 text-zinc-300">
              Click inside the scratchpad below, press{" "}
              <kbd className="rounded border border-zinc-700 bg-zinc-950 px-1.5 py-0.5 font-mono text-[11px] text-zinc-100">
                {config.hotkey}
              </kbd>
              , speak a short sentence, and press{" "}
              <kbd className="rounded border border-zinc-700 bg-zinc-950 px-1.5 py-0.5 font-mono text-[11px] text-zinc-100">
                {config.hotkey}
              </kbd>{" "}
              again (or release in Hold mode) to watch it paste.
            </p>
            <textarea
              rows={4}
              value={scratchpad}
              onChange={(e) => setScratchpad(e.target.value)}
              placeholder="Click here and dictate your first sentence..."
              className="w-full rounded-lg border border-zinc-700 bg-zinc-950 p-3 text-xs leading-5 text-zinc-100 placeholder:text-zinc-500 focus:border-emerald-500/60 focus:outline-none"
            />
          </div>
        )}

        {localMsg && (
          <p className="rounded-lg border border-emerald-500/30 bg-emerald-950/40 px-3 py-1.5 text-[11px] text-emerald-200">
            {localMsg}
          </p>
        )}

        <div className="flex items-center justify-between gap-2 border-t border-zinc-800 pt-3">
          <button
            type="button"
            disabled={step === 1}
            onClick={() => {
              setLocalMsg(null);
              setStep((prev) => (prev === 3 ? 2 : 1));
            }}
            className="rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-1.5 text-xs font-medium text-zinc-300 hover:bg-zinc-800 disabled:opacity-40"
          >
            Back
          </button>

          {step === 1 && (
            <button
              type="button"
              onClick={() => {
                setLocalMsg(null);
                setStep(2);
              }}
              className="rounded-lg border border-zinc-200 bg-zinc-100 px-4 py-1.5 text-xs font-semibold text-zinc-950 hover:bg-white"
            >
              Next: Mic Test
            </button>
          )}

          {step === 2 && (
            <button
              type="button"
              onClick={() => void handleSaveMicAndContinue()}
              className="rounded-lg border border-zinc-200 bg-zinc-100 px-4 py-1.5 text-xs font-semibold text-zinc-950 hover:bg-white"
            >
              Next: Try It Now
            </button>
          )}

          {step === 3 && (
            <button
              type="button"
              onClick={() => void onFinishAndHide()}
              className="rounded-lg border border-emerald-400/60 bg-emerald-500 px-4 py-1.5 text-xs font-semibold text-zinc-950 hover:bg-emerald-400"
            >
              Finish &amp; Minimize to Tray
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
