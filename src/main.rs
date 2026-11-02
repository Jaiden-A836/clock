mod app;
mod input;
mod model;
mod notify;
mod persist;
mod ui;

use std::io::{Write, stdout};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use anyhow::Result;
use clap::Parser;
use ratatui::crossterm::cursor::Show;
use ratatui::crossterm::event::{
    self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
};
use ratatui::crossterm::execute;
use ratatui::crossterm::style::ResetColor;

use app::App;

#[derive(Parser)]
#[command(version, about = env!("CARGO_PKG_DESCRIPTION"))]
struct Args {}

fn main() -> Result<()> {
    let _args = Args::parse();
    ui::theme::init(ui::theme::Palette::default());

    install_stop_handler();
    let panic_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore_terminal();
        panic_hook(info);
    }));

    let mut term = ratatui::init();
    let _guard = TerminalGuard;
    execute!(stdout(), EnableMouseCapture, EnableBracketedPaste)?;
    let mut app = App::new()?;
    app.run(&mut term)?;
    Ok(())
}

static STOP: AtomicBool = AtomicBool::new(false);
static RESTORED: AtomicBool = AtomicBool::new(false);

pub(crate) fn stop_requested() -> bool {
    STOP.load(Ordering::SeqCst)
}

pub(crate) fn request_stop() {
    STOP.store(true, Ordering::SeqCst);
}

fn install_stop_handler() {
    let _ = ctrlc::set_handler(|| {
        STOP.store(true, Ordering::SeqCst);
    });
}

struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        restore_terminal();
    }
}

fn restore_terminal() {
    if RESTORED.swap(true, Ordering::SeqCst) {
        return;
    }
    let mut out = stdout();
    let _ = write_mouse_off(&mut out);
    let _ = out.flush();
    drain_pending_input();
    ratatui::restore();
    let mut out = stdout();
    let _ = execute!(out, ResetColor, Show);
    let _ = write!(out, "\x1b[0m");
    let _ = out.flush();
}

fn write_mouse_off(out: &mut impl Write) -> std::io::Result<()> {
    execute!(out, DisableMouseCapture, DisableBracketedPaste)?;
    write!(
        out,
        "\x1b[?1000l\x1b[?1002l\x1b[?1003l\x1b[?1006l\x1b[?1015l"
    )
}

fn drain_pending_input() {
    while event::poll(Duration::ZERO).unwrap_or(false) {
        let _ = event::read();
    }
}
