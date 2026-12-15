# AGENTS.md — AI Coding Agent Guidelines for Dexlet

This file provides mandatory instructions, architectural boundaries, and verification commands for any AI coding agent (Antigravity, Claude Code, Codex, Cursor, etc.) operating in the **Project Dexlet** repository.

---

## 1. Source-of-Truth Documentation

Before writing or modifying code, **always** read the relevant blueprint documents in `docs/`:

* `docs/PRD.md` — Product vision, functional requirements (`FR-01`–`FR-10`), and V1 acceptance criteria.
* `docs/TRD.md` — Approved Rust crate matrix, forbidden dependencies, SQLite WAL pragmas, Win32 APIs, and performance budgets.
* `docs/HLD.md` — Split-process architecture, threading model, and end-to-end data flows.
* `docs/LLD.md` — Exact module tree, SQLite DDL, Rust traits, IPC NDJSON protocol, and vector/radial-wheel math.
* `docs/V1-SPECS.md` — Strict V1 scope lock, exact timing thresholds, defaults, and edge-case rules.
* `docs/V1-IMPLEMENTATION.md` — Phase-by-phase build order and verification gates.

**Rule:** If a requirement is ambiguous, check `docs/V1-SPECS.md` first. Never invent V2 features or deviate from the locked V1 scope.

---

## 2. Repository Layout

```text
Project Dexlet/
├── AGENTS.md           # This file (AI agent instructions)
├── design/             # Master PNGs, SVG vectors, Figma exports, brand references (read-only for code agents)
├── docs/               # Source-of-truth documentation (PRD, TRD, HLD, LLD, V1-SPECS, V1-IMPLEMENTATION)
└── src/                # Rust Cargo workspace root (ALL code & Cargo commands run here)
    ├── Cargo.toml      # Workspace manifest (resolver = "2")
    └── crates/
        ├── dexlet-core/      # Shared library: SQLite WAL, PlatformTracker, Pomodoro, Reminders, IPC
        ├── dexlet-overlay/   # Resident binary: winit + tiny-skia + softbuffer mascot & radial wheel
        └── dexlet-ui/        # On-demand binary: cpui productivity dashboard
```

* **Working Directory for Cargo:** Always execute `cargo` commands from `src/` (or pass `--manifest-path src/Cargo.toml`).
* **Dependency Direction:** `dexlet-overlay` and `dexlet-ui` may depend **only** on `dexlet-core`. They must **never** depend on each other.

---

## 3. Hard Technical Guardrails (Non-Negotiable)

Violating any of the following rules is an immediate rejection:

1. **Zero GPU Rendering:** Do **not** add `wgpu`, `ash`, `glow`, `glium`, DirectX, or OpenGL. All rendering is 100% CPU-based (`tiny-skia` + `softbuffer` in `dexlet-overlay`, `cpui` in `dexlet-ui`).
2. **Zero WebView / Electron / Tauri:** Do **not** add `wry`, `tauri`, `webview2`, or embedded browser engines.
3. **Zero Network / Telemetry:** Do **not** add HTTP or networking crates (`reqwest`, `hyper`, `ureq`, `tokio-tungstenite`). Dexlet is 100% local-first.
4. **Zero 3D / Plastic Aesthetics:** The mascot is strictly flat 2D vector geometry rendered procedurally via `tiny-skia::PathBuilder`. No 3D bevels, drop-shadow blur passes, bitmap sprite sheets, or limbs (arms/legs).
5. **Locked Aurora Palette:** Use only the four locked brand tokens defined in `dexlet-core::palette`:
   * `MIDNIGHT_ABYSS`: `#061826`
   * `OCEANIC_SLATE`: `#173247`
   * `AURORA_MINT`: `#2AEAB9`
   * `ICE_MINT_MIST`: `#CBEFEB`
6. **Event-Driven Frame Pacing:** Never run a continuous 60 FPS spin-loop in `dexlet-overlay`. Rasterize and blit via `softbuffer` **only** when a dirty flag is set.
7. **No Production Panics:** `.unwrap()` and `.expect()` are **prohibited** in all non-test code. Propagate errors via `CoreError` / `CoreResult` (`thiserror`).

---

## 4. Coding & Implementation Standards

* **Rust Edition:** 2021 (`resolver = "2"`).
* **Platform Isolation:** Keep all Win32 API calls (`windows-sys` / `windows`) strictly inside `src/crates/dexlet-core/src/platform/win32.rs` (gated with `#[cfg(windows)]`) and maintain a compiling `stub.rs` for `#[cfg(not(windows))]`.
* **Clocks:**
  * Use `std::time::Instant` for all elapsed durations (Pomodoro countdowns, active session deltas, animation timers).
  * Use `chrono::Local` exclusively for persisted ISO-8601 timestamps and reminder wall-clock evaluation.
* **SQLite Pragmas:** Every opened SQLite connection must immediately apply:
  * `PRAGMA journal_mode = WAL;`
  * `PRAGMA synchronous = NORMAL;`
  * `PRAGMA foreign_keys = ON;`
  * `PRAGMA busy_timeout = 3000;`
* **IPC Discipline:** Local Named Pipe (`\\.\pipe\dexlet-ipc`) NDJSON messages from `dexlet-ui` must use `<= 250 ms` timeouts and fail gracefully without crashing if `dexlet-overlay` is unreachable.
* **Scope Discipline:** Implement only the active phase requested by the user. Do not modify `docs/` or `design/` unless explicitly instructed.

---

## 5. Mandatory Verification Commands

Before reporting any phase or task as complete, run the following checks from `src/` and ensure **zero** errors or warnings:

```bash
# 1. Formatting check
cargo fmt --all -- --check

# 2. Strict Clippy lints
cargo clippy --workspace --all-targets -- -D warnings

# 3. Full workspace unit & integration tests
cargo test --workspace

# 4. Verify workspace compiles cleanly
cargo check --workspace
```

When reporting completion, always summarize:
1. Exact files created or modified.
2. Verification commands run and their results.
3. Any manual verification steps required on Windows 11 (e.g., visual overlay check, taskbar click-through, Task Manager `< 15 MB` RAM / `0%` GPU check).