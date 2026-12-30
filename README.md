# Dexlet

A lightweight, local-first, **zero-GPU** desktop companion for Windows 11 built in pure Rust. The pet *is* the interface: click Dexlet and a compact, borderless dark-glass popover opens right above it.

## Architecture (Non-Negotiable UI Split)

All Rust code lives inside the 3-crate Cargo workspace at `src/`:

- **`dexlet-core`** (`lib`): Shared SQLite WAL persistence, domain DTOs, locked Aurora palette, Win32 activity/idle/fullscreen tracking (`PlatformTracker`), screen-time `UsageTracker` (excludes `dexlet-overlay.exe` and `dexlet-ui.exe`), monotonic `PomodoroEngine`, `ReminderScheduler`, and **dual-pipe** NDJSON IPC (`\\.\pipe\dexlet-ipc` for overlay, `\\.\pipe\dexlet-ui-ipc` for popover).
- **`dexlet-overlay`** (`bin`): Persistent, frameless, transparent, always-on-top mascot rendered 100% on CPU with **`winit` + `softbuffer` + `tiny-skia`** (plus pure-CPU `ab_glyph` for crisp reminder toast text and a pure-Rust `24 kHz` WAV micro-sound synthesizer via Win32 `PlaySoundW`). Owns the mascot, the live Focus mini-pill above the pet, the reminder toast pill, personality-scaled idle micro-expressions and signature roam tricks (`Glide`, `Peek-a-Boo`, `Sky Loop`), the resident `PomodoroEngine`, per-monitor work-area maths, per-pixel click-through hit-testing with global cursor polling (fixing the Win32 `WS_EX_TRANSPARENT` deadlock), single-instance `WakePet` guard, procedural `32×32` system tray icon, the global show/hide hotkey (`Ctrl+Alt+D` by default on a dedicated Win32 message thread), a visibility state machine, strict true-fullscreen detection (maximized/borderless desktop apps never hide Dexlet), and `HWND_TOPMOST` keep-alive while visible.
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
cargo run -p dexlet-ui -- --tab stats   # default tab is stats; also focus, tasks, notes, reminders, settings

# Optimized release build (LTO, opt-level = "z", stripped, GUI subsystem, embedded .ico)
cargo build --release --workspace
```

Release binaries are written to `src/target/release/dexlet-overlay.exe` and `src/target/release/dexlet-ui.exe`.

## Controls

### Pet (`dexlet-overlay`)
- **Left-Click (≤ 4 px):** Open the attached glass popover above Dexlet on **Stats** (the primary default screen); click Dexlet again to collapse it (if onboarding is incomplete, opens the first-run onboarding card instead). Clicking the live Pomodoro mini-pill while a timer runs jumps straight to **Focus**.
- **Reminder Toasts:** When a reminder fires, a pill appears above the pet (below it near the top of the screen) with the title, schedule, and `Done` / `+5m` / `×` buttons. It stays for `25 s`, pauses while hovered, queues later reminders behind a `+N` badge, and never takes focus. The mascot reacts with the reminder's style (`General`, `Water`, or `Break`).
- **Ambient Life & Tricks:** Dexlet plays unmistakable personality-scaled idle expressions (`2.4–3.6 s` holds: happy vibe with rising music notes, curious tilt with `?`, wink + blush + heart, double-hop + sparkles, visor sweep + star flare, wide-eye look-around, big stretch + yawn, sleepy nod + `z`) during normal desktop work whenever awake and unobstructed. Configurable signature tricks (**Desktop Glide**, **Peek-a-Boo Dip**, and **Sky Loop**) rotate non-repeatingly on your chosen cadence (`10 / 20 / 30 / 60 min`, scaled by personality, floored at `5 min`), never modify the saved anchor, and cancel cleanly for the popover, Focus, Calm mode, fullscreen, or clicks.
- **Procedural Micro-Sounds:** Pure-Rust in-memory `24 kHz` 16-bit PCM WAV cues played asynchronously via Win32 `PlaySoundW` (zero bundled audio files, zero heavy audio crates): `TaskComplete`, `NoteAdded`, `ReminderGeneral`, `ReminderWater` droplet bloop, `ReminderBreak` singing-bowl fifth, `Glide` shimmer whoosh, `FocusComplete` arpeggio, and `PetPlayful` double-click chirp. Toggle and volume (`0–100%`, default `45%`) live in Settings; passive cues auto-mute in Focus, sleep, hidden, fullscreen, and `Serious` mode.
- **Double Left-Click:** Pet reaction (`PetClicked` blissful `u u` eyes + cheek dashes).
- **Left-Click + Drag (> 4 px):** Move Dexlet; snaps to nearby work-area edges and saves the position. The open popover follows and re-anchors.
- **Right-Click:** Open the popover on Stats; **Shift + Right-Click** toggles the Focus timer.
- **Global Hotkey (`Ctrl+Alt+D` by default):** If Dexlet is visible, hide the mascot (and collapse the popover) into the background while tracking, Focus, and reminders keep running. If Dexlet is hidden (tucked away or suppressed by a fullscreen game/video), summon it on top (`HWND_TOPMOST`) immediately; exiting fullscreen clears the summon override. Configurable in Settings: `Ctrl+Alt+D`, `Ctrl+Alt+Space`, `Alt+Shift+D`, `Ctrl+Shift+X`, `Off`.
- **System Tray:** *Open Dexlet* (Stats popover), *Show / Hide Dexlet (Ctrl+Alt+D)* (matches the active shortcut), *Start / Pause Focus*, *Toggle Sleep*, *Reset Position*, *Quit Dexlet*.

### Glass Popover (`dexlet-ui`)
- **Header:** pet name + live status, Settings gear, Pin (keep open when focus is lost), Close. `Esc`, clicking the pet again, the close button, or clicking outside (when unpinned) collapses the popover back into the pet.
- **Tabs (sliding segmented pill):** `Stats`, `Focus`, `Tasks`, `Notes`, `Remind`, plus the Settings gear in the header. **Stats** is the first tab and the default screen. The popover keeps a stable height so tabs never jump.
- **Focus:** big circular ring gauge around crisp tabular `MM:SS`, focus-block dots, one context-aware primary action (`Start Focus` / `Pause` / `Resume`) with quiet `Skip` / `Reset` icon buttons, and filtered Recent Sessions (runs under `10 s` are hidden). While the popover is closed and Focus runs, a live mini-pill with ring + `MM:SS` floats above the pet. The timer keeps running in the resident overlay even when the popover is closed.
- **Tasks:** quick-add input (`Enter`), `All` / `Active` / `Done` filter, rounded Aurora Mint checkboxes (triggering Dexlet's live `TaskComplete` celebration), compact reorder and delete icon actions.
- **Notes:** clear **List ↔ Editor** workflow. The list shows every saved note with title, one-line body snippet, relative updated time (`Just now`, `Today`, `2d ago`), `+ New note`, and a delete icon. Clicking a note opens the editor with `‹ Notes (N)` back button, `+ New`, delete, crisp title input, real multiline `cpui` editor (selection, copy/paste, caret, IME), word count, `Saved` / `Saving...` indicator, and `500 ms` debounced autosave + synchronous flush on back/switch/tab-change/close. Deleting the last note falls back to an empty list without an invalid selection.
- **Reminders:** 3-mode composer (`In` | `At time` | `Every`) with a live plain-English preview (`Today · 1:00 PM · Once`, `Tomorrow · 1:00 PM · Daily`, `Every 1 hr · Next at 4:26 PM`) and inline validation. `In` uses offset chips (`+15m`, `+30m`, `+1h`, `+3h`) + repeat; `At time` accepts 24-hour and 12-hour input (`13:00`, `1:00 PM`, `1:30pm`, `9:05 am`) with quick chips (`9:00 AM`, `1:00 PM`, `6:00 PM`) and rolls past times to tomorrow; `Every` uses preset chips (`1m`, `15m`, `30m`, `1h`, `2h`) or a custom value with `min` / `hr` and stores `hourly_interval:<mins>`. Pick a `Style` (`General` / `Water` / `Break`). Rows show a style icon, title, clear next trigger, humanized repeat badge (`Every 1 hr`, `Daily`, `Once`), ON/OFF switch, edit pencil (loads into the composer with `Save` / `Cancel`), and delete. Fresh and upgraded databases start with `Drink water` (hourly, first at +1 hr) and `Take a break` (hourly, first at +30 min); while an enabled Break reminder exists, the legacy Stretch break nudge does not double-fire.
- **Stats:** `Today` / `7 Days`, ring gauge for Coding Share, `Total Active` and `Top App` tiles, slim rounded bars for Top Applications with clean names and aligned tabular durations/percentages.
- **Settings:** grouped scrollable view covering **Companion** (pet name, personality `Serious | Balanced | Playful`), **Sound** (micro-sounds toggle, `25% | 50% | 75% | 100%` volume + chime test), **Motion & Tricks** (`Spring | Calm`, Idle roaming, `Glide / trick cadence` `10m | 20m | 30m | 60m`), **Behavior & Timers** (hide in fullscreen, idle threshold, Focus rhythm, Stretch break nudge, global hotkey presets, Start with Windows), and **Preview** (`Water`, `Break`, `Glide`, `Peek`, `Loop`). Changes apply live via `SettingsUpdated`.

## Current V1 Status & Pending Items

Implemented: `dexlet-core` (SQLite WAL schema v2, tracking with self-exclusion, Antigravity IDE coding detection, human app names, Pomodoro, reminders with `kind` + default Water/Break seeding + 1/60/120-minute intervals, dual-pipe IPC with popover/settings/hotkey-status/reminders-updated/preview messages, `ToggleHotkey` and `idle_roam_enabled` settings, strict fullscreen classifier), `dexlet-overlay` (mascot with 15 moods, live mini-pill, visible reminder toast pill with real Segoe UI text and `Done`/`+5m`/`×`, idle micro-actions, Desktop Glide, multi-monitor work-area clamping, resident Focus timer, tray with Show / Hide item, `WS_EX_TRANSPARENT` hit-test fix, single-instance `WakePet` guard, global `Ctrl+Alt+D` hotkey on a dedicated Win32 message thread, visibility state machine with summon-over-fullscreen, `HWND_TOPMOST` keep-alive), `dexlet-ui` (pet-attached borderless glass popover on `cpui 0.4.0` + `cpui-icons 0.4.0` with spring motion, Stats-first tabs, List/Editor Notes, 3-mode Reminders composer with Style and Edit, Settings with Idle roaming and Preview, and all six views), embedded multi-res `.ico`, GUI subsystem, and `.github/workflows/ci.yml`.

Pending:
- Formal Windows 11 RAM/CPU/cold-start profiling on physical multi-monitor hardware.
- `.github/workflows/release.yml`, portable ZIP, Inno Setup installer, and MSIX packaging.
