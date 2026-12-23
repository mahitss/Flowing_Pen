use anyhow::{Context, Result};
use arboard::Clipboard;
use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use std::thread;
use std::time::Duration;

const PASTE_SETTLE_DELAY: Duration = Duration::from_millis(150);
const COPY_SETTLE_DELAY: Duration = Duration::from_millis(120);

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

/// Writes `text` directly to the system clipboard (used by Copy Last Dictation / History).
pub fn write_clipboard_text(text: &str) -> Result<()> {
    let mut clipboard = Clipboard::new().context("Failed to open system clipboard")?;
    clipboard
        .set_text(text.to_string())
        .context("Failed to write text to clipboard")
}

/// Captures currently selected text by snapshotting the clipboard, simulating `Ctrl+C`,
/// waiting briefly (~120ms), reading the copied text, and restoring the original clipboard
/// snapshot even on error paths.
pub fn capture_selected_text_and_restore() -> Result<Option<String>> {
    let mut clipboard = Clipboard::new().context("Failed to open system clipboard")?;
    let snapshot = clipboard.get_text().ok();
    let mut guard = ClipboardRestoreGuard::new(clipboard, snapshot);

    // Clear clipboard before Ctrl+C so stale text is not mistaken for a selection.
    let _ = guard.clipboard.clear();

    let copy_result = simulate_ctrl_key('c');
    thread::sleep(COPY_SETTLE_DELAY);

    let captured = if copy_result.is_ok() {
        guard
            .clipboard
            .get_text()
            .ok()
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
    } else {
        None
    };

    guard.restore_now();
    copy_result?;
    Ok(captured)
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

    let paste_result = simulate_ctrl_key('v');

    // Allow the target window time to read the clipboard before restoring.
    thread::sleep(PASTE_SETTLE_DELAY);
    guard.restore_now();

    paste_result
}

/// Safely snapshots the current clipboard text, writes `text`, simulates `Shift+Insert`,
/// waits briefly (~150ms), and restores the original clipboard snapshot even on errors.
pub fn shift_insert_and_restore(text: &str) -> Result<()> {
    let mut clipboard = Clipboard::new().context("Failed to open system clipboard")?;
    let snapshot = clipboard.get_text().ok();
    let mut guard = ClipboardRestoreGuard::new(clipboard, snapshot);

    guard
        .clipboard
        .set_text(text.to_string())
        .context("Failed to write text to clipboard")?;

    let paste_result = simulate_shift_insert();

    thread::sleep(PASTE_SETTLE_DELAY);
    guard.restore_now();

    paste_result
}

/// Dispatches clipboard output according to the resolved `paste_mode`:
/// - `"copy_only"`: writes to clipboard without simulating paste; returns `"Copied"`.
/// - `"shift_insert"`: pastes via `Shift+Insert` (terminal-safe); returns `"Pasted"`.
/// - `"ctrl_v"` (default): pastes via `Ctrl+V`; returns `"Pasted"`.
pub fn paste_with_mode(text: &str, paste_mode: &str) -> Result<&'static str> {
    match paste_mode.trim().to_ascii_lowercase().as_str() {
        "copy_only" => {
            write_clipboard_text(text)?;
            Ok("Copied")
        }
        "shift_insert" => {
            shift_insert_and_restore(text)?;
            Ok("Pasted")
        }
        _ => {
            paste_and_restore(text)?;
            Ok("Pasted")
        }
    }
}

fn simulate_shift_insert() -> Result<()> {
    let mut enigo =
        Enigo::new(&Settings::default()).context("Failed to initialize keyboard simulator")?;

    enigo
        .key(Key::Shift, Direction::Press)
        .context("Failed to press Shift key")?;

    let click_result = enigo
        .key(Key::Insert, Direction::Click)
        .context("Failed to send Insert key click");

    let release_result = enigo
        .key(Key::Shift, Direction::Release)
        .context("Failed to release Shift key");

    click_result?;
    release_result?;
    Ok(())
}

fn simulate_ctrl_key(ch: char) -> Result<()> {
    let mut enigo =
        Enigo::new(&Settings::default()).context("Failed to initialize keyboard simulator")?;

    enigo
        .key(Key::Control, Direction::Press)
        .context("Failed to press Control key")?;

    let click_result = enigo
        .key(Key::Unicode(ch), Direction::Click)
        .with_context(|| format!("Failed to send '{ch}' key click"));

    // Always release Control even if sending the character failed.
    let release_result = enigo
        .key(Key::Control, Direction::Release)
        .context("Failed to release Control key");

    click_result?;
    release_result?;
    Ok(())
}
