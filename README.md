# Dexlet

A lightweight, local-first, **zero-GPU** desktop companion for Windows 11 built in pure Rust. The pet *is* the interface: click Dexlet and a compact, borderless dark-glass popover opens right above it.

## Architecture (Non-Negotiable UI Split)

All Rust code lives inside the 3-crate Cargo workspace at `src/`:

- **`dexlet-core`** (`lib`): Shared SQLite WAL persistence, domain DTOs, locked Aurora palette, Win32 activity/idle/fullscreen tracking (`PlatformTracker`), screen-time `UsageTracker` (excludes `dexlet-overlay.exe` and `dexlet-ui.exe`), monotonic `PomodoroEngine`, `ReminderScheduler`, and **dual-pipe** NDJSON IPC (`\\.\pipe\dexlet-ipc` for overlay, `\\.\pipe\dexlet-ui-ipc` for popover).
- **`dexlet-overlay`** (`bin`): Persistent, frameless, transparent, always-on-top mascot rendered 100% on CPU with **`winit` + `softbuffer` + `tiny-skia`**. Owns the mascot, the live Focus mini-pill above the pet, the resident `PomodoroEngine`, per-monitor work-area maths, per-pixel click-through hit-testing with global cursor polling (fixing the Win32 `WS_EX_TRANSPARENT` deadlock), single-instance `WakePet` guard, and procedural `32×32` system tray icon.
- **`dexlet-ui`** (`bin`): On-demand, zero-GPU **pet-attached glass popover** built with **`cpui` (`0.4.0`) + `cpui-icons` (`0.4.0`)** (native font shaping, caret/selection/clipboard/IME, built-in widgets). Borderless, transparent, always-on-top, skip-taskbar, non-resizable `392 × 552` window (`368 × 528` panel + `12 px` shadow margin), spawned by `dexlet-overlay`, anchored to the pet, and closed completely when dismissed (`0 MB` idle RAM).

**Strict V1 Guardrails:** zero GPU APIs or GPU UI toolkits (`wgpu`, `glow`, `eframe`, `egui`, `iced`, OpenGL, DirectX), zero WebView/Electron/Tauri, zero custom `tiny-skia` stroke-glyph widgets in `dexlet-ui`, zero HTTP/telemetry crates.

See `docs/UI-REDESIGN.md` for the design study, rendering-stack decision (Path B), popover geometry, tokens, and spring curves.

## Aurora Color Palette

| Token | Hex | Usage |
| :--- | :--- | :--- |
| `MIDNIGHT_ABYSS` | `#061826` | Inner chamfered visor, glass base, text on Aurora Mint buttons |
| `OCEANIC_SLATE` | `#173247` | Elevated surfaces, secondary vector props, popover soft layers |
| `AURORA_MINT` | `#2AEAB9` | Mascot body, eyes, progress arcs/rings, single primary CTA, active checks |
| `ICE_MINT_MIST` | `#CBEFEB` | Eye highlights, primary typography, hairline rim tint |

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

# Run the popover directly on a tab (also accepts legacy aliases: screen_time, pomodoro, todos, notepad)
cargo run -p dexlet-ui -- --tab focus

# Optimized release build (LTO, opt-level = "z", stripped, GUI subsystem, embedded .ico)
cargo build --release --workspace
```

Release binaries are written to `src/target/release/dexlet-overlay.exe` and `src/target/release/dexlet-ui.exe`.

## Controls

### Pet (`dexlet-overlay`)
- **Left-Click (≤ 4 px):** Open the attached glass popover above Dexlet on Focus; click Dexlet again to collapse it (if onboarding is incomplete, opens the first-run onboarding card instead). Clicking the live mini-pill also opens Focus.
- **Double Left-Click:** Pet reaction (`PetClicked` blissful `u u` eyes + cheek dashes).
- **Left-Click + Drag (> 4 px):** Move Dexlet; snaps to nearby work-area edges and saves the position. The open popover follows and re-anchors.
- **Right-Click:** Open the popover on Focus; **Shift + Right-Click** toggles the Focus timer.
- **System Tray:** *Open Dexlet*, *Start / Pause Focus*, *Toggle Sleep*, *Reset Position*, *Quit Dexlet*.

### Glass Popover (`dexlet-ui`)
- **Header:** pet name + live status, Settings gear, Pin (keep open when focus is lost), Close. `Esc`, clicking the pet again, the close button, or clicking outside (when unpinned) collapses the popover back into the pet.
- **Tabs (sliding segmented pill):** `Focus`, `Tasks`, `Notes`, `Remind`, `Stats`, plus the Settings gear in the header. The popover keeps a stable height so tabs never jump.
- **Focus:** big circular ring gauge around crisp tabular `MM:SS`, focus-block dots, one context-aware primary action (`Start Focus` / `Pause` / `Resume`) with quiet `Skip` / `Reset` icon buttons, and filtered Recent Sessions (runs under `10 s` are hidden). While the popover is closed and Focus runs, a live mini-pill with ring + `MM:SS` floats above the pet. The timer keeps running in the resident overlay even when the popover is closed.
- **Tasks:** quick-add input (`Enter`), `All` / `Active` / `Done` filter, rounded Aurora Mint checkboxes (triggering Dexlet's live `TaskComplete` celebration), compact reorder and delete icon actions.
- **Notes:** note pill strip with `+ New`, editable title, real multiline `cpui` editor (selection, copy/paste, caret, IME), word count, `Saved` badge, `500 ms` debounced autosave + synchronous flush on switch/close.
- **Reminders:** quick-add input, offset chips (`+15m`, `+30m`, `+1h`, `+3h`), recurrence selector (`Once`, `Daily`, `Weekdays`, `Every 30m`), human-readable trigger labels (`Today · 15:00`), ON/OFF switches, delete.
- **Stats:** `Today` / `7 Days`, ring gauge for Coding Share, `Total Active` and `Top App` tiles, slim rounded bars for Top Applications with clean names and aligned tabular durations/percentages.
- **Settings:** pet name (24-char cap, `Dex` default), Hide in fullscreen, idle threshold (`2m`/`3m`/`5m`/`10m`), Focus rhythm (`25/5/15`, `45/10/15`, `50/10/20`), Stretch break (`Off`/`30m`/`45m`/`60m`), Motion (`Spring` / `Calm`), Start with Windows autostart. Changes apply live to the overlay via `SettingsUpdated`.

## Current V1 Status & Pending Items

Implemented: `dexlet-core` (SQLite WAL, tracking with self-exclusion, Antigravity IDE coding detection, human app names, Pomodoro, reminders, dual-pipe IPC with popover/settings messages), `dexlet-overlay` (mascot, 13 moods, live mini-pill, multi-monitor work-area clamping, resident Focus timer, tray, `WS_EX_TRANSPARENT` hit-test fix, single-instance `WakePet` guard), `dexlet-ui` (pet-attached borderless glass popover on `cpui 0.4.0` + `cpui-icons 0.4.0` with spring motion and all six views), embedded multi-res `.ico`, GUI subsystem, and `.github/workflows/ci.yml`.

Pending:
- Formal Windows 11 RAM/CPU/cold-start profiling on physical multi-monitor hardware.
- `.github/workflows/release.yml`, portable ZIP, Inno Setup installer, and MSIX packaging.
