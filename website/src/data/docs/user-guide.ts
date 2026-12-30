import { SITE_CONFIG } from "@/config/site";
import type { DocPage } from "./types";

export const USER_GUIDE_PAGES: DocPage[] = [
  {
    slug: "",
    title: "Dexlet Documentation",
    shortTitle: "Overview",
    description:
      "Learn how to install, customize, build, and extend Dexlet — a featherlight, zero-GPU, local-first desktop companion for Windows 11.",
    category: "User Guide",
    keywords: ["overview", "intro", "documentation", "dexlet", "windows 11", "rust", "zero gpu"],
    badges: ["Stable", "Windows 11"],
    sections: [
      {
        id: "what-is-dexlet",
        heading: "What is Dexlet?",
        blocks: [
          {
            kind: "paragraph",
            text: "Dexlet is a minimalist, local-first, zero-GPU desktop companion for Windows 11 built in pure Rust. Instead of spawning a separate Electron app or browser tab, the pet is the interface: click Dexlet and a compact, borderless dark-glass popover opens right above it.",
          },
          {
            kind: "cards",
            items: [
              {
                title: "User Guide",
                description:
                  "Install Dexlet, explore Stats, Focus, Tasks, Notes, Reminders, hotkeys, and local privacy settings.",
                href: "/docs/getting-started",
                badge: "Stable",
              },
              {
                title: "Developer Guide",
                description:
                  "Dive into the 3-crate Cargo workspace, dual named-pipe IPC, SQLite WAL schema, and release build pipeline.",
                href: "/docs/architecture",
                badge: "Rust 1.89+",
              },
              {
                title: "Extending Dexlet",
                description:
                  "Explore planned extension points for custom skins, color themes, accessories, and community feature modules.",
                href: "/docs/extending-overview",
                badge: "Planned",
              },
            ],
          },
        ],
      },
      {
        id: "core-principles",
        heading: "Core Design Principles",
        blocks: [
          {
            kind: "table",
            headers: ["Principle", "How Dexlet delivers it"],
            rows: [
              [
                "Zero GPU & zero WebView",
                "100% CPU vector rasterization in dexlet-overlay (tiny-skia + softbuffer) and dexlet-ui (cpui 0.4.0 + cpui-icons 0.4.0).",
              ],
              [
                "Featherlight footprint",
                `${SITE_CONFIG.overlayBinaryName} (${SITE_CONFIG.overlaySizeMb}) stays resident; ${SITE_CONFIG.uiBinaryName} (${SITE_CONFIG.uiSizeMb}) exits cleanly to 0 MB RAM when dismissed.`,
              ],
              [
                "100% local-first privacy",
                `Zero accounts, zero telemetry, and zero HTTP/network crates. Everything lives in ${SITE_CONFIG.dbPathWindows}.`,
              ],
              [
                "Peripheral, never intrusive",
                "Event-driven rendering with idle sleeping, strict true-fullscreen auto-hide, and focus-safe reminder toast pills.",
              ],
            ],
          },
        ],
      },
      {
        id: "at-a-glance",
        heading: "Current V1 Status",
        blocks: [
          {
            kind: "callout",
            tone: "info",
            title: "Honest V1 snapshot",
            text: `All three Rust crates, ${SITE_CONFIG.testCount} unit tests, GUI subsystem builds, procedural .ico embedding, and Windows CI (.github/workflows/ci.yml) are complete. Formal multi-monitor RAM/CPU/cold-start profiling, tag-triggered release automation, portable ZIP, Inno Setup installer, and MSIX packaging are planned.`,
          },
        ],
      },
    ],
  },
  {
    slug: "getting-started",
    title: "Getting Started",
    shortTitle: "Getting Started",
    description:
      "System requirements, installation options (Microsoft Store, direct Windows executable, or building from source), and first-run onboarding.",
    category: "User Guide",
    keywords: ["install", "setup", "requirements", "microsoft store", "exe", "onboarding", "name"],
    badges: ["Stable", "Windows 11"],
    sections: [
      {
        id: "system-requirements",
        heading: "System Requirements",
        blocks: [
          {
            kind: "table",
            headers: ["Requirement", "Details"],
            rows: [
              ["Operating System", "Windows 11 (x86_64). Non-Windows builds compile with a safe stub tracker."],
              ["Disk Space", `${SITE_CONFIG.combinedSizeMb} combined for both stripped release binaries.`],
              ["GPU / Runtime", "None required — no WebView2, .NET runtime, or DirectX shader requirement."],
              ["Building from source", `Rust ${SITE_CONFIG.msrv} (required by cpui 0.4.0) with the x86_64-pc-windows-msvc toolchain.`],
            ],
          },
        ],
      },
      {
        id: "installation",
        heading: "Installing Dexlet",
        blocks: [
          {
            kind: "callout",
            tone: "tip",
            title: "Pre-built installers (Planned / Placeholder)",
            text: "Microsoft Store and direct .exe / portable ZIP download URLs are wired as placeholders in website/src/config/site.ts until the first signed public release ships. In the meantime, build directly from source in under a minute.",
          },
          {
            kind: "code",
            title: "Build & launch from source (PowerShell)",
            language: "powershell",
            code: `${SITE_CONFIG.buildCommand}\n${SITE_CONFIG.runOverlayCommand}`,
          },
          {
            kind: "paragraph",
            text: `Keep ${SITE_CONFIG.overlayBinaryName} and ${SITE_CONFIG.uiBinaryName} in the same folder. The overlay spawns its sibling popover executable automatically when you click the pet.`,
          },
        ],
      },
      {
        id: "first-run-onboarding",
        heading: "First-Run Onboarding",
        blocks: [
          {
            kind: "list",
            ordered: true,
            items: [
              "On initial launch (when no pet_profile row exists in SQLite), Dexlet spawns at the bottom-right corner of your primary monitor work area, resting flush above the Windows taskbar.",
              "Clicking Dexlet opens a centered dark-glass onboarding card rendered in crisp shaped text asking you to name your companion.",
              "Enter any name up to 24 characters (leading/trailing whitespace is trimmed). Leaving it blank or pressing Esc commits the default name \"Dex\".",
              "Pressing Let's go saves your profile to SQLite, triggers the happy TaskComplete celebration (^ ^ eyes + sparkles), and transitions into normal operation.",
            ],
          },
        ],
      },
      {
        id: "single-instance",
        heading: "Single-Instance Behavior",
        blocks: [
          {
            kind: "paragraph",
            text: `Launching ${SITE_CONFIG.overlayBinaryName} a second time sends a WakePet signal over the local named pipe (\\\\.\\pipe\\dexlet-ipc). The existing instance wakes up and the duplicate process exits cleanly.`,
          },
        ],
      },
    ],
  },
  {
    slug: "using-dexlet",
    title: "Using Dexlet",
    shortTitle: "Using Dexlet",
    description:
      "Guide to the pet-attached glass popover, Stats default screen, overlay-owned Focus timer & mini-pill, Tasks, List/Editor Notes, and 3-mode Reminders.",
    category: "User Guide",
    keywords: [
      "stats",
      "screen time",
      "focus",
      "pomodoro",
      "mini-pill",
      "tasks",
      "notes",
      "reminders",
      "water",
      "break",
      "desktop glide",
    ],
    badges: ["Stable"],
    sections: [
      {
        id: "stats-default-screen",
        heading: "Stats (Default Screen)",
        blocks: [
          {
            kind: "paragraph",
            text: "A single left-click on Dexlet opens the compact 368 × 528 glass popover right above the pet (flipping below when near the top of the screen) on the Stats tab. The segmented pill bar keeps tabs in order: Stats | Focus | Tasks | Notes | Remind, with the Settings gear in the header.",
          },
          {
            kind: "list",
            items: [
              "Switch between Today and 7 Days to inspect active usage.",
              "Coding Share ring gauge tracks time in editors and terminals (VS Code, Visual Studio, Windows Terminal, Alacritty, WezTerm, IntelliJ, RustRover, Antigravity IDE, Zed, Sublime Text).",
              "Dexlet's own executables (dexlet-overlay.exe and dexlet-ui.exe) are excluded from tracking and summaries so your stats stay accurate.",
              "Rapid app switches under 3 seconds are coalesced and idle time past your threshold (default 3 min) is never recorded.",
            ],
          },
        ],
      },
      {
        id: "focus-timer",
        heading: "Focus Timer & Live Mini-Pill",
        blocks: [
          {
            kind: "paragraph",
            text: "The Pomodoro Focus timer is owned by the resident overlay process — not the popover window. Closing the popover never stops or pauses an active session.",
          },
          {
            kind: "list",
            items: [
              "Context-aware single primary CTA: shows Start Focus when idle, Pause while running, and Resume when paused. Skip and Reset are disabled when idle.",
              "Default rhythm is 25 / 5 / 15 min (Long Break every 4 completed focus blocks). Presets in Settings include 45/10/15 and 50/10/20.",
              "While a session runs and the popover is closed, a translucent mini-pill floats above Dexlet displaying a progress ring and tabular MM:SS while Dexlet wears over-ear headphones. Clicking the mini-pill opens straight to Focus.",
              "Recent Sessions filters out noisy runs under 10 seconds and distinguishes Focus from Break entries with separate icons.",
            ],
          },
        ],
      },
      {
        id: "tasks-and-notes",
        heading: "Tasks & List/Editor Notes",
        blocks: [
          {
            kind: "paragraph",
            text: "Tasks support instant capture with Enter, All / Active / Done filtering, reorder arrows, and delete. Checking off a task immediately commits to SQLite and triggers Dexlet's celebratory TaskComplete reaction (^ ^ eyes + Aurora Mint sparkles).",
          },
          {
            kind: "paragraph",
            text: "Notes uses a clean List ↔ Editor workflow:",
          },
          {
            kind: "list",
            items: [
              "List view shows every saved note with title, first non-empty line snippet, relative updated time (Just now, Today, Yesterday, 2d ago…), + New note, and delete.",
              "Editor view includes a ‹ Notes (N) back link, editable title, real multiline cpui textarea (selection, caret, clipboard copy/paste, IME), word count, and Saved / Saving... status.",
              "Changes autosave after 500 ms of inactivity and flush synchronously when switching notes, switching tabs, collapsing, or closing.",
            ],
          },
        ],
      },
      {
        id: "reminders-and-toasts",
        heading: "3-Mode Reminders & Water / Break Toasts",
        blocks: [
          {
            kind: "paragraph",
            text: "Fresh and upgraded databases seed two editable default reminders once: Drink water (Water style, every 1 hr, first fire +1 hr) and Take a break (Break style, every 1 hr, first fire +30 min).",
          },
          {
            kind: "table",
            headers: ["Composer Mode", "Inputs & Behavior"],
            rows: [
              ["In", "Quick offset chips (+15m, +30m, +1h, +3h) paired with Once, Daily, or Weekdays."],
              ["At time", "Accepts 24-hour (13:00, 09:30) and 12-hour (1:00 PM, 1:30pm, 9:05 am) input plus quick chips. Past times today automatically roll to tomorrow."],
              ["Every", "Preset chips (1m, 15m, 30m, 1h, 2h) or a custom numeric interval (1–1440 min) stored as hourly_interval:<mins>."],
            ],
          },
          {
            kind: "paragraph",
            text: "Pick a Style (General, Water, or Break) and preview the plain-English schedule live before saving. When a reminder fires, a crisp toast pill appears above the pet (flipping below near the top edge) for 25 seconds with Done, +5m snooze, and × dismiss buttons. Hover pauses the timer, later reminders queue behind a +N badge, and keyboard focus is never stolen.",
          },
        ],
      },
      {
        id: "ambient-life",
        heading: "Ambient Life & Desktop Glide",
        blocks: [
          {
            kind: "paragraph",
            text: "While awake and idle, Dexlet plays a subtle micro-action every 25–55 seconds (glance, wink, hop, visor glint, antenna twinkle, sleepy yawn, cheek blush). Every 30–60 minutes when idle and enabled, Dexlet takes a gentle 7.8-second Desktop Glide lap along your taskbar — without changing your saved anchor position.",
          },
          {
            kind: "callout",
            tone: "info",
            title: "Glide safety guards",
            text: "Desktop Glide pauses automatically whenever the popover is open, Focus is running, Motion is set to Calm, Dexlet is hidden or fullscreen-suppressed, or you click/drag the pet.",
          },
        ],
      },
    ],
  },
  {
    slug: "shortcuts-and-settings",
    title: "Shortcuts & Settings",
    shortTitle: "Shortcuts & Settings",
    description:
      "Global show/hide hotkey presets, fullscreen auto-hide rules, Spring vs. Calm motion, multi-monitor snapping, system tray, autostart, and local data storage.",
    category: "User Guide",
    keywords: [
      "hotkey",
      "ctrl+alt+d",
      "shortcut",
      "fullscreen",
      "motion",
      "spring",
      "calm",
      "tray",
      "autostart",
      "privacy",
      "database",
      "multi-monitor",
    ],
    badges: ["Stable", "Windows 11"],
    sections: [
      {
        id: "pet-and-hotkey-controls",
        heading: "Mouse Controls & Global Hotkey",
        blocks: [
          {
            kind: "keys",
            items: [
              { keys: ["Left Click"], description: "Toggle the glass popover on Stats (or jump to Focus when clicking the mini-pill)." },
              { keys: ["Double Click"], description: "Pet Dexlet for a blissful u u eye reaction and cheek dashes." },
              { keys: ["Drag (> 4 px)"], description: "Reposition Dexlet on any monitor; snaps to edges within 24 px and saves coordinates." },
              { keys: ["Right Click"], description: "Open Stats popover (hold Shift + Right Click to toggle Focus)." },
              { keys: ["Ctrl", "Alt", "D"], description: "Default global show/hide hotkey — tuck Dexlet away or summon on top even over fullscreen." },
              { keys: ["Esc"], description: "Collapse the active popover (or commit \"Dex\" during first-run onboarding)." },
            ],
          },
          {
            kind: "paragraph",
            text: "Available global shortcut presets in Settings: Ctrl+Alt+D (default), Ctrl+Alt+Space, Alt+Shift+D, Ctrl+Shift+X, and Off. If another app already owns the chosen hotkey, registration fails gracefully and Settings shows a subtle notice.",
          },
        ],
      },
      {
        id: "fullscreen-auto-hide",
        heading: "Fullscreen Auto-Hide Behavior",
        blocks: [
          {
            kind: "paragraph",
            text: "When Hide in fullscreen is enabled (default), Dexlet hides only for true fullscreen games or video players — never for maximized or borderless desktop windows like Chrome, VS Code, Electron apps, or Discord.",
          },
          {
            kind: "list",
            items: [
              "Requires the foreground window to cover the entire monitor rectangle.",
              "Rejects Windows shell classes (Shell_TrayWnd, Shell_SecondaryTrayWnd, Progman, WorkerW) and Dexlet's own processes.",
              "Rejects maximized windows (IsZoomed) and windows with WS_CAPTION or WS_THICKFRAME.",
              "Accepts exclusive D3D fullscreen (QUNS_RUNNING_D3D_FULL_SCREEN) and borderless full-monitor F11/video windows.",
              "Pressing Ctrl+Alt+D summons Dexlet temporarily over fullscreen; exiting fullscreen clears that override.",
            ],
          },
        ],
      },
      {
        id: "settings-reference",
        heading: "Settings Reference",
        blocks: [
          {
            kind: "table",
            headers: ["Setting", "SQLite Key", "Default / Options"],
            rows: [
              ["Pet Name", "pet_profile.name", "\"Dex\" (max 24 chars, trimmed)"],
              ["Hide in fullscreen", "hide_in_fullscreen", "true (ON / OFF)"],
              ["Go quiet after (idle)", "idle_threshold_secs", "180 (presets: 2m, 3m, 5m, 10m)"],
              ["Focus rhythm", "pomodoro_*_mins", "25/5/15 (presets: 25/5/15, 45/10/15, 50/10/20)"],
              ["Stretch break nudge", "break_nudge_mins", "0 / Off (30m, 45m, 60m; skipped when an enabled Break reminder exists)"],
              ["Motion", "motion_style", "spring (Spring / Calm — Calm snaps springs immediately)"],
              ["Idle roaming", "idle_roam_enabled", "true (auto-paused in Calm mode)"],
              ["Show / hide shortcut", "toggle_hotkey", "ctrl+alt+d (5 presets incl. Off)"],
              ["Start with Windows", "autostart_enabled", "false (writes HKCU\\...\\Run \"Dexlet\")"],
            ],
          },
          {
            kind: "paragraph",
            text: "Settings also includes live Preview buttons for Water, Break, and Glide that trigger the matching overlay animation immediately via TriggerPreview.",
          },
        ],
      },
      {
        id: "tray-and-storage",
        heading: "System Tray & Local Data Path",
        blocks: [
          {
            kind: "paragraph",
            text: "The procedural 32×32 Aurora Mint tray icon exposes six actions: Open Dexlet (Stats popover), Show / Hide Dexlet (matching your active shortcut), Start / Pause Focus, Toggle Sleep, Reset Position, and Quit Dexlet.",
          },
          {
            kind: "code",
            title: "Local SQLite database paths",
            language: "text",
            code: `Windows:  ${SITE_CONFIG.dbPathWindows}\nUnix:     $XDG_DATA_HOME/dexlet/dexlet.db  (or ~/.local/share/dexlet/dexlet.db)\nOverride: Set DEXLET_DB_PATH to a custom file path (or :memory: for tests)`,
          },
        ],
      },
    ],
  },
];
