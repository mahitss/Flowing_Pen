use anyhow::{Context, Result};
use arboard::Clipboard;
use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use std::thread;
use std::time::Duration;

const PASTE_SETTLE_DELAY: Duration = Duration::from_millis(150);

struct ClipboardRestoreGuard {
    clipboard: Clipboard,
    snapshot: Option<String>,
    restored: bool,
}

impl ClipboardRestoreGuard {
    fn new(clipboard: Clipboard, snapshot: Option<String>) -> Self {
        Self {
            clipboard,
            snapshot,
            restored: false,
        }
    }

    fn restore_now(&mut self) {
        if self.restored {
            return;
        }
        self.restored = true;
        match &self.snapshot {
            Some(original) => {
                let _ = self.clipboard.set_text(original.clone());
            }
            None => {
                let _ = self.clipboard.clear();
            }
        }
    }
}

impl Drop for ClipboardRestoreGuard {
    fn drop(&mut self) {
        self.restore_now();
    }
}

/// Reads current clipboard text safely, returning `None` if empty or non-text.
pub fn snapshot_clipboard_text() -> Option<String> {
    let mut clipboard = Clipboard::new().ok()?;
    clipboard.get_text().ok()
}

/// Safely snapshots the current clipboard text, writes `text`, simulates `Ctrl+V`,
/// waits briefly (~150ms), and restores the original clipboard snapshot even on errors.
pub fn paste_and_restore(text: &str) -> Result<()> {
    let mut clipboard = Clipboard::new().context("Failed to open system clipboard")?;
    let snapshot = clipboard.get_text().ok();
    let mut guard = ClipboardRestoreGuard::new(clipboard, snapshot);

    guard
        .clipboard
        .set_text(text.to_string())
        .context("Failed to write text to clipboard")?;

    let paste_result = simulate_ctrl_v();

    // Allow the target window time to read the clipboard before restoring.
    thread::sleep(PASTE_SETTLE_DELAY);
    guard.restore_now();

    paste_result
}

fn simulate_ctrl_v() -> Result<()> {
    let mut enigo =
        Enigo::new(&Settings::default()).context("Failed to initialize keyboard simulator")?;

    enigo
        .key(Key::Control, Direction::Press)
        .context("Failed to press Control key")?;

    let click_result = enigo
        .key(Key::Unicode('v'), Direction::Click)
        .context("Failed to send 'v' key click");

    // Always release Control even if sending 'v' failed.
    let release_result = enigo
        .key(Key::Control, Direction::Release)
        .context("Failed to release Control key");

    click_result?;
    release_result?;
    Ok(())
}
