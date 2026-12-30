<div align="center">

<img src="assets/dexlet-banner.png" alt="Dexlet — Your quiet Windows 11 desktop companion" width="820" />

<br /><br />

**A featherlight, local-first, zero-GPU desktop companion for Windows 11 built in pure Rust.**<br />
The pet *is* the interface — click Dexlet and a borderless dark-glass popover opens right above it.

<p>
  <img alt="Platform" src="https://img.shields.io/badge/Windows-11%20x64-061826?style=flat-square&logo=windows11&logoColor=2AEAB9&labelColor=173247" />
  <img alt="Rust 1.89+" src="https://img.shields.io/badge/Rust-1.89%2B-061826?style=flat-square&logo=rust&logoColor=2AEAB9&labelColor=173247" />
  <img alt="Zero GPU" src="https://img.shields.io/badge/GPU-0%25%20%C2%B7%20Pure%20CPU-2AEAB9?style=flat-square&labelColor=173247" />
  <a href="LICENSE"><img alt="License: Apache-2.0" src="https://img.shields.io/badge/License-Apache--2.0-CBEFEB?style=flat-square&labelColor=173247" /></a>
  <a href="https://github.com/parnilV06/dexlet/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/parnilV06/dexlet/ci.yml?branch=main&style=flat-square&label=CI&labelColor=173247&color=2AEAB9" /></a>
  <a href="https://github.com/parnilV06/dexlet/releases"><img alt="Release" src="https://img.shields.io/github/v/release/parnilV06/dexlet?style=flat-square&label=Release&labelColor=173247&color=CBEFEB" /></a>
</p>

<p>
  <a href="#install">Install</a> &middot;
  <a href="#features">Features</a> &middot;
  <a href="#why-dexlet-stands-out">Footprint</a> &middot;
  <a href="#controls">Controls</a> &middot;
  <a href="#architecture">Architecture</a> &middot;
  <a href="docs/">Docs</a> &middot;
  <a href="PRIVACY.md">Privacy</a>
</p>

</div>

---

<p align="center">
  <img src="assets/hero-demo.gif" alt="Dexlet glass popover, Focus timer, and Ctrl+Alt+D demo" width="760" />
</p>

<table align="center">
  <tr>
    <td align="center"><img src="assets/popover-stats.png" alt="Dexlet Screen Time Stats popover showing Today and Coding Share ring" width="340" /><br /><sub>Screen Time &amp; Coding Share</sub></td>
    <td align="center"><img src="assets/focus-headphones.png" alt="Dexlet wearing redesigned Focus studio headphones with live mini-pill" width="340" /><br /><sub>Focus Mode &amp; Studio Headphones</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="assets/reminder-toast.png" alt="Dexlet non-intrusive reminder toast pill above mascot" width="340" /><br /><sub>Non-Intrusive Reminder Toasts</sub></td>
    <td align="center"><img src="assets/popover-notes-reminders.png" alt="Dexlet Notes List-Editor and 3-Mode Reminders composer" width="340" /><br /><sub>Notes List↔Editor &amp; 3-Mode Reminders</sub></td>
  </tr>
</table>

---

## Why Dexlet Stands Out

Most desktop companions ship a bundled Chromium browser or spin up a 3D GPU pipeline just to draw a tiny widget. Dexlet splits a tiny pure-CPU mascot from an on-demand `cpui` popover — closing the popover drops its memory footprint back to zero.

| Metric | Dexlet v1.0.0 | Typical Electron / WebView Pet |
| :--- | :--- | :--- |
| **`dexlet-overlay.exe` (resident)** | **`2.29 MiB`** (`2,398,208` bytes, stripped LTO) | 120–250 MB bundle |
| **`dexlet-ui.exe` (on-demand popover)** | **`4.53 MiB`** (`4,752,896` bytes, `0 MB` when closed) | Always resident |
| **Idle RAM (Memory)** | **`6.3 MB`** (resident `dexlet-overlay.exe`, `dexlet-ui.exe` closed) | 150–400 MB+ |
| **Idle CPU** | **`0.1%`** (measured in Windows 11 Task Manager) | Continuous compositor wakeups |
| **Disk / Network** | **`0 MB/s` · `0 Mbps`** (100% offline, zero network calls) | Background sync / telemetry |
| **GPU / WebView2 / Electron** | **`0%`** (pure CPU rendering; zero GPU/DirectX/WebView deps) | WebView2 / Chromium GPU process |
| **Storage & Sync** | **100% local SQLite WAL** (`%LOCALAPPDATA%\Dexlet\dexlet.db`) | Cloud account / background sync |
| **Network & Telemetry** | **Zero** — no HTTP client, no ads, no analytics | Often phoning home |

---

## Features

| Area | What you get |
| :--- | :--- |
| **Pet-Attached Glass Popover** | Borderless `392 × 552` translucent dark-glass window anchored above Dexlet with spring motion, pin toggle, and auto-collapse when unfocused. |
| **Screen Time (`Stats`)** | `Today` / `7 Days` totals, Coding Share ring gauge, Top App tile, human-readable app names, and automatic exclusion of `dexlet-overlay.exe` / `dexlet-ui.exe`. |
| **Focus Timer & Studio Headphones** | Resident Pomodoro engine inside the overlay (keeps running when the popover closes), circular `MM:SS` ring, live floating mini-pill, and redesigned over-ear studio headphones + `DeepFlow` glow. |
| **Tasks** | Quick-add (`Enter`), `All` / `Active` / `Done` filters, reorder/delete, and Aurora Mint checkboxes that trigger Dexlet's live `TaskComplete` celebration. |
| **Notes (List ↔ Editor)** | Compact note list with snippets & relative timestamps opening into a native multiline `cpui` editor (selection, clipboard, IME, word count, `500 ms` debounced autosave + synchronous flush). |
| **3-Mode Reminders & Toasts** | `In`, `At time` (12h/24h), and `Every` (`1m`–custom) composer with live plain-English preview, `General` / `Water` / `Break` styles, default Water/Break seeding, and non-focus-stealing toast pills (`Done` / `+5m` / `×`). |
| **Procedural Micro-SFX** | 8 pure-Rust `24 kHz` 16-bit PCM WAV cues played via Win32 `PlaySoundW` (`TaskComplete`, `NoteAdded`, `ReminderGeneral`, `ReminderWater` droplet bloop, `ReminderBreak` singing-bowl, `Glide` whoosh, `FocusComplete`, `PetPlayful`). Zero bundled audio files. |
| **Personality & Idle Life** | `Serious`, `Balanced`, and `Playful` modes controlling cadence and repertoire across 8 unmistakable idle micro-expressions (`2.4–3.6 s` holds) and 15 moods. |
| **Desktop Tricks** | Non-repeating **Desktop Glide**, **Peek-a-Boo Dip**, and **Sky Loop** tricks on a configurable `10m / 20m / 30m / 60m` cadence (`5 min` floor). Never alters your saved anchor. |
| **Global Hotkey & Fullscreen Safe** | `Ctrl+Alt+D` (configurable presets or `Off`) hides or summons Dexlet on top (`HWND_TOPMOST`). Strict fullscreen detection hides Dexlet for games/videos without hiding behind maximized desktop apps. |
| **Multi-Monitor & HiDPI** | Per-monitor `rcWork` work-area clamping (including negative secondary monitor coordinates), DPI scaling, and `WS_EX_TRANSPARENT` global cursor polling for crisp click-through. |

---

## Install

### Option 1: Microsoft Store *(Coming Soon)*
<!-- Replace with live Store badge URL once Partner Center listing is published. -->
Dexlet is packaged as a zero-internet MSIX (`runFullTrust` only, no `internetClient`) — coming soon to the Microsoft Store.

### Option 2: Windows Installer (Recommended)
Download **`Dexlet-Setup-1.0.0-x64.exe`** from [GitHub Releases](https://github.com/parnilV06/dexlet/releases/latest).
- Per-user install (`%LOCALAPPDATA%\Programs\Dexlet`) — **no admin UAC prompt required**.
- Optional Start Menu shortcut, Desktop shortcut, and *Start Dexlet with Windows* toggle.
- Checksums published alongside every release in `SHA256SUMS.txt`.

### Option 3: Portable ZIP
Download **`dexlet-v1.0.0-windows-x64.zip`** from [GitHub Releases](https://github.com/parnilV06/dexlet/releases/latest), extract anywhere, and run `dexlet-overlay.exe`.

### Option 4: Build from Source
Requires **Windows 11 (x64)**, **Rust 1.89+**, and Visual Studio 2022 Build Tools (C++ workload):

```powershell
git clone https://github.com/parnilV06/dexlet.git
cd dexlet
cargo build --release --workspace --manifest-path src/Cargo.toml
Start-Process ".\src\target\release\dexlet-overlay.exe"
```

Verify the full suite and confirm zero GPU dependencies in `dexlet-ui`:

```powershell
cargo fmt --all --manifest-path src/Cargo.toml -- --check
cargo clippy --workspace --all-targets --manifest-path src/Cargo.toml -- -D warnings
cargo test --workspace --manifest-path src/Cargo.toml
cargo tree -p dexlet-ui --manifest-path src/Cargo.toml
```

---

## Controls

| Action | Result |
| :--- | :--- |
| **Left-Click Dexlet** *(≤ 4 px)* | Open / collapse the attached glass popover on **Stats** (or first-run onboarding if unnamed) |
| **Click Focus Mini-Pill** | Jump directly to **Focus** while a timer is running |
| **Double Left-Click Dexlet** | Playful `PetClicked` reaction + subtle chirp (when sound is enabled) |
| **Left-Click + Drag** *(> 4 px)* | Move Dexlet; snaps to nearby work-area edges and saves position |
| **Right-Click Dexlet** | Open popover on **Stats** (**Shift + Right-Click** toggles Focus timer) |
| **`Ctrl+Alt+D`** *(configurable)* | Tuck Dexlet into the background or summon it on top (`HWND_TOPMOST`) |
| **System Tray Menu** | *Open Dexlet*, *Show / Hide Dexlet*, *Start / Pause Focus*, *Toggle Sleep*, *Reset Position*, *Quit Dexlet* |

**Local Data & Uninstall:** Everything is stored locally at `%LOCALAPPDATA%\Dexlet\dexlet.db` (override with `DEXLET_DB_PATH`). Remove Dexlet from *Windows Settings › Apps › Installed apps* (or run the uninstaller / delete the portable folder), and delete `%LOCALAPPDATA%\Dexlet\` if you want to erase local history too.

---

## Architecture

Dexlet enforces a strict two-binary, **zero-GPU** split inside `src/`:

```mermaid
flowchart LR
    subgraph OS["Windows 11 Desktop"]
        FG["Foreground Window & Idle APIs"]
        HK["Global Hotkey (Ctrl+Alt+D)"]
        AU["Win32 PlaySoundW (24 kHz WAV)"]
    end

    subgraph OVL["dexlet-overlay.exe (2.29 MiB · Resident)"]
        M["tiny-skia + softbuffer + winit<br/>Mascot · Studio Headphones · Mini-Pill · Toasts"]
        E["UsageTracker · PomodoroEngine<br/>ReminderScheduler · Roam · Personality"]
    end

    subgraph UI["dexlet-ui.exe (4.53 MiB · On-Demand)"]
        P["cpui 0.4.0 + cpui-icons 0.4.0<br/>Stats · Focus · Tasks · Notes · Reminders · Settings"]
    end

    DB[("SQLite WAL<br/>%LOCALAPPDATA%\\Dexlet\\dexlet.db")]

    FG --> E
    HK --> OVL
    E --> AU
    OVL <-->|"NDJSON Named Pipes<br/>\\.\pipe\dexlet-ipc &amp; dexlet-ui-ipc"| UI
    E <--> DB
    P <--> DB
```

- **`dexlet-core`** — shared SQLite WAL schema, models, tracking, Pomodoro state machine, reminder scheduler, and dual named-pipe IPC.
- **`dexlet-overlay`** — pure-CPU `winit` + `softbuffer` + `tiny-skia` + `ab_glyph 0.2` resident companion (zero GPU, single-instance `WakePet` guard, embedded multi-res `.ico`).
- **`dexlet-ui`** — pure-CPU `cpui 0.4.0` + `cpui-icons 0.4.0` pet-attached glass popover (zero GPU, zero WebView, exits cleanly to `0 MB` RAM when dismissed).

See [`docs/UI-REDESIGN.md`](docs/UI-REDESIGN.md), [`docs/TRD.md`](docs/TRD.md), and [`docs/LLD.md`](docs/LLD.md) for the full design system and engineering specs.

---

## Aurora Color Palette

| Token | Hex | Usage |
| :--- | :--- | :--- |
| `MIDNIGHT_ABYSS` | `#061826` | Inner chamfered visor, glass base, text on Aurora Mint CTAs |
| `OCEANIC_SLATE` | `#173247` | Elevated surfaces, studio headphones, subtle secondary layers |
| `AURORA_MINT` | `#2AEAB9` | Mascot body, eyes, progress arcs/rings, primary CTA, active checks |
| `ICE_MINT_MIST` | `#CBEFEB` | Eye highlights, primary typography, hairline rim accents |

---

## Project & Legal

- [Contributing Guide](CONTRIBUTING.md) · [Code of Conduct](CODE_OF_CONDUCT.md) · [Security Policy](SECURITY.md)
- [Privacy Policy](PRIVACY.md) — 100% local-only, zero network, zero telemetry
- [Third-Party Notices](NOTICE) · [Apache License 2.0](LICENSE)

<div align="center">
  <sub>Made by <a href="https://parnil.me">Parnil Vyawahare</a> &middot; Licensed under <a href="LICENSE">Apache-2.0</a></sub>
</div>
