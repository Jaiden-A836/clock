# Clock

Lightweight terminal clock with alarms, timers, and stopwatch. Industrial Forge TUI (adapted from [swift-dir](https://github.com/Jaiden-A836/swift-dir)) with full mouse support.

**Alarms only fire while Clock is running** (terminal bell + desktop notification when available).

## Build

Requires Rust 1.85+.

```bash
cargo build --release
```

## Run

```bash
cargo run
# or
./target/release/clock
```

## Controls

| Key | Action |
|-----|--------|
| `1`–`4` | Clock, Alarms, Timers, Stopwatch |
| `Tab` / `Shift+Tab` | Next / previous section |
| `?` | Help |
| `q` / `Esc` | Quit |

**Alarms:** `n` new · `e` / Enter edit · `t` toggle · `d` delete · persisted to `~/.config/clock/state.json`

**Timers:** `n` new · `Space` start/pause · `r` reset · duration `M:SS` or `H:MM:SS`

**Stopwatch:** `Space` start/pause · `l` lap · `r` reset

Click sidebar sections, toolbar buttons, and list rows with the mouse.

## Checks

```bash
cargo fmt --check
cargo check
cargo test
cargo clippy -- -D warnings
```

## License

MIT
