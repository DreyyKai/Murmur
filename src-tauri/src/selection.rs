// Selection capture for Linux (Ubuntu): synthesizes Ctrl+C, reads the clipboard,
// and restores the prior clipboard contents afterwards.

use std::thread;
use std::time::Duration;

use anyhow::{anyhow, Context, Result};
use arboard::Clipboard;
use enigo::{Direction, Enigo, Key, Keyboard, Settings};

/// Returns `Some(text)` if the user had something selected when triggered,
/// `None` if Ctrl+C produced no new clipboard text within the wait window.
pub fn capture_selection() -> Result<Option<String>> {
    let mut clipboard = Clipboard::new().context("open clipboard")?;
    let saved_text = clipboard.get_text().ok();

    send_ctrl_c().context("synthesize Ctrl+C")?;

    // Wait for the focused app to write the selection to the clipboard.
    thread::sleep(Duration::from_millis(150));

    let current = clipboard.get_text().ok().filter(|s| !s.is_empty());
    let selected = if current != saved_text {
        current
    } else {
        None
    };

    // Put the clipboard back the way we found it.
    match saved_text {
        Some(prev) => {
            if let Err(e) = clipboard.set_text(prev) {
                log::warn!("selection: clipboard restore failed: {e}");
            }
        }
        None => {
            if let Err(e) = clipboard.clear() {
                log::warn!("selection: clipboard clear failed: {e}");
            }
        }
    }

    Ok(selected)
}

/// The current clipboard text, if any. Read-aloud falls back to this when
/// there's no live selection.
pub fn clipboard_text() -> Option<String> {
    let mut clipboard = Clipboard::new().ok()?;
    clipboard.get_text().ok().filter(|s| !s.is_empty())
}

fn send_ctrl_c() -> Result<()> {
    let mut enigo = Enigo::new(&Settings::default())
        .map_err(|e| anyhow!("init enigo: {e}"))?;
    enigo
        .key(Key::Control, Direction::Press)
        .map_err(|e| anyhow!("press Ctrl: {e}"))?;
    enigo
        .key(Key::Unicode('c'), Direction::Click)
        .map_err(|e| anyhow!("click C: {e}"))?;
    enigo
        .key(Key::Control, Direction::Release)
        .map_err(|e| anyhow!("release Ctrl: {e}"))?;
    Ok(())
}
