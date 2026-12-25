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
    cancel_id: Option<u32>,
}

struct HotkeyStateOnMainThread {
    manager: GlobalHotKeyManager,
    dictate: Option<HotKey>,
    edit_mode: Option<HotKey>,
    toggle_dock: Option<HotKey>,
    pause: Option<HotKey>,
    undo: Option<HotKey>,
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

/// Registers the dictation toggle hotkey, Edit Mode hotkey, optional Toggle Dock hotkey,
/// optional Pause/Resume hotkey, and optional Quick-Undo hotkey on the calling (main/UI) thread.
#[allow(clippy::too_many_arguments)]
pub fn register_hotkeys<FD, FE, FT, FP, FU, FC>(
    dictate_str: &str,
    edit_mode_str: &str,
    toggle_dock_str: &str,
    pause_str: &str,
    undo_str: &str,
    on_dictate: FD,
    on_edit_mode: FE,
    on_toggle_dock: FT,
    on_pause: FP,
    on_undo: FU,
    on_cancel: FC,
) -> Result<()>
where
    FD: Fn(HotKeyState) + Send + Sync + 'static,
    FE: Fn(HotKeyState) + Send + Sync + 'static,
    FT: Fn() + Send + Sync + 'static,
    FP: Fn() + Send + Sync + 'static,
    FU: Fn() + Send + Sync + 'static,
    FC: Fn() + Send + Sync + 'static,
{
    let dictate_hk = parse_hotkey(dictate_str)?;
    let edit_hk = parse_hotkey(edit_mode_str)?;
    if dictate_hk.id() == edit_hk.id() {
        bail!("Dictation hotkey and Edit Mode hotkey must be different shortcuts");
    }
    let toggle_dock_hk = if toggle_dock_str.trim().is_empty() {
        None
    } else {
        let hk = parse_hotkey(toggle_dock_str)?;
        if hk.id() == dictate_hk.id() || hk.id() == edit_hk.id() {
            bail!("Toggle Dock hotkey must differ from dictation and Edit Mode shortcuts");
        }
        Some(hk)
    };
    let pause_hk = if pause_str.trim().is_empty() {
        None
    } else {
        let hk = parse_hotkey(pause_str)?;
        if hk.id() == dictate_hk.id()
            || hk.id() == edit_hk.id()
            || toggle_dock_hk.map(|d| d.id()) == Some(hk.id())
        {
            bail!("Pause hotkey must differ from dictation, Edit Mode, and Toggle Dock shortcuts");
        }
        Some(hk)
    };
    let undo_hk = if undo_str.trim().is_empty() {
        None
    } else {
        let hk = parse_hotkey(undo_str)?;
        if hk.id() == dictate_hk.id()
            || hk.id() == edit_hk.id()
            || toggle_dock_hk.map(|d| d.id()) == Some(hk.id())
            || pause_hk.map(|p| p.id()) == Some(hk.id())
        {
            bail!("Undo hotkey must differ from dictation, Edit Mode, Toggle Dock, and Pause shortcuts");
        }
        Some(hk)
    };

    let manager = GlobalHotKeyManager::new().context("Failed to initialize GlobalHotKeyManager")?;
    manager
        .register(dictate_hk)
        .with_context(|| format!("Failed to register dictation hotkey '{dictate_str}'"))?;

    if let Err(err) = manager.register(edit_hk) {
        let _ = manager.unregister(dictate_hk);
        return Err(err)
            .with_context(|| format!("Failed to register Edit Mode hotkey '{edit_mode_str}'"));
    }

    if let Some(dock_hk) = toggle_dock_hk {
        if let Err(err) = manager.register(dock_hk) {
            let _ = manager.unregister(dictate_hk);
            let _ = manager.unregister(edit_hk);
            return Err(err).with_context(|| {
                format!("Failed to register Toggle Dock hotkey '{toggle_dock_str}'")
            });
        }
    }

    if let Some(p_hk) = pause_hk {
        if let Err(err) = manager.register(p_hk) {
            let _ = manager.unregister(dictate_hk);
            let _ = manager.unregister(edit_hk);
            if let Some(dock_hk) = toggle_dock_hk {
                let _ = manager.unregister(dock_hk);
            }
            return Err(err)
                .with_context(|| format!("Failed to register Pause hotkey '{pause_str}'"));
        }
    }

    if let Some(u_hk) = undo_hk {
        if let Err(err) = manager.register(u_hk) {
            let _ = manager.unregister(dictate_hk);
            let _ = manager.unregister(edit_hk);
            if let Some(dock_hk) = toggle_dock_hk {
                let _ = manager.unregister(dock_hk);
            }
            if let Some(p_hk) = pause_hk {
                let _ = manager.unregister(p_hk);
            }
            return Err(err)
                .with_context(|| format!("Failed to register Undo hotkey '{undo_str}'"));
        }
    }

    let ids = Arc::new(Mutex::new(HotkeyIds {
        dictate_id: Some(dictate_hk.id()),
        edit_mode_id: Some(edit_hk.id()),
        toggle_dock_id: toggle_dock_hk.map(|hk| hk.id()),
        pause_id: pause_hk.map(|hk| hk.id()),
        undo_id: undo_hk.map(|hk| hk.id()),
        cancel_id: None,
    }));
    let ids_for_thread = Arc::clone(&ids);

    HOTKEY_STATE.with(|slot| {
        *slot.borrow_mut() = Some(HotkeyStateOnMainThread {
            manager,
            dictate: Some(dictate_hk),
            edit_mode: Some(edit_hk),
            toggle_dock: toggle_dock_hk,
            pause: pause_hk,
            undo: undo_hk,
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
                let (is_dictate, is_edit, is_toggle_dock, is_pause, is_undo, is_cancel) =
                    match ids_for_thread.lock() {
                        Ok(guard) => (
                            guard.dictate_id == Some(event.id()),
                            guard.edit_mode_id == Some(event.id()),
                            guard.toggle_dock_id == Some(event.id()),
                            guard.pause_id == Some(event.id()),
                            guard.undo_id == Some(event.id()),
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

/// Live-updates global hotkeys (including optional Toggle Dock, Pause/Resume, and Quick-Undo
/// hotkeys) on the main thread. Rolls back all previous shortcuts on failure.
pub fn reregister_hotkeys(
    dictate_str: &str,
    edit_mode_str: &str,
    toggle_dock_str: &str,
    pause_str: &str,
    undo_str: &str,
) -> Result<()> {
    let new_dictate = parse_hotkey(dictate_str)?;
    let new_edit = parse_hotkey(edit_mode_str)?;
    if new_dictate.id() == new_edit.id() {
        bail!("Dictation hotkey and Edit Mode hotkey must be different shortcuts");
    }
    let new_toggle_dock = if toggle_dock_str.trim().is_empty() {
        None
    } else {
        let hk = parse_hotkey(toggle_dock_str)?;
        if hk.id() == new_dictate.id() || hk.id() == new_edit.id() {
            bail!("Toggle Dock hotkey must differ from dictation and Edit Mode shortcuts");
        }
        Some(hk)
    };
    let new_pause = if pause_str.trim().is_empty() {
        None
    } else {
        let hk = parse_hotkey(pause_str)?;
        if hk.id() == new_dictate.id()
            || hk.id() == new_edit.id()
            || new_toggle_dock.map(|d| d.id()) == Some(hk.id())
        {
            bail!("Pause hotkey must differ from dictation, Edit Mode, and Toggle Dock shortcuts");
        }
        Some(hk)
    };
    let new_undo = if undo_str.trim().is_empty() {
        None
    } else {
        let hk = parse_hotkey(undo_str)?;
        if hk.id() == new_dictate.id()
            || hk.id() == new_edit.id()
            || new_toggle_dock.map(|d| d.id()) == Some(hk.id())
            || new_pause.map(|p| p.id()) == Some(hk.id())
        {
            bail!("Undo hotkey must differ from dictation, Edit Mode, Toggle Dock, and Pause shortcuts");
        }
        Some(hk)
    };

    HOTKEY_STATE.with(|slot| {
        let mut borrow = slot.borrow_mut();
        let state = borrow
            .as_mut()
            .context("Global hotkey manager is not initialized on this thread")?;

        let old_dictate = state.dictate;
        let old_edit = state.edit_mode;
        let old_toggle_dock = state.toggle_dock;
        let old_pause = state.pause;
        let old_undo = state.undo;

        if old_dictate == Some(new_dictate)
            && old_edit == Some(new_edit)
            && old_toggle_dock == new_toggle_dock
            && old_pause == new_pause
            && old_undo == new_undo
        {
            return Ok(());
        }

        // Unregister previous shortcuts before binding replacements.
        if let Some(prev) = old_dictate {
            let _ = state.manager.unregister(prev);
        }
        if let Some(prev) = old_edit {
            let _ = state.manager.unregister(prev);
        }
        if let Some(prev) = old_toggle_dock {
            let _ = state.manager.unregister(prev);
        }
        if let Some(prev) = old_pause {
            let _ = state.manager.unregister(prev);
        }
        if let Some(prev) = old_undo {
            let _ = state.manager.unregister(prev);
        }

        let reg_result = state
            .manager
            .register(new_dictate)
            .with_context(|| format!("Failed to register dictation hotkey '{dictate_str}'"))
            .and_then(|()| {
                state.manager.register(new_edit).map_err(|err| {
                    let _ = state.manager.unregister(new_dictate);
                    anyhow::anyhow!(err)
                        .context(format!("Failed to register Edit Mode hotkey '{edit_mode_str}'"))
                })
            })
            .and_then(|()| {
                if let Some(dock_hk) = new_toggle_dock {
                    state.manager.register(dock_hk).map_err(|err| {
                        let _ = state.manager.unregister(new_dictate);
                        let _ = state.manager.unregister(new_edit);
                        anyhow::anyhow!(err).context(format!(
                            "Failed to register Toggle Dock hotkey '{toggle_dock_str}'"
                        ))
                    })
                } else {
                    Ok(())
                }
            })
            .and_then(|()| {
                if let Some(p_hk) = new_pause {
                    state.manager.register(p_hk).map_err(|err| {
                        let _ = state.manager.unregister(new_dictate);
                        let _ = state.manager.unregister(new_edit);
                        if let Some(dock_hk) = new_toggle_dock {
                            let _ = state.manager.unregister(dock_hk);
                        }
                        anyhow::anyhow!(err)
                            .context(format!("Failed to register Pause hotkey '{pause_str}'"))
                    })
                } else {
                    Ok(())
                }
            })
            .and_then(|()| {
                if let Some(u_hk) = new_undo {
                    state.manager.register(u_hk).map_err(|err| {
                        let _ = state.manager.unregister(new_dictate);
                        let _ = state.manager.unregister(new_edit);
                        if let Some(dock_hk) = new_toggle_dock {
                            let _ = state.manager.unregister(dock_hk);
                        }
                        if let Some(p_hk) = new_pause {
                            let _ = state.manager.unregister(p_hk);
                        }
                        anyhow::anyhow!(err)
                            .context(format!("Failed to register Undo hotkey '{undo_str}'"))
                    })
                } else {
                    Ok(())
                }
            });

        if let Err(err) = reg_result {
            // Roll back to previous shortcuts.
            if let Some(prev) = old_dictate {
                let _ = state.manager.register(prev);
            }
            if let Some(prev) = old_edit {
                let _ = state.manager.register(prev);
            }
            if let Some(prev) = old_toggle_dock {
                let _ = state.manager.register(prev);
            }
            if let Some(prev) = old_pause {
                let _ = state.manager.register(prev);
            }
            if let Some(prev) = old_undo {
                let _ = state.manager.register(prev);
            }
            return Err(err);
        }

        state.dictate = Some(new_dictate);
        state.edit_mode = Some(new_edit);
        state.toggle_dock = new_toggle_dock;
        state.pause = new_pause;
        state.undo = new_undo;
        if let Ok(mut ids) = state.ids.lock() {
            ids.dictate_id = Some(new_dictate.id());
            ids.edit_mode_id = Some(new_edit.id());
            ids.toggle_dock_id = new_toggle_dock.map(|hk| hk.id());
            ids.pause_id = new_pause.map(|hk| hk.id());
            ids.undo_id = new_undo.map(|hk| hk.id());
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
        // Toggle mode acts on Pressed only.
        assert_eq!(resolve_hotkey_action("toggle", HotKeyState::Pressed, false, false), Some(true));
        assert_eq!(resolve_hotkey_action("toggle", HotKeyState::Pressed, true, false), Some(false));
        assert_eq!(resolve_hotkey_action("toggle", HotKeyState::Released, true, false), None);

        // Push-to-Talk starts on Pressed and stops on Released.
        assert_eq!(resolve_hotkey_action("push_to_talk", HotKeyState::Pressed, false, false), Some(true));
        assert_eq!(resolve_hotkey_action("push_to_talk", HotKeyState::Pressed, true, false), None);
        assert_eq!(resolve_hotkey_action("push_to_talk", HotKeyState::Released, true, false), Some(false));
        assert_eq!(resolve_hotkey_action("push_to_talk", HotKeyState::Released, false, false), None);

        // Processing always ignores events.
        assert_eq!(resolve_hotkey_action("push_to_talk", HotKeyState::Pressed, false, true), None);
        assert_eq!(resolve_hotkey_action("toggle", HotKeyState::Pressed, false, true), None);
    }
}
