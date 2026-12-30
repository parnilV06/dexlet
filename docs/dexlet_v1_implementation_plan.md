# V1 Implementation Plan & Status — Dexlet

* **Document Version:** 1.3.0
* **Status:** v1.0.0 Launch Ready (Source of Truth)
* **Product Name:** Dexlet
* **License:** Apache-2.0
* **Workspace Root:** `src/`
* **Related Docs:** `docs/AGENTS.md`, `docs/PRD.md`, `docs/TRD.md`, `docs/HLD.md`, `docs/LLD.md`, `docs/SPECS.md`, `docs/UI-REDESIGN.md`

---

## Completed Chunks

### Phase 0 — Cargo Workspace & SQLite Foundation (`dexlet-core`) — Done
* **Chunk 0.1:** 3-crate Cargo workspace (`resolver = "2"`, release profile `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`), `CoreError` (`thiserror`), Aurora `palette.rs`, domain DTOs in `models.rs` (incl. `PomodoroCommand`, `DashboardTab` slugs).
* **Chunk 0.2 & 0.3:** Idempotent SQLite WAL engine (`src/crates/dexlet-core/src/db/{mod.rs,schema.sql}`), 7 tables + `idx_usage_started_at`, typed CRUD (`create_note` / `rename_note` included), and storage unit tests.

### Phase 1 — Domain Engines, OS Tracking & Dual-Pipe IPC (`dexlet-core`) — Done
* **Chunk 1.1:** `PlatformTracker` trait (`win32.rs` / `stub.rs`) and `UsageTracker` (`180 s` idle cutoff, `600 s` deep sleep, `< 3 s` coalescing, tolerant coding-app detection incl. `antigravity.exe` / `antigravityide.exe` / `zed.exe` / `sublime_text.exe`, human-readable app names, **self-tracking exclusion** for `dexlet-overlay.exe` and `dexlet-ui.exe`). `daily_usage_summary` also post-filters self rows, polishes display names, and merges duplicates.
* **Chunk 1.2:** Monotonic `PomodoroEngine`, `ReminderScheduler` (one-time, `daily`, `weekdays`, `hourly_interval:<mins>`, break nudge), and dual-pipe NDJSON IPC (`DEFAULT_PIPE_NAME = \\.\pipe\dexlet-ipc`, `UI_PIPE_NAME = \\.\pipe\dexlet-ui-ipc`) with `OpenPopover`, `ClosePopover`, `OpenOnboarding`, `SettingsUpdated`, `PomodoroCommand`, `PomodoroSync`, `TogglePomodoro`.

### Phase 2 — Transparent Overlay Window & Vector Mascot (`dexlet-overlay`) — Done
* **Chunk 2.1:** Frameless, transparent, always-on-top `winit` + `softbuffer` + `tiny-skia` overlay (`240 × 240` logical px, `with_skip_taskbar(true)`), multi-monitor work-area enumeration (`EnumDisplayMonitors` + `GetMonitorInfoW`) and clamping.
* **Chunk 2.2:** Procedural flat 2D mascot (`mascot.rs`) at `(120.0, 188.0)`, `DragController` (`> 4 px` drag threshold, `< 350 ms` double-click, `24 px` edge snapping, anchor persistence).
* **Hit-Test Fix:** Global cursor polling (`30 ms` inside / `100 ms` outside) via `screen_cursor_to_local_logical` and forgiving alpha hit-test (`3.0` logical px padding) resolving the Win32 `WS_EX_TRANSPARENT` `CursorMoved` deadlock.

### Phase 3 — State Machine, Mini-Pill, Anchoring & Tray (`dexlet-overlay`) — Done
* **Chunk 3.1:** `PetStateMachine` (13 moods, priority order, blink, cursor glance, micro-anims), `expressions.rs` props, live engine loop, fullscreen auto-hide, live settings reload on `SettingsUpdated`, and graceful shutdown flush.
* **Chunk 3.2:** Live Focus mini-pill (`render/pill.rs`: mint ring gauge + seven-segment `MM:SS` above the pet while Focus runs and the popover is closed), resident `PomodoroEngine` ownership with `PomodoroSync` broadcast to the popover, edge-aware `popover_placement` + `work_area_for_point`, procedural `32×32` tray icon (*Open Dexlet*, *Start / Pause Focus*, *Toggle Sleep*, *Reset Position*, *Quit Dexlet*).
* The 6-segment radial wheel, overlay onboarding card, and overlay stroke glyphs were removed.

### Phase 4 — Pet-Attached Glass Popover (`dexlet-ui`) — Done
* **UI Stack:** **`cpui 0.4.0` + `cpui-icons 0.4.0`** (100% CPU, zero GPU, native font shaping, selection, clipboard, IME, built-in widgets). No custom `tiny-skia` widgets.
* **Shell & IPC:** borderless, transparent, always-on-top, skip-taskbar, non-resizable `392 × 552` popover (`368 × 528` panel, `12 px` shadow margin, radius `20`), positioned relative to the pet from `--dx/--dy/--work-w/--work-h`; `--tab` CLI routing (`focus`, `tasks`, `notes`, `reminders`, `stats`, `settings` + legacy aliases; default `focus`), `--onboarding`, `--start-focus`. `IpcServer` on `UI_PIPE_NAME` bridged to `cpui::Waker`; outbound `PomodoroCommand`, `TriggerReaction`, `SettingsUpdated`, `ClosePopover` to `DEFAULT_PIPE_NAME`.
* **Motion & Dismissal:** pure interruptible spring (`spring.rs`), Fast/Slow wake modes, pin toggle, focus-loss/Esc/ClosePopover collapse with exit animation, `Motion: Spring / Calm`.
* **All 6 Views:** `Focus` (ring gauge + tabular `MM:SS` + block dots + single context-aware CTA + filtered recent sessions), `Tasks` (input, filters, mint checkboxes, reorder/delete icons, TaskComplete celebration), `Notes` (note strip, title, real multiline `textarea`, word count, `500 ms` debounced autosave + flush), `Reminders` (offset chips, repeat rules, human-readable labels, switches), `Stats` (ring gauge coding share, tiles, slim bars with clean names), `Settings` (pet name, fullscreen, idle threshold, Focus rhythm, Stretch break, Motion, autostart) — the last two with no clipped rows.

### Phase 5 — Launch Packaging, Docs & CI — Done
* `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` on both binaries.
* Workspace bumped to `1.0.0`, licensed under `Apache-2.0`, with `LICENSE`, `NOTICE`, `PRIVACY.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, and `SECURITY.md`.
* Procedural multi-resolution `.ico` (`16×16`, `32×32`, `48×48`, `256×256`) + `1.0.0` version/copyright metadata embedded via `build.rs` + `winresource`.
* Single-instance `WakePet` startup guard on `dexlet-overlay`.
* MSIX package-identity detection (`GetCurrentPackageFullName`) in `dexlet-ui/src/autostart.rs` so raw `HKCU\...\Run` writes are skipped safely inside packaged builds.
* `.github/workflows/ci.yml` (`windows-latest`: `fmt`, `clippy -D warnings`, `test`, `build --release`) and `.github/workflows/release.yml` (tag-triggered draft release with portable ZIP, Inno Setup 7 installer, and `SHA256SUMS.txt`).
* `packaging/windows/` (`installer.iss`, `AppxManifest.xml`, `generate-msix-assets.py`, `pack-msix.ps1`, `STORE-CHECKLIST.md`) and `packaging/winget/README.md`.
* Launch-ready `README.md`, `assets/` vector logo/banner, and `website/` `/privacy` page.

---

## Remaining Post-Code Launch Items

1. **Live Windows 11 validation:** Verify popover anchoring, click-through, keyboard input, and DPI scaling on physical 100% / 125% / 150% displays and a multi-monitor setup.
2. **Idle footprint (measured on Windows 11 Task Manager, `dexlet-ui.exe` closed):** **`6.3 MB` RAM**, **`0.1%` CPU**, **`0 MB/s` disk**, **`0 Mbps` network**, **`0%` GPU**. Cold-start timing for `dexlet-ui.exe` (`< 100 ms`) remains optional post-launch profiling.
3. **Store & release publishing:** Drop real captures into `assets/`, replace Partner Center identity placeholders in `packaging/windows/AppxManifest.xml`, run `pack-msix.ps1` + WACK, publish `website/` (`/privacy`), and push tag `v1.0.0`.
