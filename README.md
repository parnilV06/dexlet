# Dexlet

A lightweight, local-first, **zero-GPU** desktop companion and productivity dashboard for Windows 11 built in pure Rust.

## Architecture (Non-Negotiable UI Split)

All Rust code lives inside the 3-crate Cargo workspace at `src/`:

- **`dexlet-core`** (`lib`): Shared SQLite WAL persistence, domain DTOs, locked Aurora palette, Win32 activity/idle/fullscreen tracking (`PlatformTracker`), screen-time `UsageTracker` (excludes `dexlet-overlay.exe` and `dexlet-ui.exe`), monotonic `PomodoroEngine`, `ReminderScheduler`, and **dual-pipe** NDJSON IPC (`\\.\pipe\dexlet-ipc` for overlay, `\\.\pipe\dexlet-ui-ipc` for dashboard).
- **`dexlet-overlay`** (`bin`): Persistent, frameless, transparent, always-on-top mascot rendered 100% on CPU with **`winit` + `softbuffer` + `tiny-skia`**, featuring per-pixel click-through hit-testing with adaptive global cursor polling (fixing the Win32 `WS_EX_TRANSPARENT` deadlock), autonomous blinking/expressions, a 6-segment radial action wheel, first-run onboarding card, single-instance `WakePet` guard, and procedural `32×32` system tray icon.
- **`dexlet-ui`** (`bin`): On-demand, zero-GPU productivity dashboard built with **`cpui` (`0.4.0`) + `cpui-icons` (`0.4.0`)** (native font shaping, caret/selection/clipboard/IME, built-in widgets), spawned by `dexlet-overlay` and closed completely when dismissed (`0 MB` idle RAM).

**Strict V1 Guardrails:** zero GPU APIs or GPU UI toolkits (`wgpu`, `glow`, `eframe`, `egui`, `iced`, OpenGL, DirectX), zero WebView/Electron/Tauri, zero custom `tiny-skia` stroke-glyph widgets in `dexlet-ui`, zero HTTP/telemetry crates.

## Aurora Color Palette

| Token | Hex | Usage |
| :--- | :--- | :--- |
| `MIDNIGHT_ABYSS` | `#061826` | Inner chamfered visor, primary dashboard canvas, text on Aurora Mint buttons |
| `OCEANIC_SLATE` | `#173247` | Elevated cards, sidebar surface, radial wheel wedges |
| `AURORA_MINT` | `#2AEAB9` | Mascot body, eyes, smile, active accents & progress bars |
| `ICE_MINT_MIST` | `#CBEFEB` | Eye highlights, active icons, primary typography |

## Local Data Storage

All data is stored locally in SQLite (WAL mode, `busy_timeout = 3000`, foreign keys enabled):

- **Windows:** `%LOCALAPPDATA%\Dexlet\dexlet.db`
- **Unix:** `$XDG_DATA_HOME/dexlet/dexlet.db` (or `~/.local/share/dexlet/dexlet.db`)
- **Override:** Set `DEXLET_DB_PATH` to use a custom path (or `:memory:` for tests).

## Build & Run

Requires Rust **1.89+** (MSRV for `cpui 0.4.0`). Run commands from `src/` (or pass `--manifest-path src/Cargo.toml`):

```powershell
# Format, lint, test, and verify zero GPU dependencies in dexlet-ui
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo tree -p dexlet-ui

# Run overlay (debug)
cargo run -p dexlet-overlay

# Run dashboard directly to a tab (also accepts legacy aliases: screen_time, pomodoro, todos, notepad)
cargo run -p dexlet-ui -- --tab focus

# Optimized release build (LTO, opt-level = "z", stripped, GUI subsystem, embedded .ico)
cargo build --release --workspace
```

Release binaries are written to `src/target/release/dexlet-overlay.exe` and `src/target/release/dexlet-ui.exe`.

## Controls

### Overlay (`dexlet-overlay`)
- **Left-Click (≤ 4 px):** Toggle the 6-segment radial action wheel (`FOCUS`, `TASKS`, `NOTES`, `REMIND`, `STATS`, `SLEEP`).
- **Double Left-Click:** Pet reaction (`PetClicked` blissful `u u` eyes + cheek dashes).
- **Left-Click + Drag (> 4 px):** Move Dexlet; snaps flush to nearby screen/taskbar edges and saves position.
- **Right-Click:** Open/focus Dashboard (`Stats`); **Shift + Right-Click** toggles Pomodoro.
- **`Escape`:** Close the radial wheel (or exit when closed).
- **System Tray:** *Open Dashboard*, *Start / Pause Pomodoro*, *Toggle Sleep*, *Reset Position*, *Quit Dexlet*.

### Dashboard (`dexlet-ui`)
- **Stats:** `Today` / `7 Days` toggle, KPI cards (`Total Active`, `Top App`, `Coding Share`), scrollable ranked per-app progress bars (excludes Dexlet's own executables).
- **Focus:** Countdown (`MM:SS`), context-aware primary button (`Start Focus` / `Pause` / `Resume`), `Skip` / `Reset`, synced live to the overlay's headphones prop, plus filtered recent sessions.
- **Tasks:** Text input (`Enter` to add), `All` / `Active` / `Done` filter, checkboxes (triggering `TaskComplete`), compact `arrow-up` / `arrow-down` / `trash` icon actions.
- **Notes:** Multi-note tabs, editable title, real `cpui` multiline `textarea` (copy/paste/selection/IME), `500 ms` debounced autosave with synchronous flush on switch/close.
- **Reminders:** Quick offset chips (`+15m`, `+30m`, `+1h`, `+3h`), recurrence selector (`Once`, `Daily`, `Weekdays`, `Every 30m`), `Switch` toggle, and delete button.
- **Settings:** Pet name customization, fullscreen auto-hide, idle threshold (`2m`/`3m`/`5m`/`10m`), Pomodoro presets (`25/5/15`, `45/10/15`, `50/10/20`), break nudge (`Off`/`30m`/`45m`/`60m`), and Windows login autostart toggle.

## Current V1 Status & Pending Items

Implemented: `dexlet-core` (SQLite WAL, tracking with self-exclusion, Pomodoro, reminders, dual-pipe IPC), `dexlet-overlay` (mascot, 13 moods, radial wheel, onboarding, tray, `WS_EX_TRANSPARENT` hit-test fix, single-instance `WakePet` guard), `dexlet-ui` (migrated to `cpui 0.4.0` + `cpui-icons 0.4.0` across all 6 views), embedded multi-res `.ico`, GUI subsystem, and `.github/workflows/ci.yml`.

Pending:
- Full multi-monitor work-area enumeration (currently clamps to primary `SPI_GETWORKAREA`).
- `IpcMessage::SettingsUpdated` live reload in `dexlet-overlay`.
- Formal Windows 11 RAM/CPU/cold-start profiling.
- `.github/workflows/release.yml`, portable ZIP, Inno Setup installer, and MSIX packaging.
