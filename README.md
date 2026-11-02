# Clock

Lightweight terminal clock with alarms, timers, and stopwatch. Industrial Forge TUI (layout and theme patterns adapted from [swift-dir](https://github.com/Jaiden-A836/swift-dir)) with mouse and keyboard control.

## Requirements

- Rust 1.85+
- A truecolor or 256-color terminal for the full palette (automatic fallbacks otherwise)

## Build and run

```bash
cargo build --release
cargo run
# or
./target/release/clock
```

## Controls

| Key | Action |
|-----|--------|
| `1`–`4` | Clock, Alarms, Timers, Stopwatch |
| `Tab` / `Shift+Tab` | Next / previous section |
| `?` | Help (click `? help` in the footer) |
| `q` / `Esc` | Quit (footer `q quit` is clickable) |

**Alarms:** `n` new · `Enter` / `e` edit · `t` toggle · `d` delete · click toolbar buttons · list scrolls with the mouse over the list

**Timers:** `n` new · `Space` start/pause · `r` reset · progress bars while running

**Stopwatch:** `Space` start/pause · `l` lap (split times) · `r` reset

**Compact layout:** below ~52 columns wide, the sidebar becomes header tabs; resize is supported.

## Persistence and alerts

- Alarms, timers, and stopwatch state save to `~/.config/clock/state.json`. Running timers and stopwatches are saved as **paused** on quit so time is not lost in the background.
- **Alarms and timers only alert while Clock is running** (terminal bell + desktop notification when the OS supports it).
- `Weekly` alarms repeat on the weekday chosen when you set repeat to Weekly (Shift+Tab in the alarm form); older saves without a stored day default to Monday.

## Development checks

```bash
cargo fmt --check
cargo check
cargo test
cargo clippy -- -D warnings
```

## License

MIT
