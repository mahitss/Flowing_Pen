import { useEffect, useRef, useState, type PointerEvent as ReactPointerEvent } from "react";
import {
  DEFAULT_CONFIG,
  getConfig,
  getDictateToScratchpad,
  getDockPosition,
  getHotkeysPaused,
  getPipelineState,
  isTauriRuntime,
  moveDockWindow,
  onAudioLevel,
  onConfigUpdated,
  onHotkeysPausedChanged,
  onPipelineStateChanged,
  onPipelineSuccess,
  onScratchpadModeChanged,
  openSettings,
  setDockPosition,
  showDockContextMenu,
  toggleDictationFromUi,
  type PipelineState,
} from "../lib/tauri";

const BAR_WEIGHTS = [0.55, 1.0, 0.85, 0.6];
const PROCESSING_BAR_HEIGHTS = [5, 8, 7, 5];
const DRAG_THRESHOLD_PX = 4;

interface DragSession {
  pointerId: number;
  startScreenX: number;
  startScreenY: number;
  startWinX: number | null;
  startWinY: number | null;
  lastX: number | null;
  lastY: number | null;
  dragging: boolean;
  rafId: number | null;
}

function MicIcon() {
  return (
    <svg
      viewBox="0 0 16 16"
      fill="none"
      className="h-[11px] w-[11px]"
      aria-hidden="true"
    >
      <rect
        x="5.5"
        y="1.75"
        width="5"
        height="8.25"
        rx="2.5"
        fill="currentColor"
      />
      <path
        d="M3.5 7.5a4.5 4.5 0 0 0 9 0M8 12v2.25M5.75 14.25h4.5"
        stroke="currentColor"
        strokeWidth="1.35"
        strokeLinecap="round"
      />
    </svg>
  );
}

export function DockPill() {
  const [state, setState] = useState<PipelineState>("Idle");
  const [level, setLevel] = useState(0);
  const [copiedFallback, setCopiedFallback] = useState(false);
  const [hotkey, setHotkey] = useState(DEFAULT_CONFIG.hotkey);
  const [idleOpacity, setIdleOpacity] = useState(DEFAULT_CONFIG.dock_idle_opacity);
  const [hotkeysPaused, setHotkeysPaused] = useState(false);
  const [scratchpadMode, setScratchpadMode] = useState(false);
  const [isHovered, setIsHovered] = useState(false);
  const [isDragging, setIsDragging] = useState(false);

  const dragRef = useRef<DragSession | null>(null);
  const suppressClickRef = useRef(false);

  useEffect(() => {
    if (!isTauriRuntime()) return;
    let disposed = false;
    let unlistenState: (() => void) | null = null;
    let unlistenLevel: (() => void) | null = null;
    let unlistenSuccess: (() => void) | null = null;
    let unlistenConfig: (() => void) | null = null;
    let unlistenPaused: (() => void) | null = null;
    let unlistenScratchpadMode: (() => void) | null = null;
    let copiedTimer: number | null = null;

    void getHotkeysPaused()
      .then((paused) => {
        if (!disposed) setHotkeysPaused(paused);
      })
      .catch(() => {});

    void onHotkeysPausedChanged((paused) => {
      if (!disposed) setHotkeysPaused(paused);
    })
      .then((fn) => {
        if (disposed) {
          fn();
        } else {
          unlistenPaused = fn;
        }
      })
      .catch(() => {});

    void getDictateToScratchpad()
      .then((enabled) => {
        if (!disposed) setScratchpadMode(enabled);
      })
      .catch(() => {});

    void onScratchpadModeChanged((enabled) => {
      if (!disposed) setScratchpadMode(enabled);
    })
      .then((fn) => {
        if (disposed) {
          fn();
        } else {
          unlistenScratchpadMode = fn;
        }
      })
      .catch(() => {});

    void getPipelineState()
      .then((current) => {
        if (!disposed) setState(current);
      })
      .catch(() => {});

    void getConfig()
      .then((cfg) => {
        if (!disposed) {
          if (cfg.hotkey?.trim()) setHotkey(cfg.hotkey.trim());
          if (Number.isFinite(cfg.dock_idle_opacity)) {
            setIdleOpacity(Math.min(100, Math.max(30, cfg.dock_idle_opacity)));
          }
        }
      })
      .catch(() => {});

    void onConfigUpdated((cfg) => {
      if (!disposed) {
        if (cfg.hotkey?.trim()) setHotkey(cfg.hotkey.trim());
        if (Number.isFinite(cfg.dock_idle_opacity)) {
          setIdleOpacity(Math.min(100, Math.max(30, cfg.dock_idle_opacity)));
        }
      }
    })
      .then((fn) => {
        if (disposed) {
          fn();
        } else {
          unlistenConfig = fn;
        }
      })
      .catch(() => {});

    void onPipelineStateChanged((next) => {
      if (disposed) return;
      setState(next);
      if (next !== "Recording") {
        setLevel(0);
      }
    })
      .then((fn) => {
        if (disposed) {
          fn();
        } else {
          unlistenState = fn;
        }
      })
      .catch(() => {});

    void onAudioLevel((nextLevel) => {
      if (!disposed) setLevel(nextLevel);
    })
      .then((fn) => {
        if (disposed) {
          fn();
        } else {
          unlistenLevel = fn;
        }
      })
      .catch(() => {});

    void onPipelineSuccess((label) => {
      if (disposed) return;
      if (label === "copied_fallback") {
        setCopiedFallback(true);
        if (copiedTimer !== null) {
          window.clearTimeout(copiedTimer);
        }
        copiedTimer = window.setTimeout(() => {
          if (!disposed) setCopiedFallback(false);
        }, 1800);
      }
    })
      .then((fn) => {
        if (disposed) {
          fn();
        } else {
          unlistenSuccess = fn;
        }
      })
      .catch(() => {});

    return () => {
      disposed = true;
      if (copiedTimer !== null) window.clearTimeout(copiedTimer);
      if (dragRef.current?.rafId != null) {
        window.cancelAnimationFrame(dragRef.current.rafId);
      }
      unlistenState?.();
      unlistenLevel?.();
      unlistenSuccess?.();
      unlistenConfig?.();
      unlistenPaused?.();
      unlistenScratchpadMode?.();
    };
  }, []);

  const isRecording = state === "Recording";
  const isProcessing = state === "Processing";
  const isIdle = state === "Idle";
  const pillOpacity =
    isIdle && !isHovered && !isDragging && !copiedFallback
      ? idleOpacity / 100
      : 1;

  const tooltip = copiedFallback
    ? "Copied to clipboard (paste fallback)"
    : isRecording
      ? `Stop recording (${hotkey})`
      : isProcessing
        ? "Processing dictation"
        : hotkeysPaused
          ? "Hotkeys paused — click to dictate or resume"
          : scratchpadMode
            ? "Scratchpad mode — dictations append to Scratchpad"
            : `Dictate ${hotkey}`;

  const handleToggle = () => {
    if (suppressClickRef.current) {
      suppressClickRef.current = false;
      return;
    }
    if (isTauriRuntime()) void toggleDictationFromUi();
  };

  const handleOpenSettings = () => {
    if (isTauriRuntime()) void openSettings();
  };

  const handlePointerDown = (e: ReactPointerEvent<HTMLDivElement>) => {
    if (e.button !== 0 || !isTauriRuntime()) return;
    suppressClickRef.current = false;
    const session: DragSession = {
      pointerId: e.pointerId,
      startScreenX: e.screenX,
      startScreenY: e.screenY,
      startWinX: null,
      startWinY: null,
      lastX: null,
      lastY: null,
      dragging: false,
      rafId: null,
    };
    dragRef.current = session;
    try {
      e.currentTarget.setPointerCapture(e.pointerId);
    } catch {
      // ignore if capture unavailable
    }
    void getDockPosition()
      .then((pos) => {
        if (dragRef.current === session && pos) {
          session.startWinX = pos[0];
          session.startWinY = pos[1];
        }
      })
      .catch(() => {});
  };

  const handlePointerMove = (e: ReactPointerEvent<HTMLDivElement>) => {
    const session = dragRef.current;
    if (!session || session.pointerId !== e.pointerId) return;
    const dx = e.screenX - session.startScreenX;
    const dy = e.screenY - session.startScreenY;
    if (!session.dragging && Math.hypot(dx, dy) > DRAG_THRESHOLD_PX) {
      session.dragging = true;
      suppressClickRef.current = true;
      setIsDragging(true);
    }
    if (!session.dragging || session.startWinX === null || session.startWinY === null) {
      return;
    }
    const dpr = window.devicePixelRatio || 1;
    const nextX = Math.round(session.startWinX + dx * dpr);
    const nextY = Math.round(session.startWinY + dy * dpr);
    session.lastX = nextX;
    session.lastY = nextY;
    if (session.rafId === null) {
      session.rafId = window.requestAnimationFrame(() => {
        session.rafId = null;
        if (session.lastX !== null && session.lastY !== null) {
          void moveDockWindow(session.lastX, session.lastY);
        }
      });
    }
  };

  const finishDrag = (e: ReactPointerEvent<HTMLDivElement>) => {
    const session = dragRef.current;
    if (!session || session.pointerId !== e.pointerId) return;
    dragRef.current = null;
    if (session.rafId !== null) {
      window.cancelAnimationFrame(session.rafId);
      session.rafId = null;
    }
    try {
      e.currentTarget.releasePointerCapture(e.pointerId);
    } catch {
      // ignore if already released
    }
    if (session.dragging) {
      setIsDragging(false);
      suppressClickRef.current = true;
      window.setTimeout(() => {
        suppressClickRef.current = false;
      }, 60);
      if (session.lastX !== null && session.lastY !== null && isTauriRuntime()) {
        void setDockPosition(session.lastX, session.lastY);
      }
    }
  };

  return (
    <div className="flex h-screen w-screen items-center justify-center bg-transparent select-none">
      <div
        title={tooltip}
        style={{ opacity: pillOpacity }}
        onMouseEnter={() => setIsHovered(true)}
        onMouseLeave={() => setIsHovered(false)}
        onPointerDown={handlePointerDown}
        onPointerMove={handlePointerMove}
        onPointerUp={finishDrag}
        onPointerCancel={finishDrag}
        onDoubleClick={handleOpenSettings}
        onContextMenu={(e) => {
          e.preventDefault();
          if (isTauriRuntime()) {
            void showDockContextMenu();
          }
        }}
        className={`group flex h-[26px] items-center justify-center rounded-full border backdrop-blur-md transition-all duration-150 ease-out ${
          isDragging ? "cursor-grabbing" : "cursor-grab"
        } ${
          copiedFallback
            ? "min-w-[64px] gap-1 border-emerald-400/80 bg-gradient-to-b from-emerald-500/95 to-emerald-700/95 px-2.5 shadow-[0_3px_12px_rgba(16,185,129,0.45),inset_0_1px_0_rgba(255,255,255,0.25)]"
            : isRecording
              ? "min-w-[64px] gap-[5px] border-rose-400/80 bg-gradient-to-b from-rose-500/95 to-rose-700/95 px-2 shadow-[0_3px_14px_rgba(244,63,94,0.45),inset_0_1px_0_rgba(255,255,255,0.28)]"
              : isProcessing
                ? "min-w-[58px] gap-[3px] border-amber-400/75 bg-gradient-to-b from-amber-500/90 to-amber-700/90 px-2 shadow-[0_3px_12px_rgba(245,158,11,0.4),inset_0_1px_0_rgba(255,255,255,0.22)]"
                : "gap-[5px] border-white/15 bg-gradient-to-b from-zinc-800/95 to-zinc-950/95 px-[4px] shadow-[0_3px_12px_rgba(0,0,0,0.6),inset_0_1px_0_rgba(255,255,255,0.12)] hover:border-white/35 hover:from-zinc-700/95 hover:to-zinc-900/95"
        }`}
      >
        {copiedFallback ? (
          <span className="text-[10px] font-semibold leading-none tracking-tight text-white">
            Copied
          </span>
        ) : isRecording ? (
          <>
            <button
              type="button"
              onClick={handleToggle}
              aria-label="Stop recording"
              className="flex h-[16px] w-[16px] items-center justify-center rounded-full bg-white/15 transition-colors hover:bg-white/25"
            >
              <span className="h-[6px] w-[6px] animate-pulse rounded-full bg-white" />
            </button>
            <button
              type="button"
              onClick={handleToggle}
              aria-label="Recording audio level"
              className="flex h-[18px] items-center justify-center gap-[2.5px]"
            >
              {BAR_WEIGHTS.map((weight, idx) => {
                const heightPx = Math.round(
                  4 + Math.min(1, Math.max(0, level * weight)) * 10,
                );
                return (
                  <span
                    key={idx}
                    style={{ height: `${heightPx}px` }}
                    className="w-[2px] rounded-full bg-white transition-[height] duration-75 ease-out"
                  />
                );
              })}
            </button>
          </>
        ) : isProcessing ? (
          <div
            aria-label="Processing dictation"
            className="flex h-[18px] items-center justify-center gap-[2.5px]"
          >
            {PROCESSING_BAR_HEIGHTS.map((heightPx, idx) => (
              <span
                key={idx}
                style={{ height: `${heightPx}px` }}
                className="w-[2px] animate-pulse rounded-full bg-amber-100/90"
              />
            ))}
          </div>
        ) : (
          <>
            <button
              type="button"
              onClick={handleToggle}
              aria-label={tooltip}
              title={tooltip}
              className="flex h-[18px] w-[18px] items-center justify-center rounded-full bg-white/10 text-zinc-100 transition-colors hover:bg-white/20 hover:text-white active:scale-95"
            >
              <MicIcon />
            </button>
            <button
              type="button"
              onClick={handleToggle}
              aria-label={`Quick record (${hotkey})`}
              title={tooltip}
              className="flex h-[16px] w-[16px] items-center justify-center rounded-full transition-colors hover:bg-white/10 active:scale-95"
            >
              <span
                className={`h-[6px] w-[6px] rounded-full transition-colors ${
                  hotkeysPaused
                    ? "bg-amber-400/90 opacity-80"
                    : scratchpadMode
                      ? "bg-sky-400/90"
                      : "bg-zinc-500 group-hover:bg-rose-400/90"
                }`}
              />
            </button>
          </>
        )}
      </div>
    </div>
  );
}
