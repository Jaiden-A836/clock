//! Terminal bell and optional desktop notifications.

use std::io::stdout;

use anyhow::Result;
use ratatui::crossterm::execute;
use ratatui::crossterm::style::Print;

pub fn alert(title: &str, body: &str) {
    let _ = terminal_bell();
    let _ = desktop_notify(title, body);
}

fn terminal_bell() -> Result<()> {
    execute!(stdout(), Print("\x07"))?;
    Ok(())
}

fn desktop_notify(title: &str, body: &str) -> Result<()> {
    notify_rust::Notification::new()
        .summary(title)
        .body(body)
        .timeout(notify_rust::Timeout::Milliseconds(8000))
        .show()?;
    Ok(())
}
