# AGENTS.md — AI Coding Agent Guidelines for Dexlet

This file provides mandatory instructions, architectural boundaries, and verification commands for any AI coding agent (Antigravity, Claude Code, Codex, Cursor, etc.) operating in the **Project Dexlet** repository.

---

## 1. Source-of-Truth Documentation

Before writing or modifying code, **always** read the relevant blueprint documents in `docs/`:

* `docs/PRD.md` — Product vision, functional requirements (`FR-01`–`FR-10`), and V1 acceptance criteria.
* `docs/TRD.md` — Approved Rust crate matrix, forbidden dependencies, SQLite WAL pragmas, Win32 APIs, and performance budgets.
* `docs/HLD.md` — Split-process architecture, dual-pipe IPC, threading model, and end-to-end data flows.
* `docs/LLD.md` — Exact module tree, SQLite DDL, Rust traits, IPC NDJSON protocol, and vector/radial-wheel math.
* `docs/SPECS.md` — Strict V1 scope lock, exact timing thresholds, defaults, and edge-case rules.
* `docs/dexlet_v1_implementation_plan.md` — Phase-by-phase build order, current status, and verification gates.

**Rule:** If a requirement is ambiguous, check `docs/SPECS.md` first. Never invent V2 features or deviate from the locked V1 scope.

---

## 2. Repository Layout

```text
Project Dexlet/
├── .github/workflows/ci.yml  # Windows CI (fmt, clippy, test, release build)
├── README.md                 # Project overview, build commands, controls & status
├── design/                   # Master PNGs, SVG vectors, Figma exports (read-only for code agents)
├── docs/                     # Source-of-truth docs (AGENTS, PRD, TRD, HLD, LLD, SPECS, implementation plan)
└── src/                      # Rust Cargo workspace root (ALL code & Cargo commands run here)
    ├── Cargo.toml            # Workspace manifest (resolver = "2")
    └── crates/
        ├── dexlet-core/      # Shared library: SQLite WAL, PlatformTracker, UsageTracker, Pomodoro, Reminders, IPC
        ├── dexlet-overlay/   # Resident binary: winit + softbuffer + tiny-skia mascot, radial wheel & tray
        └── dexlet-ui/        # On-demand binary: cpui + cpui-icons CPU-rendered productivity dashboard
```

* **Working Directory for Cargo:** Always execute `cargo` commands from `src/` (or pass `--manifest-path src/Cargo.toml`).
* **Dependency Direction:** `dexlet-overlay` and `dexlet-ui` may depend **only** on `dexlet-core`. They must **never** depend on each other.

---

## 3. Hard Technical Guardrails (Non-Negotiable)

Violating any of the following rules is an immediate rejection:

1. **Zero GPU Rendering:** Do **not** add `wgpu`, `ash`, `glow`, `glium`, `glutin`, `vulkan`, DirectX, or OpenGL. All rendering is 100% CPU-based.
2. **Non-Negotiable UI Split Rule:**
   * **`dexlet-overlay`** MUST use pure CPU **`winit` + `softbuffer` + `tiny-skia`** (transparent always-on-top mascot, 6-segment radial wheel, onboarding card, procedural `32×32` system tray icon, and global cursor polling to avoid the Win32 `WS_EX_TRANSPARENT` hit-test deadlock).
   * **`dexlet-ui`** MUST use **`cpui`** (`0.4.x`) + **`cpui-icons`** (`0.4.x`) for 100% CPU-rendered UI with native font shaping, clipboard/selection/IME, and built-in widgets.
   * **FORBIDDEN in `dexlet-ui`:** GPU UI toolkits (`eframe`, `egui`, `wgpu`, `glow`, `iced`, WebView) **AND** falling back to custom `tiny-skia` stroke-glyph widgets.
3. **Zero WebView / Electron / Tauri:** Do **not** add `wry`, `tauri`, `webview2`, or embedded browser engines.
4. **Zero Network / Telemetry:** Do **not** add HTTP or networking crates (`reqwest`, `hyper`, `ureq`, `tokio-tungstenite`). Dexlet is 100% local-first.
5. **Zero 3D / Plastic Aesthetics:** The mascot is strictly flat 2D vector geometry rendered procedurally via `tiny-skia::PathBuilder`. No 3D bevels, drop-shadow blur passes, bitmap sprite sheets, or limbs (arms/legs).
6. **Locked Aurora Palette:** Use only the four locked brand tokens defined in `dexlet-core::palette`:
   * `MIDNIGHT_ABYSS`: `#061826`
   * `OCEANIC_SLATE`: `#173247`
   * `AURORA_MINT`: `#2AEAB9`
   * `ICE_MINT_MIST`: `#CBEFEB`
7. **Event-Driven Frame Pacing:** Never run a continuous 60 FPS spin-loop in `dexlet-overlay`. Rasterize and blit via `softbuffer` **only** when a dirty flag is set.
8. **No Production Panics:** `.unwrap()` and `.expect()` are **prohibited** in all non-test code. Propagate errors via `CoreError` / `CoreResult` (`thiserror`).
9. **Self-Tracking Exclusion:** `UsageTracker` MUST exclude `dexlet-overlay.exe` and `dexlet-ui.exe` (case-insensitive) from `app_usage_sessions`.

---

## 4. Coding & Implementation Standards

* **Rust Edition & MSRV:** Edition `2021`, `resolver = "2"`, MSRV `1.89+` (required by `cpui 0.4.0`).
* **Platform Isolation:** Keep all Win32 activity tracking calls (`windows-sys`) strictly inside `src/crates/dexlet-core/src/platform/win32.rs` (gated with `#[cfg(windows)]`) and maintain a compiling `stub.rs` for `#[cfg(not(windows))]`. Windows GUI subsystem (`#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`) and procedural multi-resolution `.ico` embedding (`build.rs` + `winresource`) apply to both `dexlet-overlay` and `dexlet-ui`.
* **Single-Instance Guards:**
  * `dexlet-overlay` probes `DEFAULT_PIPE_NAME` (`\\.\pipe\dexlet-ipc`) with `IpcMessage::WakePet` before creating its window; if reachable, it exits cleanly with `ExitCode::SUCCESS`.
  * `dexlet-ui` binds `UI_PIPE_NAME` (`\\.\pipe\dexlet-ui-ipc`). `dexlet-overlay` sends `IpcMessage::FocusTab` to `UI_PIPE_NAME` before spawning a new `dexlet-ui --tab <slug>` process.
* **Clocks:**
  * Use `std::time::Instant` for all elapsed durations (Pomodoro countdowns, active session deltas, animation timers).
  * Use `chrono::Local` exclusively for persisted ISO-8601 timestamps and reminder wall-clock evaluation.
* **SQLite Pragmas:** Every opened SQLite connection must immediately apply:
  * `PRAGMA journal_mode = WAL;`
  * `PRAGMA synchronous = NORMAL;`
  * `PRAGMA foreign_keys = ON;`
  * `PRAGMA busy_timeout = 3000;`
* **IPC Discipline:** Local NDJSON named pipes (`\\.\pipe\dexlet-ipc` for overlay, `\\.\pipe\dexlet-ui-ipc` for dashboard) must use `<= 250 ms` timeouts on busy-pipe retries and fail gracefully without crashing if the peer process is unreachable.
* **CLI Contract (`dexlet-ui`):** `--tab <stats|focus|tasks|notes|reminders|settings>` (also accepts legacy aliases `screen_time`, `pomodoro`, `todos`, `notepad`).
* **Scope Discipline:** Implement only the active chunk requested by the user. Do not modify `design/` unless explicitly instructed.

---

## 5. Mandatory Verification Commands

Before reporting any phase or task as complete, run the following checks from `src/` (or with `--manifest-path src/Cargo.toml`) and ensure **zero** errors or warnings:

```bash
# 1. Formatting check
cargo fmt --all -- --check

# 2. Strict Clippy lints
cargo clippy --workspace --all-targets -- -D warnings

# 3. Full workspace unit & integration tests
cargo test --workspace

# 4. Verify zero GPU backend crates in dexlet-ui
cargo tree -p dexlet-ui

# 5. Optimized release build
cargo build --release --workspace
```

When reporting completion, always summarize:
1. Exact files created, modified, or deleted.
2. Verification commands run and their results.
3. Any manual verification steps required on Windows 11 (e.g., visual overlay check, taskbar click-through, Task Manager `< 15 MB` RAM / `0%` GPU check).
