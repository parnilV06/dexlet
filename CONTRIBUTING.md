# Contributing to Dexlet

Thanks for helping make Dexlet faster, calmer, and more delightful! This guide covers our architecture rules, local setup, and pull request workflow.

## Prerequisites

- **OS:** Windows 11 (x64) — required for Win32 overlay, named pipes, global hotkeys, and `PlaySoundW` audio.
- **Rust:** **1.89+** (`rustup update stable`) with `rustfmt` and `clippy`.
- **Build Tools:** Visual Studio 2022 Build Tools with the *Desktop development with C++* workload (for `link.exe`).
- **Node.js 20+** *(only if editing `website/`).*

## Repository Layout

```text
src/
  Cargo.toml               # 3-crate Cargo workspace (v1.0.0, Apache-2.0)
  crates/
    dexlet-core/           # SQLite WAL DB, models, tracker, Pomodoro, reminders, dual-pipe IPC
    dexlet-overlay/        # Pure-CPU mascot, Focus mini-pill, reminder toasts, tray, SFX, hotkeys
    dexlet-ui/             # Pet-attached glass popover built with cpui 0.4.0 + cpui-icons 0.4.0
docs/                      # Architecture, PRD, TRD, HLD, LLD, SPECS, UI-REDESIGN
packaging/
  windows/                 # Inno Setup 7 script, MSIX manifest, asset generator, Store checklist
  winget/                  # winget-pkgs submission notes
website/                   # Static Next.js landing page, /docs, and /privacy
assets/                    # Vector logo/banner and release screenshot placeholders
```

## Non-Negotiable Architecture Rules

1. **Strict UI split:**
   - `dexlet-overlay` **must** use pure CPU `winit` + `softbuffer` + `tiny-skia` (+ `ab_glyph 0.2` for toast text).
   - `dexlet-ui` **must** use `cpui 0.4.0` + `cpui-icons 0.4.0`.
   - Never add GPU UI toolkits (`eframe`, `egui`, `wgpu`, `glow`, `iced`, DirectX, OpenGL), WebView/Electron/Tauri, or heavy audio crates (`rodio`, `cpal`).
2. **Zero panics in production code:** No `.unwrap()`, `.expect()`, `panic!()`, `todo!()`, `unimplemented!()`, or `dbg!()` outside `#[cfg(test)]`.
3. **100% local-first:** No HTTP clients, telemetry, analytics, or network sockets.
4. **Locked Aurora Palette:** Midnight Abyss `#061826`, Oceanic Slate `#173247`, Aurora Mint `#2AEAB9`, Ice Mint Mist `#CBEFEB`.
5. **Event-driven pacing:** Never introduce continuous 60 FPS spin-loops; redraw only when dirty, animating, or reacting to input/IPC.

## Development Workflow

1. Create a focused feature or fix branch from `main` (never commit or push directly to `main`):
   ```powershell
   git checkout main
   git pull origin main
   git checkout -b feat/your-change
   ```
2. Keep changes scoped and add unit tests for new behavior in the affected crate.
3. Run the **full verification gate** before opening a PR:
   ```powershell
   cargo fmt --all --manifest-path src/Cargo.toml -- --check
   cargo clippy --workspace --all-targets --manifest-path src/Cargo.toml -- -D warnings
   cargo test --workspace --manifest-path src/Cargo.toml
   cargo build --release --workspace --manifest-path src/Cargo.toml
   ```
4. If you touch `dexlet-ui` dependencies, confirm zero GPU crates crept in:
   ```powershell
   cargo tree -p dexlet-ui --manifest-path src/Cargo.toml
   ```
5. If you touch `website/`, also verify:
   ```powershell
   cd website
   npm run lint
   npm run build
   ```

## Testing Overlay, Popover & Audio Locally

- Run the overlay against a temporary database so you don't pollute your personal stats:
  ```powershell
  $env:DEXLET_DB_PATH = "$env:TEMP\dexlet-dev.db"
  cargo run -p dexlet-overlay --manifest-path src/Cargo.toml
  ```
- Open the popover directly on any tab (`stats`, `focus`, `tasks`, `notes`, `reminders`, `settings`):
  ```powershell
  cargo run -p dexlet-ui --manifest-path src/Cargo.toml -- --tab settings
  ```
- Inside **Settings › Preview**, use `Water`, `Break`, `Glide`, `Peek`, and `Loop` (and the sound chime test button) to verify reminder toasts, tricks, and audio cues immediately without waiting for timers.

## License

By contributing, you agree that your contributions will be licensed under the [Apache License 2.0](LICENSE).

Please also follow our [Code of Conduct](CODE_OF_CONDUCT.md).
