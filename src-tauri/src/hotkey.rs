use anyhow::{bail, Context, Result};
use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use std::cell::RefCell;
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Default)]
struct HotkeyIds {
    dictate_id: Option<u32>,
    edit_mode_id: Option<u32>,
    toggle_dock_id: Option<u32>,
    pause_id: Option<u32>,
    undo_id: Option<u32>,
    copy_last_id: Option<u32>,
    retranscribe_id: Option<u32>,
    scratchpad_id: Option<u32>,
    cancel_id: Option<u32>,
}

struct HotkeyStateOnMainThread {
    manager: GlobalHotKeyManager,
    dictate: Option<HotKey>,
    edit_mode: Option<HotKey>,
    toggle_dock: Option<HotKey>,
    pause: Option<HotKey>,
    undo: Option<HotKey>,
    copy_last: Option<HotKey>,
    retranscribe: Option<HotKey>,
    scratchpad: Option<HotKey>,
    cancel: Option<HotKey>,
    ids: Arc<Mutex<HotkeyIds>>,
}

thread_local! {
    /// Holds the main-thread-bound `GlobalHotKeyManager` alive for the app lifetime
    /// without violating `Send`/`Sync` constraints on Win32 hotkey handles.
    static HOTKEY_STATE: RefCell<Option<HotkeyStateOnMainThread>> = const { RefCell::new(None) };
}

/// Decides whether a hotkey event should start (`Some(true)`), stop (`Some(false)`),
/// or be ignored (`None`) for the active `hotkey_mode` (`"toggle"` vs `"push_to_talk"`).
pub fn resolve_hotkey_action(
    hotkey_mode: &str,
    key_state: HotKeyState,
    is_recording: bool,
    is_processing: bool,
) -> Option<bool> {
    if is_processing {
        return None;
    }
    if hotkey_mode.trim().eq_ignore_ascii_case("push_to_talk") {
        match (key_state, is_recording) {
            (HotKeyState::Pressed, false) => Some(true),
            (HotKeyState::Released, true) => Some(false),
            _ => None,
        }
    } else if key_state == HotKeyState::Pressed {
        Some(!is_recording)
    } else {
        None
    }
}

/// Parses and validates a global hotkey string (e.g., `Ctrl+Shift+Space`, `Ctrl+Shift+E`).
pub fn parse_hotkey(hotkey_str: &str) -> Result<HotKey> {
    let trimmed = hotkey_str.trim();
    if trimmed.is_empty() {
        bail!("Global hotkey cannot be empty");
    }
    trimmed
        .parse::<HotKey>()
        .with_context(|| format!("Invalid global hotkey expression: '{trimmed}'"))
}

struct ParsedBindings {
    dictate: HotKey,
    edit_mode: HotKey,
    toggle_dock: Option<HotKey>,
    pause: Option<HotKey>,
    undo: Option<HotKey>,
    copy_last: Option<HotKey>,
    retranscribe: Option<HotKey>,
    scratchpad: Option<HotKey>,
}

impl ParsedBindings {
    fn as_labeled_list(&self) -> Vec<(&'static str, HotKey)> {
        let mut list = vec![("Dictation", self.dictate), ("Edit Mode", self.edit_mode)];
        if let Some(hk) = self.toggle_dock {
            list.push(("Toggle Dock", hk));
        }
        if let Some(hk) = self.pause {
            list.push(("Pause", hk));
        }
        if let Some(hk) = self.undo {
            list.push(("Quick-Undo", hk));
        }
        if let Some(hk) = self.copy_last {
            list.push(("Copy Last", hk));
        }
        if let Some(hk) = self.retranscribe {
            list.push(("Re-Transcribe", hk));
        }
        if let Some(hk) = self.scratchpad {
            list.push(("Scratchpad", hk));
        }
        list
    }
}

fn parse_optional_hotkey(
    raw: &str,
    label: &str,
    seen: &mut Vec<(u32, &'static str)>,
    static_label: &'static str,
) -> Result<Option<HotKey>> {
    if raw.trim().is_empty() {
        return Ok(None);
    }
    let hk = parse_hotkey(raw)?;
    if let Some((_, existing)) = seen.iter().find(|(id, _)| *id == hk.id()) {
        bail!("{label} hotkey must differ from {existing} shortcut");
    }
    seen.push((hk.id(), static_label));
    Ok(Some(hk))
}

fn parse_all_bindings(
    dictate_str: &str,
    edit_mode_str: &str,
    toggle_dock_str: &str,
    pause_str: &str,
    undo_str: &str,
    copy_last_str: &str,
    retranscribe_str: &str,
    scratchpad_str: &str,
) -> Result<ParsedBindings> {
    let dictate = parse_hotkey(dictate_str)?;
    let edit_mode = parse_hotkey(edit_mode_str)?;
    if dictate.id() == edit_mode.id() {
        bail!("Dictation hotkey and Edit Mode hotkey must be different shortcuts");
    }
    let mut seen = vec![(dictate.id(), "Dictation"), (edit_mode.id(), "Edit Mode")];
    let toggle_dock = parse_optional_hotkey(toggle_dock_str, "Toggle Dock", &mut seen, "Toggle Dock")?;
    let pause = parse_optional_hotkey(pause_str, "Pause", &mut seen, "Pause")?;
    let undo = parse_optional_hotkey(undo_str, "Quick-Undo", &mut seen, "Quick-Undo")?;
    let copy_last = parse_optional_hotkey(copy_last_str, "Copy Last", &mut seen, "Copy Last")?;
    let retranscribe =
        parse_optional_hotkey(retranscribe_str, "Re-Transcribe", &mut seen, "Re-Transcribe")?;
    let scratchpad = parse_optional_hotkey(scratchpad_str, "Scratchpad", &mut seen, "Scratchpad")?;

    Ok(ParsedBindings {
        dictate,
        edit_mode,
        toggle_dock,
        pause,
        undo,
        copy_last,
        retranscribe,
        scratchpad,
    })
}

fn register_bindings(manager: &GlobalHotKeyManager, bindings: &ParsedBindings) -> Result<()> {
    let mut registered: Vec<HotKey> = Vec::new();
    for (label, hk) in bindings.as_labeled_list() {
        if let Err(err) = manager.register(hk) {
            for prev in registered.into_iter().rev() {
                let _ = manager.unregister(prev);
            }
            return Err(err).with_context(|| format!("Failed to register {label} hotkey"));
        }
        registered.push(hk);
    }
    Ok(())
}

fn unregister_list(manager: &GlobalHotKeyManager, list: &[Option<HotKey>]) {
    for hk in list.iter().flatten() {
        let _ = manager.unregister(*hk);
    }
}

/// Registers all configured global hotkeys (2 required + 6 optional) on the main/UI thread.
#[allow(clippy::too_many_arguments)]
pub fn register_hotkeys<FD, FE, FT, FP, FU, FCL, FRT, FS, FC>(
    dictate_str: &str,
    edit_mode_str: &str,
    toggle_dock_str: &str,
    pause_str: &str,
    undo_str: &str,
    copy_last_str: &str,
    retranscribe_str: &str,
    scratchpad_str: &str,
    on_dictate: FD,
    on_edit_mode: FE,
    on_toggle_dock: FT,
    on_pause: FP,
    on_undo: FU,
    on_copy_last: FCL,
    on_retranscribe: FRT,
    on_scratchpad: FS,
    on_cancel: FC,
) -> Result<()>
where
    FD: Fn(HotKeyState) + Send + Sync + 'static,
    FE: Fn(HotKeyState) + Send + Sync + 'static,
    FT: Fn() + Send + Sync + 'static,
    FP: Fn() + Send + Sync + 'static,
    FU: Fn() + Send + Sync + 'static,
    FCL: Fn() + Send + Sync + 'static,
    FRT: Fn() + Send + Sync + 'static,
    FS: Fn() + Send + Sync + 'static,
    FC: Fn() + Send + Sync + 'static,
{
    let bindings = parse_all_bindings(
        dictate_str,
        edit_mode_str,
        toggle_dock_str,
        pause_str,
        undo_str,
        copy_last_str,
        retranscribe_str,
        scratchpad_str,
    )?;

    let manager = GlobalHotKeyManager::new().context("Failed to initialize GlobalHotKeyManager")?;
    register_bindings(&manager, &bindings)?;

    let ids = Arc::new(Mutex::new(HotkeyIds {
        dictate_id: Some(bindings.dictate.id()),
        edit_mode_id: Some(bindings.edit_mode.id()),
        toggle_dock_id: bindings.toggle_dock.map(|hk| hk.id()),
        pause_id: bindings.pause.map(|hk| hk.id()),
        undo_id: bindings.undo.map(|hk| hk.id()),
        copy_last_id: bindings.copy_last.map(|hk| hk.id()),
        retranscribe_id: bindings.retranscribe.map(|hk| hk.id()),
        scratchpad_id: bindings.scratchpad.map(|hk| hk.id()),
        cancel_id: None,
    }));
    let ids_for_thread = Arc::clone(&ids);

    HOTKEY_STATE.with(|slot| {
        *slot.borrow_mut() = Some(HotkeyStateOnMainThread {
            manager,
            dictate: Some(bindings.dictate),
            edit_mode: Some(bindings.edit_mode),
            toggle_dock: bindings.toggle_dock,
            pause: bindings.pause,
            undo: bindings.undo,
            copy_last: bindings.copy_last,
            retranscribe: bindings.retranscribe,
            scratchpad: bindings.scratchpad,
            cancel: None,
            ids,
        });
    });

    thread::Builder::new()
        .name("flowing-pen-hotkey".to_string())
        .spawn(move || {
            let receiver = GlobalHotKeyEvent::receiver();
            while let Ok(event) = receiver.recv() {
                let state = event.state();
                let (
                    is_dictate,
                    is_edit,
                    is_toggle_dock,
                    is_pause,
                    is_undo,
                    is_copy_last,
                    is_retranscribe,
                    is_scratchpad,
                    is_cancel,
                ) = match ids_for_thread.lock() {
                    Ok(guard) => (
                        guard.dictate_id == Some(event.id()),
                        guard.edit_mode_id == Some(event.id()),
                        guard.toggle_dock_id == Some(event.id()),
                        guard.pause_id == Some(event.id()),
                        guard.undo_id == Some(event.id()),
                        guard.copy_last_id == Some(event.id()),
                        guard.retranscribe_id == Some(event.id()),
                        guard.scratchpad_id == Some(event.id()),
                        guard.cancel_id == Some(event.id()),
                    ),
                    Err(_) => continue,
                };
                if is_dictate {
                    on_dictate(state);
                } else if is_edit {
                    on_edit_mode(state);
                } else if is_toggle_dock && state == HotKeyState::Pressed {
                    on_toggle_dock();
                } else if is_pause && state == HotKeyState::Pressed {
                    on_pause();
                } else if is_undo && state == HotKeyState::Pressed {
                    on_undo();
                } else if is_copy_last && state == HotKeyState::Pressed {
                    on_copy_last();
                } else if is_retranscribe && state == HotKeyState::Pressed {
                    on_retranscribe();
                } else if is_scratchpad && state == HotKeyState::Pressed {
                    on_scratchpad();
                } else if is_cancel && state == HotKeyState::Pressed {
                    on_cancel();
                }
            }
        })
        .context("Failed to spawn global hotkey listener thread")?;

    Ok(())
}

/// Temporarily registers the global `Escape` hotkey while recording.
/// Must be called on the main/UI thread.
pub fn register_cancel_hotkey() -> Result<()> {
    let cancel_hk = parse_hotkey("Escape")?;
    HOTKEY_STATE.with(|slot| {
        let mut borrow = slot.borrow_mut();
        let state = borrow
            .as_mut()
            .context("Global hotkey manager is not initialized on this thread")?;
        if state.cancel == Some(cancel_hk) {
            return Ok(());
        }
        state
            .manager
            .register(cancel_hk)
            .context("Failed to register temporary Escape cancel hotkey")?;
        state.cancel = Some(cancel_hk);
        if let Ok(mut ids) = state.ids.lock() {
            ids.cancel_id = Some(cancel_hk.id());
        }
        Ok(())
    })
}

/// Unregisters the temporary global `Escape` hotkey so normal `Esc` works when idle.
/// Must be called on the main/UI thread.
pub fn unregister_cancel_hotkey() {
    HOTKEY_STATE.with(|slot| {
        let mut borrow = slot.borrow_mut();
        let Some(state) = borrow.as_mut() else {
            return;
        };
        if let Some(cancel_hk) = state.cancel.take() {
            let _ = state.manager.unregister(cancel_hk);
        }
        if let Ok(mut ids) = state.ids.lock() {
            ids.cancel_id = None;
        };
    });
}

/// Live-updates all 8 global hotkeys on the main thread. Rolls back all previous shortcuts on failure.
#[allow(clippy::too_many_arguments)]
pub fn reregister_hotkeys(
    dictate_str: &str,
    edit_mode_str: &str,
    toggle_dock_str: &str,
    pause_str: &str,
    undo_str: &str,
    copy_last_str: &str,
    retranscribe_str: &str,
    scratchpad_str: &str,
) -> Result<()> {
    let bindings = parse_all_bindings(
        dictate_str,
        edit_mode_str,
        toggle_dock_str,
        pause_str,
        undo_str,
        copy_last_str,
        retranscribe_str,
        scratchpad_str,
    )?;

    HOTKEY_STATE.with(|slot| {
        let mut borrow = slot.borrow_mut();
        let state = borrow
            .as_mut()
            .context("Global hotkey manager is not initialized on this thread")?;

        if state.dictate == Some(bindings.dictate)
            && state.edit_mode == Some(bindings.edit_mode)
            && state.toggle_dock == bindings.toggle_dock
            && state.pause == bindings.pause
            && state.undo == bindings.undo
            && state.copy_last == bindings.copy_last
            && state.retranscribe == bindings.retranscribe
            && state.scratchpad == bindings.scratchpad
        {
            return Ok(());
        }

        let old = [
            state.dictate,
            state.edit_mode,
            state.toggle_dock,
            state.pause,
            state.undo,
            state.copy_last,
            state.retranscribe,
            state.scratchpad,
        ];
        unregister_list(&state.manager, &old);

        if let Err(err) = register_bindings(&state.manager, &bindings) {
            for prev in old.into_iter().flatten() {
                let _ = state.manager.register(prev);
            }
            return Err(err);
        }

        state.dictate = Some(bindings.dictate);
        state.edit_mode = Some(bindings.edit_mode);
        state.toggle_dock = bindings.toggle_dock;
        state.pause = bindings.pause;
        state.undo = bindings.undo;
        state.copy_last = bindings.copy_last;
        state.retranscribe = bindings.retranscribe;
        state.scratchpad = bindings.scratchpad;
        if let Ok(mut ids) = state.ids.lock() {
            ids.dictate_id = Some(bindings.dictate.id());
            ids.edit_mode_id = Some(bindings.edit_mode.id());
            ids.toggle_dock_id = bindings.toggle_dock.map(|hk| hk.id());
            ids.pause_id = bindings.pause.map(|hk| hk.id());
            ids.undo_id = bindings.undo.map(|hk| hk.id());
            ids.copy_last_id = bindings.copy_last.map(|hk| hk.id());
            ids.retranscribe_id = bindings.retranscribe.map(|hk| hk.id());
            ids.scratchpad_id = bindings.scratchpad.map(|hk| hk.id());
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_hotkey_accepts_valid_shortcuts() {
        assert!(parse_hotkey("Ctrl+Shift+Space").is_ok());
        assert!(parse_hotkey("Ctrl+Shift+E").is_ok());
        assert!(parse_hotkey("Alt+F9").is_ok());
    }

    #[test]
    fn parse_hotkey_rejects_invalid_shortcuts() {
        assert!(parse_hotkey("").is_err());
        assert!(parse_hotkey("   ").is_err());
        assert!(parse_hotkey("NotAValidShortcut").is_err());
        assert!(parse_hotkey("Ctrl+").is_err());
        assert!(parse_hotkey("Ctrl").is_err());
        assert!(parse_hotkey("Ctrl+Shift").is_err());
        assert!(parse_hotkey("Alt+Shift").is_err());
    }

    #[test]
    fn resolve_hotkey_action_handles_toggle_and_push_to_talk() {
        assert_eq!(resolve_hotkey_action("toggle", HotKeyState::Pressed, false, false), Some(true));
        assert_eq!(resolve_hotkey_action("toggle", HotKeyState::Pressed, true, false), Some(false));
        assert_eq!(resolve_hotkey_action("toggle", HotKeyState::Released, true, false), None);

        assert_eq!(resolve_hotkey_action("push_to_talk", HotKeyState::Pressed, false, false), Some(true));
        assert_eq!(resolve_hotkey_action("push_to_talk", HotKeyState::Pressed, true, false), None);
        assert_eq!(resolve_hotkey_action("push_to_talk", HotKeyState::Released, true, false), Some(false));
        assert_eq!(resolve_hotkey_action("push_to_talk", HotKeyState::Released, false, false), None);

        assert_eq!(resolve_hotkey_action("push_to_talk", HotKeyState::Pressed, false, true), None);
        assert_eq!(resolve_hotkey_action("toggle", HotKeyState::Pressed, false, true), None);
    }

    #[test]
    fn parse_all_bindings_rejects_8way_collisions() {
        assert!(parse_all_bindings(
            "Ctrl+Shift+Space",
            "Ctrl+Shift+E",
            "Ctrl+Shift+D",
            "Ctrl+Shift+P",
            "Ctrl+Shift+Z",
            "Ctrl+Shift+C",
            "Ctrl+Shift+R",
            "Ctrl+Shift+S",
        )
        .is_ok());
        assert!(parse_all_bindings(
            "Ctrl+Shift+Space",
            "Ctrl+Shift+E",
            "",
            "",
            "",
            "Ctrl+Shift+C",
            "ctrl+shift+c",
            "",
        )
        .is_err());
        assert!(parse_all_bindings(
            "Ctrl+Shift+Space",
            "Ctrl+Shift+E",
            "",
            "",
            "",
            "",
            "Ctrl+Shift+R",
            "ctrl+shift+r",
        )
        .is_err());
    }
}
