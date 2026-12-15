# V1 Implementation Plan — Dexlet

* **Document Version:** 1.0.0
* **Status:** Source of Truth (Master Execution Blueprint)
* **Product Name:** Dexlet
* **Workspace Root:** `src/`
* **Related Docs:** `AGENTS.md`, `docs/PRD.md`, `docs/TRD.md`, `docs/HLD.md`, `docs/LLD.md`, `docs/V1-SPECS.md`

---

## How to Execute This Plan (AI Agent Workflow)

This document is structured into **7 Phases** (Phase 0 through Phase 6), broken down into **actionable Chunks** (e.g., `Chunk 0.1`, `Chunk 0.2`).

1. **One Chunk at a Time:** Assign exactly one chunk per AI agent session (Antigravity, Claude Code, etc.).
2. **Mandatory Context:** Always instruct the agent to read `AGENTS.md` and the relevant sections of `docs/LLD.md` and `docs/V1-SPECS.md` before writing code.
3. **Verification Gate:** A chunk is **not complete** until its Verification Gate passes with zero warnings (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` executed from `src/`).

---

## Phase 0 — Cargo Workspace & SQLite Foundation (`dexlet-core`)
*Goal: Establish the 3-crate Rust workspace, shared Aurora palette, error types, and a fully tested SQLite WAL persistence layer.*

### Chunk 0.1 — Cargo Workspace & Crate Skeletons
* **Files:** `src/Cargo.toml`, `src/crates/dexlet-core/{Cargo.toml,src/lib.rs,src/error.rs,src/palette.rs,src/models.rs}`, `src/crates/dexlet-overlay/{Cargo.toml,src/main.rs}`, `src/crates/dexlet-ui/{Cargo.toml,src/main.rs}`.
* **Tasks:**
  * Initialize the Cargo workspace (`resolver = "2"`, edition `2021`) with the optimized `[profile.release]` (`opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`).
  * Enforce unidirectional dependencies (`dexlet-overlay` and `dexlet-ui` depend only on `dexlet-core`).
  * Implement `CoreError` (`thiserror`), locked Aurora palette constants (`#061826`, `#173247`, `#2AEAB9`, `#CBEFEB`), and domain DTOs in `models.rs`.
* **Verification Gate:** `cargo check --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` pass cleanly.

### Chunk 0.2 — SQLite WAL Engine & Schema Migrations
* **Files:** `src/crates/dexlet-core/src/db/schema.sql`, `src/crates/dexlet-core/src/db/mod.rs`.
* **Tasks:**
  * Write the idempotent V1 DDL from `docs/LLD.md` (`pet_profile`, `settings`, `app_usage_sessions`, `pomodoro_sessions`, `todos`, `notes`, `reminders`).
  * Implement `Storage::open_default()` (resolving `%LOCALAPPDATA%\Dexlet\dexlet.db` or `DEXLET_DB_PATH`) and `Storage::open_in_memory()`.
  * Apply mandatory pragmas on every connection (`WAL`, `synchronous = NORMAL`, `foreign_keys = ON`, `busy_timeout = 3000`) and run `PRAGMA user_version` migration checks.
* **Verification Gate:** Unit tests verify WAL pragma activation, foreign key enforcement, and idempotent double-migration on a temporary SQLite file.

### Chunk 0.3 — Typed CRUD Queries & Unit Tests
* **Files:** `src/crates/dexlet-core/src/db/queries.rs`.
* **Tasks:**
  * Implement typed CRUD methods for `pet_profile`, `settings`, `app_usage_sessions` (insert + daily rollup), `pomodoro_sessions`, `todos`, `notes` (get-or-create default note + save), and `reminders`.
  * Write unit tests covering every CRUD roundtrip, empty-state defaults, and daily usage aggregation.
* **Verification Gate:** `cargo test -p dexlet-core` passes 100% of storage tests with zero `.unwrap()` in non-test code.

---

## Phase 1 — Domain Engines, OS Tracking & Local IPC (`dexlet-core`)
*Goal: Build all core business logic, Windows 11 activity tracking, timers, reminders, and local Named Pipe IPC.*

### Chunk 1.1 — Platform Abstraction & Win32 Tracker
* **Files:** `src/crates/dexlet-core/src/platform/{mod.rs,win32.rs,stub.rs}`.
* **Tasks:**
  * Define `PlatformTracker` trait and `ActiveWindowInfo` struct.
  * Implement `#[cfg(windows)]` `Win32Tracker` using `GetForegroundWindow`, `GetWindowThreadProcessId`, `QueryFullProcessImageNameW`, `GetLastInputInfo`, `GetCursorPos`, and fullscreen monitor-rect detection (excluding `Progman`/`WorkerW`).
  * Implement `#[cfg(not(windows))]` `StubTracker` so the workspace compiles cleanly on non-Windows environments.
* **Verification Gate:** Workspace compiles cleanly; manual smoke test on Windows prints active executable name and idle seconds accurately.

### Chunk 1.2 — Screen-Time Usage Tracker & Idle Cutoff
* **Files:** `src/crates/dexlet-core/src/tracker.rs`.
* **Tasks:**
  * Implement `UsageTracker` with `180 s` configurable idle cutoff, `< 3 s` Alt-Tab noise coalescing, `30 s` periodic SQLite checkpointing, and `CodingMode` dev-tool detection.
  * Add mock `PlatformTracker` unit tests verifying idle pauses, short-switch discarding, and session flushing on shutdown.
* **Verification Gate:** `cargo test -p dexlet-core` passes all tracker state-transition tests.

### Chunk 1.3 — Pomodoro Engine & Reminder Scheduler
* **Files:** `src/crates/dexlet-core/src/pomodoro.rs`, `src/crates/dexlet-core/src/reminders.rs`.
* **Tasks:**
  * Implement `PomodoroEngine` using monotonic `std::time::Instant` (Focus `25m`, Short Break `5m`, Long Break `15m` every 4 blocks, pause/resume/skip/reset).
  * Implement `ReminderScheduler` supporting one-time, `daily`, `weekdays`, and `hourly_interval:<mins>` rules evaluated against `chrono::Local::now()`.
* **Verification Gate:** Unit tests verify Pomodoro phase rollovers, pause/resume drift safety, and all 4 reminder recurrence rules.

### Chunk 1.4 — Local IPC Protocol & Named Pipe Transport
* **Files:** `src/crates/dexlet-core/src/ipc.rs`.
* **Tasks:**
  * Define `DashboardTab`, `PetReaction`, and `IpcMessage` (`serde` tagged NDJSON).
  * Implement local transport (`\\.\pipe\dexlet-ipc` on Windows, Unix socket fallback) with `16 KB` max frame size and `<= 250 ms` client timeout.
* **Verification Gate:** Integration test spawns a local IPC listener thread, sends `TriggerReaction(TaskComplete)` and `FocusTab(Todos)`, and verifies clean roundtrip + graceful timeout when server is absent.

---

## Phase 2 — Transparent Overlay Window & Vector Mascot (`dexlet-overlay`)
*Goal: Put the finalized flat 2D vector Dexlet mascot on the Windows 11 desktop with zero GPU usage and per-pixel click-through.*

### Chunk 2.1 — Frameless Transparent `winit` + `softbuffer` Bootstrap
* **Files:** `src/crates/dexlet-overlay/src/main.rs`, `src/crates/dexlet-overlay/src/events.rs`.
* **Tasks:**
  * Create a borderless, transparent, always-on-top `winit` window (`240 x 240` logical px, `WS_EX_TOOLWINDOW` so it stays out of Alt-Tab/taskbar).
  * Wire `softbuffer` CPU pixel presentation with strict dirty-flag redraws (no 60 FPS spin-loop) and HiDPI `scale_factor()` support.
* **Verification Gate:** Transparent overlay window launches on Windows 11 with `0%` GPU usage and `< 10 MB` baseline RAM.

### Chunk 2.2 — Procedural `tiny-skia` Master Mascot Renderer
* **Files:** `src/crates/dexlet-overlay/src/render/{mod.rs,mascot.rs}`.
* **Tasks:**
  * Rasterize the finalized Dexlet vector geometry using `tiny_skia::PathBuilder`: flat-bottomed, flat-topped rounded hexagon (`#2AEAB9`), inset chamfered hexagonal visor (`#061826`), vertical pill eyes with `#CBEFEB` corner pixel highlights, smile, and twin 4-point diamond spark antennae.
  * Position mascot at `(120.0, 186.0)` logical px (`56 x 52` px).
* **Verification Gate:** Visual inspection on Windows 11 confirms razor-sharp flat 2D vector edges matching `design/desklet-main-vector.svg` at 100%, 125%, and 150% DPI scaling.

### Chunk 2.3 — Per-Pixel Hit-Testing, Drag & Edge Snapping
* **Files:** `src/crates/dexlet-overlay/src/hit_test.rs`.
* **Tasks:**
  * Build alpha-channel `HitMask` (`alpha >= 16`) from `tiny-skia`'s `Pixmap` and toggle `window.set_cursor_hittest()` dynamically.
  * Implement left-click drag (`> 4 px` threshold), smooth window repositioning, taskbar/screen-edge snapping on release, SQLite `(anchor_x, anchor_y)` persistence, and multi-monitor bounds clamping on startup.
* **Verification Gate:** Clicks outside the hexagon pass straight through to desktop icons; dragging snaps cleanly to the taskbar edge and restores position after restart.

---

## Phase 3 — Reactive State Machine, Expressions, Radial Wheel & Onboarding (`dexlet-overlay`)
*Goal: Bring Dexlet to life with all expressions, the 6-segment radial action wheel, onboarding, and background tracking.*

### Chunk 3.1 — `PetStateMachine` & Priority Resolution
* **Files:** `src/crates/dexlet-overlay/src/pet.rs`.
* **Tasks:**
  * Implement `PetStateMachine` with the exact 7-tier priority order from `docs/V1-SPECS.md`.
  * Implement randomized natural blink (`3–5 s`, `120 ms` squash), clamped cursor glance (`±3.5 px` X, `±2.0 px` Y), autonomous micro-animations (`120–240 s`), and transient reaction expiry timers.
* **Verification Gate:** Unit tests verify priority overrides (e.g., `TaskComplete` overrides `CodingMode`; `RadialMenuOpen` overrides all).

### Chunk 3.2 — Procedural Expressions & Contextual Props
* **Files:** `src/crates/dexlet-overlay/src/render/expressions.rs`.
* **Tasks:**
  * Implement all eye/mouth morphs (`NeutralIdle`, `Blink`, `Drowsy`, `Sleep` + `z Z z`, `TaskComplete` `^ ^` + sparkles, `PetClicked` `u u` + cheeks, `ReminderPing`, `SkepticalCheck`, `OverdueAlert` `X X`).
  * Implement contextual vector props (`PomodoroFocus` `#173247`/`#CBEFEB` over-ear headphones, `DeepFlow` glow, `BreakHydration` droplet/mug, `CodingMode` visor glint, `LateNightOwl` crescent moon).
* **Verification Gate:** Debug keybind or test harness cycles through every expression and prop cleanly with zero visual clipping.

### Chunk 3.3 — 6-Segment Radial Action Wheel
* **Files:** `src/crates/dexlet-overlay/src/render/radial_wheel.rs`, `src/crates/dexlet-overlay/src/hit_test.rs`.
* **Tasks:**
  * Render the 6-segment translucent `OCEANIC_SLATE` (`#173247`) radial ring (`R_in = 36 px`, `R_out = 104 px`) with `1 px` hairline borders, vector icons, labels, and `#2AEAB9` hover highlight.
  * Wire sector hit-testing (`0`: Pomodoro, `1`: To-Do, `2`: Notepad, `3`: Reminders, `4`: Sleep/Hide, `5`: Screen Time).
  * Clicking utility slices spawns `dexlet-ui --tab <tab>` (or sends IPC `FocusTab` if already running); `Esc` or outside click closes the wheel.
* **Verification Gate:** Single left-click toggles wheel; hovering highlights each slice accurately; clicking `Sleep / Hide` transitions Dexlet to sleep without spawning `dexlet-ui`.

### Chunk 3.4 — First-Run Onboarding, System Tray & Background Worker
* **Files:** `src/crates/dexlet-overlay/src/onboarding.rs`, `src/crates/dexlet-overlay/src/tray.rs`, `src/crates/dexlet-overlay/src/main.rs`.
* **Tasks:**
  * Implement first-run `"Name your Dexlet:"` floating prompt (max 24 chars, trim, default `"Dex"`).
  * Register `16x16` Aurora Mint hexagon system tray icon (*Open Dashboard*, *Wake / Show*, *Start/Pause Pomodoro*, *Quit*).
  * Wire the background worker thread (1 Hz `UsageTracker` + `PomodoroEngine` + 5 s `ReminderScheduler` + fullscreen auto-hide + IPC server) pushing `OverlayEvent` to `EventLoopProxy`, plus graceful shutdown flushing SQLite on `SIGINT`/`SIGTERM`/`WM_CLOSE`.
* **Verification Gate:** Fresh DB triggers onboarding; system tray wakes/quits cleanly; closing overlay flushes active screen-time session to SQLite.

---

## Phase 4 — On-Demand CPU-Rendered Productivity Dashboard (`dexlet-ui`)
*Goal: Build the fast, zero-idle-RAM `cpui` dashboard synced live with `dexlet-overlay`.*

### Chunk 4.1 — `cpui` Dashboard Shell, CLI Routing & IPC Client
* **Files:** `src/crates/dexlet-ui/src/{main.rs,state.rs,views/mod.rs}`.
* **Tasks:**
  * Parse `--tab <screen_time|pomodoro|todos|notepad|reminders|settings>` CLI argument.
  * Build the Aurora-themed `cpui` window with left/top tab navigation and clean process exit (`exit(0)`) on window close.
  * Wire `Storage::open_default()` and the fire-and-forget IPC client helper.
* **Verification Gate:** `dexlet-ui --tab todos` opens directly to the To-Do tab in `< 100 ms` and drops to `0 MB` RAM when closed.

### Chunk 4.2 — Screen Time Analytics & Pomodoro Views
* **Files:** `src/crates/dexlet-ui/src/views/{screen_time.rs,pomodoro.rs}`.
* **Tasks:**
  * **Screen Time:** Display today's total active time (`Xh Ym`), sorted horizontal per-app bar breakdown, and 7-day daily summary from SQLite.
  * **Pomodoro:** Live countdown display, Start / Pause / Skip / Reset controls, and session log; dispatches `IpcMessage::PomodoroSync` to `dexlet-overlay` on state change.
* **Verification Gate:** Starting Pomodoro in `dexlet-ui` immediately equips Dexlet's `PomodoroFocus` headphones on `dexlet-overlay`.

### Chunk 4.3 — Quick To-Do & Auto-Saving Scratchpad Notepad
* **Files:** `src/crates/dexlet-ui/src/views/{todos.rs,notes.rs}`.
* **Tasks:**
  * **To-Do:** Keyboard-first task creation (`Enter`), completion toggle, and delete. Toggling complete commits to SQLite and dispatches `IpcMessage::TriggerReaction(PetReaction::TaskComplete)`.
  * **Notepad:** Loads default `Quick Note`, auto-saves with `500 ms` debounce after last keystroke, and flushes synchronously on window close.
* **Verification Gate:** Checking off a task triggers Dexlet's celebratory `^ ^` animation in real time; closing immediately after typing a note preserves the text on reopen.

### Chunk 4.4 — Reminders Manager & Settings Views
* **Files:** `src/crates/dexlet-ui/src/views/{reminders.rs,settings.rs}`.
* **Tasks:**
  * **Reminders:** Create, toggle, and delete one-time and recurring reminders (`daily`, `weekdays`, `hourly_interval:<mins>`).
  * **Settings:** Edit `idle_threshold_secs`, Pomodoro durations, `hide_in_fullscreen`, `coding_apps`, and `distraction_apps`; dispatches `IpcMessage::SettingsUpdated` to `dexlet-overlay`.
* **Verification Gate:** Saving a setting updates SQLite and reloads live inside `dexlet-overlay` without restarting.

---

## Phase 5 — Integration QA, Performance Hardening & Branding Polish
*Goal: Verify all NFR budgets, embed native Windows branding, and harden edge cases.*

### Chunk 5.1 — Performance Profiling & Budget Verification
* **Tasks:**
  * Profile release builds (`cargo build --release`) on Windows 11.
  * Verify `dexlet-overlay.exe` steady-state RSS `< 15 MB`, `0%` GPU utilization, and `< 0.5%` idle CPU.
  * Verify `dexlet-ui.exe` cold start `< 100 ms` and `0 MB` residual RAM after close.
* **Verification Gate:** All 4 performance budgets from `docs/TRD.md` Section 7.1 are measured and met.

### Chunk 5.2 — Native App Icon & Windows Resource Embedding
* **Files:** `src/crates/dexlet-overlay/build.rs`, `src/crates/dexlet-ui/build.rs`, `design/dexlet.ico`.
* **Tasks:**
  * Export multi-resolution `.ico` (`16, 32, 48, 64, 128, 256 px`) directly from `design/desklet-main-vector.svg`.
  * Embed icon and Windows version metadata (`FileDescription`, `ProductName`, `ProductVersion`) into both `.exe` binaries via `winresource` in `build.rs`.
* **Verification Gate:** Both compiled `.exe` files display the Aurora Mint Dexlet icon in Windows Explorer and Task Manager.

### Chunk 5.3 — Edge-Case & Resilience QA Pass
* **Tasks:**
  * Execute manual QA matrix: multi-monitor disconnect/reconnect clamping, fullscreen game/YouTube auto-hide, PC sleep/wake Pomodoro clock recovery, rapid Alt-Tab coalescing, and `180 s` idle-to-sleep transition.
* **Verification Gate:** All 6 V1 Release Acceptance Criteria in `docs/PRD.md` Section 7 pass without regression.

---

## Phase 6 — Packaging, Distribution & Public Release
*Goal: Automate builds, package Dexlet for Windows distribution, and launch publicly on GitHub, Winget, and the Microsoft Store.*

### Chunk 6.1 — GitHub Actions CI/CD Pipeline
* **Files:** `.github/workflows/ci.yml`, `.github/workflows/release.yml`.
* **Tasks:**
  * `ci.yml`: Runs `cargo fmt --check`, `cargo clippy -- -D warnings`, and `cargo test --workspace` on every push/PR (`windows-latest`).
  * `release.yml`: Triggered on `v*.*.*` git tags; builds release binaries, bundles portable `.zip`, generates SHA-256 checksums, and drafts a GitHub Release.
* **Verification Gate:** Pushing a test tag produces a green CI run and downloadable release artifacts.

### Chunk 6.2 — Windows Installers & Microsoft Store (MSIX) Packaging
* **Files:** `packaging/windows/AppxManifest.xml`, `packaging/windows/installer.iss` (or WiX `.wxs`).
* **Tasks:**
  * **Portable Release:** Bundle `dexlet-overlay.exe`, `dexlet-ui.exe`, and `LICENSE`/`README.md` into `dexlet-v1.0.0-windows-x64.zip`.
  * **Standard Installer:** Build a lightweight Inno Setup / WiX installer with optional "Start Dexlet with Windows" registry toggle and clean uninstaller.
  * **Microsoft Store (MSIX):** Package both binaries into an MSIX bundle (`makeappx.exe`) with required store visual assets (`Square44x44Logo`, `Square150x150Logo`, `StoreLogo`), declaring minimal capabilities (local storage only, zero internet capability).
* **Verification Gate:** Clean install, launch, and uninstall succeed on a fresh Windows 11 sandbox/VM for both the standard installer and MSIX package.

### Chunk 6.3 — Storefront Assets, Documentation & Public Launch
* **Files:** `README.md`, `PRIVACY.md`, `LICENSE`, `packaging/winget/dexlet.yaml`.
* **Tasks:**
  * Write a crisp, developer-friendly `README.md` with desktop GIFs/screenshots, RAM/GPU benchmarks, and build-from-source instructions.
  * Publish `PRIVACY.md` (explicitly stating 100% local-first, zero telemetry, zero network access—required for Microsoft Store certification).
  * **Distribution Rollout:**
    1. Publish `v1.0.0` on **GitHub Releases** (Portable ZIP + Installer).
    2. Submit package manifest PR to **Windows Package Manager (`winget-pkgs`)**.
    3. Submit MSIX package + screenshots + privacy policy to **Microsoft Partner Center (Microsoft Store)**.
    4. Launch publicly (Hacker News *Show HN*, Reddit `r/rust` / `r/productivity`, Product Hunt).
* **Verification Gate:** `winget install Dexlet`, GitHub Release download, and Microsoft Store listing are live and verified end-to-end.