use anyhow::{Context, Result};
use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use std::cell::RefCell;
use std::thread;

thread_local! {
    /// Holds the main-thread-bound `GlobalHotKeyManager` alive for the app lifetime
    /// without violating `Send`/`Sync` constraints on Win32 hotkey handles.
    static HOTKEY_MANAGER: RefCell<Option<GlobalHotKeyManager>> = const { RefCell::new(None) };
    static REGISTERED_HOTKEY: RefCell<Option<HotKey>> = const { RefCell::new(None) };
}

/// Parses and registers the global toggle hotkey on the calling (UI/main) thread
/// and spawns a listener thread that invokes `on_pressed` when the hotkey fires.
pub fn register_toggle_hotkey<F>(hotkey_str: &str, on_pressed: F) -> Result<()>
where
    F: Fn() + Send + Sync + 'static,
{
    let hotkey: HotKey = hotkey_str
        .trim()
        .parse()
        .with_context(|| format!("Invalid global hotkey expression: '{hotkey_str}'"))?;
    let target_id = hotkey.id();

    let manager = GlobalHotKeyManager::new().context("Failed to initialize GlobalHotKeyManager")?;
    manager
        .register(hotkey)
        .with_context(|| format!("Failed to register global hotkey '{hotkey_str}'"))?;

    HOTKEY_MANAGER.with(|slot| {
        *slot.borrow_mut() = Some(manager);
    });
    REGISTERED_HOTKEY.with(|slot| {
        *slot.borrow_mut() = Some(hotkey);
    });

    thread::Builder::new()
        .name("flowing-pen-hotkey".to_string())
        .spawn(move || {
            let receiver = GlobalHotKeyEvent::receiver();
            while let Ok(event) = receiver.recv() {
                if event.id() == target_id && event.state() == HotKeyState::Pressed {
                    on_pressed();
                }
            }
        })
        .context("Failed to spawn global hotkey listener thread")?;

    Ok(())
}
