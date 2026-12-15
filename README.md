# Dexlet

A lightweight, local-first, **zero-GPU** desktop companion and productivity dashboard for Windows 11 built in pure Rust.

## Architecture

All Rust code lives inside the 3-crate Cargo workspace at `src/`:

- **`dexlet-core`** (`lib`): Shared SQLite WAL persistence, domain DTOs, locked Aurora palette, Win32 activity/idle/fullscreen tracking (`PlatformTracker`), screen-time `UsageTracker`, monotonic `PomodoroEngine`, `ReminderScheduler`, and NDJSON named-pipe IPC (`\\.\pipe\dexlet-ipc` and `\\.\pipe\dexlet-ui-ipc`).
- **`dexlet-overlay`** (`bin`): Persistent, frameless, transparent, always-on-top mascot rendered 100% on CPU (`winit` + `softbuffer` + `tiny-skia`) with per-pixel click-through hit-testing, autonomous blinking/expressions, a 6-segment radial action wheel, first-run onboarding card, single-instance guard, and native system tray icon.
- **`dexlet-ui`** (`bin`): On-demand, zero-GPU productivity dashboard (`Screen Time`, `Focus Timer`, `Tasks`, `Notes`, `Reminders`, and `Settings`) launched by `dexlet-overlay` and closed completely when dismissed (`0 MB` idle RAM).

**Strict V1 Guardrails:** zero GPU APIs (`wgpu`/`OpenGL`/`DirectX`), zero WebView/Electron/Tauri, zero HTTP/telemetry crates.

## Aurora Color Palette

| Token | Hex | Usage |
| :--- | :--- | :--- |
| `MIDNIGHT_ABYSS` | `#061826` | Inner chamfered visor, primary dashboard canvas |
| `OCEANIC_SLATE` | `#173247` | Elevated cards, sidebar, radial wheel wedges |
| `AURORA_MINT` | `#2AEAB9` | Mascot body, eyes, smile, active accents & progress bars |
| `ICE_MINT_MIST` | `#CBEFEB` | Eye highlights, icons, primary typography |

## Local Data Storage

All data is stored locally in SQLite (WAL mode, `busy_timeout = 3000`, foreign keys enabled):

- **Windows:** `%LOCALAPPDATA%\Dexlet\dexlet.db`
- **Unix:** `$XDG_DATA_HOME/dexlet/dexlet.db` (or `~/.local/share/dexlet/dexlet.db`)
- **Override:** Set `DEXLET_DB_PATH` to use a custom path (or `:memory:` for tests).

## Build & Run

Run commands from `src/` (or pass `--manifest-path src/Cargo.toml`):

```powershell
# Format, lint, and test
cargo fmt --all -- --check
cargo clippy --workspace -- -D warnings
cargo test --workspace

# Run overlay (debug)
cargo run -p dexlet-overlay

# Run dashboard directly to a tab
cargo run -p dexlet-ui -- --tab focus

# Optimized release build (LTO, opt-level = "z", stripped, GUI subsystem)
cargo build --release --workspace
```

Release binaries are written to `src/target/release/dexlet-overlay.exe` and `src/target/release/dexlet-ui.exe`.

## Controls

### Overlay (`dexlet-overlay`)
- **Left-Click (≤ 4 px):** Toggle the 6-segment radial action wheel (`FOCUS`, `TASKS`, `NOTES`, `REMIND`, `STATS`, `SLEEP`).
- **Double Left-Click:** Pet reaction (`PetClicked` blissful `u u` eyes + cheek dashes).
- **Left-Click + Drag (> 4 px):** Move Dexlet; snaps flush to nearby screen/taskbar edges and saves position.
- **Right-Click:** Open/focus Dashboard (`Stats`); **Shift + Right-Click** toggles Pomodoro.
- **`Escape`:** Close the radial wheel (or exit when no wheel is open).
- **System Tray:** *Open Dashboard*, *Start / Pause Pomodoro*, *Toggle Sleep*, *Reset Position*, *Quit Dexlet*.

### Dashboard (`dexlet-ui`)
- **Stats:** Today / 7-day screen-time summary, top app, coding share, ranked per-app progress bars.
- **Focus:** Pomodoro countdown (`MM:SS`), `Start Focus` / `Pause` / `Resume` / `Skip` / `Reset`, synced live to the overlay's headphones prop.
- **Tasks:** Keyboard-first To-Do list (`Enter` to add, filter pills, `UP`/`DN`/`DEL`); checking a task triggers Dexlet's `TaskComplete` celebration.
- **Notes:** Multi-note scratchpad with `500 ms` debounced autosave and synchronous flush on tab/note switch or close.
- **Reminders:** Quick offset presets (`+15m`, `+30m`, `+1h`, `+3h`) and recurrence rules (`once`, `daily`, `weekdays`, `hourly_interval:30`).
- **Settings:** Pet name customization, fullscreen auto-hide, idle threshold, Pomodoro presets, break nudge, and Windows login autostart toggle.
