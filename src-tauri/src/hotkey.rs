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
    cancel_id: Option<u32>,
}

struct HotkeyStateOnMainThread {
    manager: GlobalHotKeyManager,
    dictate: Option<HotKey>,
    edit_mode: Option<HotKey>,
    cancel: Option<HotKey>,
    ids: Arc<Mutex<HotkeyIds>>,
}

thread_local! {
    /// Holds the main-thread-bound `GlobalHotKeyManager` alive for the app lifetime
    /// without violating `Send`/`Sync` constraints on Win32 hotkey handles.
    static HOTKEY_STATE: RefCell<Option<HotkeyStateOnMainThread>> = const { RefCell::new(None) };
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

/// Registers both the dictation toggle hotkey and the Edit Mode hotkey on the calling
/// (main/UI) thread and spawns a single listener thread matching active hotkey IDs.
pub fn register_hotkeys<FD, FE, FC>(
    dictate_str: &str,
    edit_mode_str: &str,
    on_dictate: FD,
    on_edit_mode: FE,
    on_cancel: FC,
) -> Result<()>
where
    FD: Fn(HotKeyState) + Send + Sync + 'static,
    FE: Fn(HotKeyState) + Send + Sync + 'static,
    FC: Fn() + Send + Sync + 'static,
{
    let dictate_hk = parse_hotkey(dictate_str)?;
    let edit_hk = parse_hotkey(edit_mode_str)?;
    if dictate_hk.id() == edit_hk.id() {
        bail!("Dictation hotkey and Edit Mode hotkey must be different shortcuts");
    }

    let manager = GlobalHotKeyManager::new().context("Failed to initialize GlobalHotKeyManager")?;
    manager
        .register(dictate_hk)
        .with_context(|| format!("Failed to register dictation hotkey '{dictate_str}'"))?;

    if let Err(err) = manager.register(edit_hk) {
        let _ = manager.unregister(dictate_hk);
        return Err(err)
            .with_context(|| format!("Failed to register Edit Mode hotkey '{edit_mode_str}'"));
    }

    let ids = Arc::new(Mutex::new(HotkeyIds {
        dictate_id: Some(dictate_hk.id()),
        edit_mode_id: Some(edit_hk.id()),
        cancel_id: None,
    }));
    let ids_for_thread = Arc::clone(&ids);

    HOTKEY_STATE.with(|slot| {
        *slot.borrow_mut() = Some(HotkeyStateOnMainThread {
            manager,
            dictate: Some(dictate_hk),
            edit_mode: Some(edit_hk),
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
                let (is_dictate, is_edit, is_cancel) = match ids_for_thread.lock() {
                    Ok(guard) => (
                        guard.dictate_id == Some(event.id()),
                        guard.edit_mode_id == Some(event.id()),
                        guard.cancel_id == Some(event.id()),
                    ),
                    Err(_) => continue,
                };
                if is_dictate {
                    on_dictate(state);
                } else if is_edit {
                    on_edit_mode(state);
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

/// Live-updates both global hotkeys on the main thread.
///
/// If registering either new shortcut fails (invalid syntax, duplicate, or already
/// taken by another app), the previous shortcuts are restored automatically.
pub fn reregister_hotkeys(dictate_str: &str, edit_mode_str: &str) -> Result<()> {
    let new_dictate = parse_hotkey(dictate_str)?;
    let new_edit = parse_hotkey(edit_mode_str)?;
    if new_dictate.id() == new_edit.id() {
        bail!("Dictation hotkey and Edit Mode hotkey must be different shortcuts");
    }

    HOTKEY_STATE.with(|slot| {
        let mut borrow = slot.borrow_mut();
        let state = borrow
            .as_mut()
            .context("Global hotkey manager is not initialized on this thread")?;

        let old_dictate = state.dictate;
        let old_edit = state.edit_mode;

        if old_dictate == Some(new_dictate) && old_edit == Some(new_edit) {
            return Ok(());
        }

        // Unregister previous shortcuts before binding replacements.
        if let Some(prev) = old_dictate {
            let _ = state.manager.unregister(prev);
        }
        if let Some(prev) = old_edit {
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
            });

        if let Err(err) = reg_result {
            // Roll back to previous shortcuts.
            if let Some(prev) = old_dictate {
                let _ = state.manager.register(prev);
            }
            if let Some(prev) = old_edit {
                let _ = state.manager.register(prev);
            }
            return Err(err);
        }

        state.dictate = Some(new_dictate);
        state.edit_mode = Some(new_edit);
        if let Ok(mut ids) = state.ids.lock() {
            ids.dictate_id = Some(new_dictate.id());
            ids.edit_mode_id = Some(new_edit.id());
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
}
