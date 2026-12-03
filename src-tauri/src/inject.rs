// Text injection for Linux (Ubuntu): sets the clipboard, simulates Ctrl+V,
// waits for the destination application to consume the clipboard text,
// then restores the previous clipboard text.

use std::thread;
use std::time::Duration;

use anyhow::{anyhow, Context, Result};
use arboard::Clipboard;
use enigo::{Direction, Enigo, Key, Keyboard, Settings};

/// Paste text at the cursor by way of the clipboard.
pub fn paste_text(text: &str) -> Result<()> {
    if text.is_empty() {
        log::debug!("inject: empty text, skipping");
        return Ok(());
    }

    log::debug!("inject: 1 open clipboard");
    let mut clipboard = Clipboard::new().context("open clipboard")?;
    log::debug!("inject: 2 read saved text");
    let saved_text = clipboard.get_text().ok();

    log::debug!("inject: 3 set our text ({} chars)", text.chars().count());
    clipboard.set_text(text).context("set clipboard text")?;

    log::debug!("inject: 4 send Ctrl+V");
    send_ctrl_v().context("synthesize Ctrl+V")?;
    log::debug!("inject: 5 Ctrl+V returned");

    // Wait for the destination app to process the synthetic Ctrl+V key event
    // and read the clipboard before restoring.
    thread::sleep(Duration::from_millis(150));

    if let Some(prev) = saved_text {
        log::debug!("inject: 6 restoring clipboard");
        if let Err(e) = clipboard.set_text(prev) {
            log::warn!("inject: clipboard restore failed: {e}");
        }
    } else {
        log::debug!("inject: 6 no previous text to restore");
    }

    log::debug!("inject: 7 done");
    Ok(())
}

fn send_ctrl_v() -> Result<()> {
    log::debug!("send_ctrl_v: init enigo");
    let mut enigo = Enigo::new(&Settings::default())
        .map_err(|e| anyhow!("init enigo: {e}"))?;
    log::debug!("send_ctrl_v: ctrl press");
    enigo
        .key(Key::Control, Direction::Press)
        .map_err(|e| anyhow!("press Ctrl: {e}"))?;
    log::debug!("send_ctrl_v: v click");
    enigo
        .key(Key::Unicode('v'), Direction::Click)
        .map_err(|e| anyhow!("click V: {e}"))?;
    log::debug!("send_ctrl_v: ctrl release");
    enigo
        .key(Key::Control, Direction::Release)
        .map_err(|e| anyhow!("release Ctrl: {e}"))?;
    log::debug!("send_ctrl_v: done");
    Ok(())
}
