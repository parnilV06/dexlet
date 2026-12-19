# V1 Implementation Plan & Status — Dexlet

* **Document Version:** 1.1.0
* **Status:** Source of Truth (Updated for `cpui` migration & V1 reality)
* **Product Name:** Dexlet
* **Workspace Root:** `src/`
* **Related Docs:** `docs/AGENTS.md`, `docs/PRD.md`, `docs/TRD.md`, `docs/HLD.md`, `docs/LLD.md`, `docs/SPECS.md`

---

## Completed Chunks

### Phase 0 — Cargo Workspace & SQLite Foundation (`dexlet-core`) — Done
* **Chunk 0.1:** 3-crate Cargo workspace (`resolver = "2"`, release profile `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`), `CoreError` (`thiserror`), Aurora `palette.rs`, domain DTOs in `models.rs`.
* **Chunk 0.2 & 0.3:** Idempotent SQLite WAL engine (`src/crates/dexlet-core/src/db/{mod.rs,schema.sql}`), 7 tables + `idx_usage_started_at`, typed CRUD (`create_note` / `rename_note` included), and storage unit tests.

### Phase 1 — Domain Engines, OS Tracking & Dual-Pipe IPC (`dexlet-core`) — Done
* **Chunk 1.1:** `PlatformTracker` trait (`win32.rs` / `stub.rs`) and `UsageTracker` (`180 s` idle cutoff, `600 s` deep sleep, `< 3 s` coalescing, coding-app detection, **self-tracking exclusion** for `dexlet-overlay.exe` and `dexlet-ui.exe`).
* **Chunk 1.2:** Monotonic `PomodoroEngine`, `ReminderScheduler` (one-time, `daily`, `weekdays`, `hourly_interval:<mins>`, break nudge), and dual-pipe NDJSON IPC (`DEFAULT_PIPE_NAME = \\.\pipe\dexlet-ipc`, `UI_PIPE_NAME = \\.\pipe\dexlet-ui-ipc`).

### Phase 2 — Transparent Overlay Window & Vector Mascot (`dexlet-overlay`) — Done
* **Chunk 2.1:** Frameless, transparent, always-on-top `winit` + `softbuffer` + `tiny-skia` overlay (`240 × 240` logical px, `with_skip_taskbar(true)`), `SPI_GETWORKAREA` clamping, and `AlphaHitMask`.
* **Chunk 2.2:** Procedural flat 2D mascot (`mascot.rs`) at `(120.0, 188.0)`, `DragController` (`> 4 px` drag threshold, `< 350 ms` double-click, `24 px` edge snapping, anchor persistence).
* **Hit-Test Fix:** Global cursor polling (`30 ms` inside / `100 ms` outside) via `screen_cursor_to_local_logical` and forgiving alpha hit-test (`3.0` logical px padding) resolving the Win32 `WS_EX_TRANSPARENT` `CursorMoved` deadlock.

### Phase 3 — State Machine, Expressions, Radial Wheel, Onboarding & Tray (`dexlet-overlay`) — Done
* **Chunk 3.1:** `PetStateMachine` (13 moods, priority order, blink, cursor glance, micro-anims), `expressions.rs` props, live engine loop, fullscreen auto-hide, and graceful shutdown flush.
* **Chunk 3.2:** 6-segment radial action wheel (`FOCUS`, `TASKS`, `NOTES`, `REMIND`, `STATS`, `SLEEP`), first-run `"NAME YOUR DEXLET:"` onboarding card, procedural `32×32` tray icon, and single-instance `open_or_focus_dashboard` launcher targeting `UI_PIPE_NAME`.

### Phase 4 — On-Demand `cpui` Productivity Dashboard (`dexlet-ui`) — Migrated to `cpui 0.4.0`
* **UI Stack:** Migrated from custom `tiny-skia` stroke glyphs to **`cpui 0.4.0` + `cpui-icons 0.4.0`** (100% CPU, zero GPU, native font shaping, selection, clipboard, IME, built-in widgets).
* **Shell & IPC:** `860 × 580` (min `720 × 480`) Aurora dark theme, `--tab` CLI routing (`stats`, `focus`, `tasks`, `notes`, `reminders`, `settings` + legacy aliases), `IpcServer` on `UI_PIPE_NAME` bridged to `cpui::Waker`, outbound `PomodoroSync` / `TaskComplete` to `DEFAULT_PIPE_NAME`.
* **All 6 Views:** `Stats` (Today / 7 Days, KPIs, ranked bars), `Focus` (context-aware primary button, filtered recent sessions), `Tasks` (input, filters, checkboxes, compact icon actions), `Notes` (note strip, title, real multiline `textarea`, `500 ms` debounced autosave + close/switch flush), `Reminders` (presets, repeat rules, switches, trash), `Settings` (pet name, switches, segmented presets, Windows login autostart registry helper).

### Phase 5 (Partial) — Packaging Polish & CI — Done
* `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` on both binaries.
* Procedural multi-resolution `.ico` (`16×16`, `32×32`, `48×48`, `256×256`) + version metadata embedded via `build.rs` + `winresource`.
* Single-instance `WakePet` startup guard on `dexlet-overlay`.
* `.github/workflows/ci.yml` (`windows-latest`: `fmt`, `clippy -D warnings`, `test`, `build --release`).
* Updated `README.md`.

---

## Remaining Pending Work (Honest V1 Backlog)

1. **Multi-monitor work-area enumeration:** Replace primary-only `SPI_GETWORKAREA` clamping with per-monitor bounds enumeration (`EnumDisplayMonitors` / `MonitorFromPoint`) for full multi-display disconnect/reconnect resilience.
2. **Live settings reload IPC:** Implement `IpcMessage::SettingsUpdated` so saving settings in `dexlet-ui` reloads `idle_threshold_secs`, `hide_in_fullscreen`, and Pomodoro defaults inside a running `dexlet-overlay` without restarting.
3. **Formal Windows 11 performance profiling:** Measure release `dexlet-overlay.exe` steady-state RSS (`< 15 MB`), `0%` GPU engine, `< 0.5%` idle CPU, and `dexlet-ui.exe` cold start (`< 100 ms`).
4. **Release automation:** Add `.github/workflows/release.yml` for tag-triggered builds, portable ZIP bundling, and SHA-256 checksums.
5. **Windows installers & distribution:** Portable ZIP, Inno Setup / WiX installer, and MSIX (Microsoft Store) manifest + storefront assets (`PRIVACY.md`, `LICENSE`, `winget` manifest).
