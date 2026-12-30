import { SITE_CONFIG } from "@/config/site";
import type { DocPage } from "./types";

export const DEVELOPER_GUIDE_PAGES: DocPage[] = [
  {
    slug: "architecture",
    title: "Architecture",
    shortTitle: "Architecture",
    description:
      "Dexlet's 3-crate Rust workspace split, zero-GPU UI rule, WS_EX_TRANSPARENT global cursor polling fix, HWND_TOPMOST keep-alive, and strict fullscreen classifier.",
    category: "Developer Guide",
    keywords: [
      "architecture",
      "crates",
      "dexlet-core",
      "dexlet-overlay",
      "dexlet-ui",
      "cpui",
      "tiny-skia",
      "softbuffer",
      "ws_ex_transparent",
      "hwnd_topmost",
    ],
    badges: ["Stable", "Rust 1.89+"],
    sections: [
      {
        id: "workspace-split",
        heading: "3-Crate Cargo Workspace Split",
        blocks: [
          {
            kind: "paragraph",
            text: "All Rust source code lives under src/ with Cargo resolver = \"2\". Dependencies flow strictly one way: both binaries depend on dexlet-core, and never on each other.",
          },
          {
            kind: "table",
            headers: ["Crate", "Stack", "Responsibilities"],
            rows: [
              [
                "dexlet-core (lib)",
                "rusqlite, chrono, serde, thiserror, windows-sys",
                "SQLite WAL storage, PlatformTracker (Win32 + stub), UsageTracker (self-excluded), PomodoroEngine, ReminderScheduler, dual-pipe IPC, Aurora palette.",
              ],
              [
                "dexlet-overlay (bin)",
                "winit 0.30, softbuffer 0.4, tiny-skia 0.11, ab_glyph 0.2, tray-icon 0.19",
                `Resident always-on-top mascot (${SITE_CONFIG.overlaySizeMb}), live Focus mini-pill, reminder toast pill, idle life & Desktop Glide, resident PomodoroEngine, tray, global hotkey thread.`,
              ],
              [
                "dexlet-ui (bin)",
                "cpui 0.4.0, cpui-icons 0.4.0",
                `On-demand borderless transparent glass popover (${SITE_CONFIG.uiSizeMb}, 392 × 552 logical px incl. 12 px shadow margin). Exits cleanly on dismissal for 0 MB idle RAM.`,
              ],
            ],
          },
          {
            kind: "callout",
            tone: "warn",
            title: "Non-negotiable UI split guardrail",
            text: "dexlet-overlay MUST use pure CPU winit + softbuffer + tiny-skia. dexlet-ui MUST use cpui + cpui-icons. GPU toolkits (eframe, egui, wgpu, glow, iced, DirectX/OpenGL), WebView/Electron/Tauri, and custom tiny-skia stroke-glyph widgets in dexlet-ui are forbidden.",
          },
        ],
      },
      {
        id: "hit-test-deadlock",
        heading: "WS_EX_TRANSPARENT Global Cursor Polling Fix",
        blocks: [
          {
            kind: "paragraph",
            text: "On Windows 11, calling window.set_cursor_hittest(false) over transparent pixels applies WS_EX_TRANSPARENT — which stops Windows from delivering WindowEvent::CursorMoved when the mouse later re-enters the mascot silhouette.",
          },
          {
            kind: "list",
            items: [
              "screen_cursor_to_local_logical converts global GetCursorPos coordinates minus window.inner_position() divided by scale_factor into window-local logical pixels.",
              "The overlay polls global cursor coordinates every 30 ms while inside the window bounding box (100 ms when outside) and toggles set_cursor_hittest(should_hit) only when the boolean changes.",
              "AlphaHitMask uses alpha >= 16 with 3.0 logical px forgiving padding, plus active regions for the visible Focus mini-pill, reminder toast buttons (Done / +5m / ×), and active drags.",
              "MouseInput falls back to live global cursor conversion if Windows delivers a click before a fresh CursorMoved event, guaranteeing first-click accuracy at 100%, 125%, and 150% DPI.",
            ],
          },
        ],
      },
      {
        id: "topmost-and-fullscreen",
        heading: "HWND_TOPMOST Keep-Alive & Fullscreen Classifier",
        blocks: [
          {
            kind: "paragraph",
            text: "Visibility is owned by VisibilityState { manual_hidden, summoned_over_fullscreen, fullscreen_detected } inside dexlet-overlay/src/visibility.rs. Effective visibility is !manual_hidden && (!fullscreen_detected || summoned_over_fullscreen).",
          },
          {
            kind: "list",
            items: [
              "Global hotkey runs via RegisterHotKey on a dedicated Win32 message thread (hotkey.rs) pumping GetMessageW and forwarding WM_HOTKEY into winit's EventLoopProxy<UserEvent>.",
              "While visible, window::force_always_on_top calls SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) without stealing focus.",
              "The pure, unit-tested is_true_fullscreen classifier in dexlet-core::platform rejects taskbar/shell classes, Dexlet's own windows, IsZoomed windows, and WS_CAPTION / WS_THICKFRAME desktop apps.",
            ],
          },
        ],
      },
    ],
  },
  {
    slug: "ipc-protocol",
    title: "IPC Protocol",
    shortTitle: "IPC Protocol",
    description:
      "Dual local Windows named pipes, NDJSON wire format, complete IpcMessage enum variants, and dexlet-ui --tab CLI contract.",
    category: "Developer Guide",
    keywords: ["ipc", "named pipe", "ndjson", "dexlet-ipc", "dexlet-ui-ipc", "cli", "--tab"],
    badges: ["Stable"],
    sections: [
      {
        id: "dual-pipes",
        heading: "Dual Local Named-Pipe Endpoints",
        blocks: [
          {
            kind: "paragraph",
            text: "Both processes run their own IpcServer concurrently without collisions by binding separate OS local endpoints. Zero TCP/network sockets are ever opened.",
          },
          {
            kind: "table",
            headers: ["Constant", "Windows Pipe", "Unix Fallback", "Owner"],
            rows: [
              ["DEFAULT_PIPE_NAME", "\\\\.\\pipe\\dexlet-ipc", "/tmp/dexlet-ipc.sock", "dexlet-overlay"],
              ["UI_PIPE_NAME", "\\\\.\\pipe\\dexlet-ui-ipc", "/tmp/dexlet-ui-ipc.sock", "dexlet-ui"],
            ],
          },
          {
            kind: "paragraph",
            text: "Messages are UTF-8 newline-delimited JSON (NDJSON) capped at 16,384 bytes (MAX_MESSAGE_BYTES). Windows clients retry ERROR_PIPE_BUSY via WaitNamedPipeW(..., 250) and servers reuse a single pipe handle across clients.",
          },
        ],
      },
      {
        id: "message-variants",
        heading: "IpcMessage Variants",
        blocks: [
          {
            kind: "code",
            title: "src/crates/dexlet-core/src/ipc.rs",
            language: "rust",
            code: `#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
pub enum IpcMessage {
    FocusTab { tab: DashboardTab },
    TriggerReaction { reaction: PetReaction },
    PomodoroSync {
        phase: PomodoroPhase,
        remaining_secs: u64,
        is_running: bool,
        completed_blocks: u32,
    },
    PomodoroCommand { command: PomodoroCommand }, // start|pause|resume|skip|reset|toggle
    WakePet,
    OpenPopover { tab: DashboardTab, dx: i32, dy: i32, work_w: i32, work_h: i32 },
    ClosePopover,
    OpenOnboarding { dx: i32, dy: i32, work_w: i32, work_h: i32 },
    SettingsUpdated,
    RemindersUpdated,
    TriggerPreview { preview: PreviewKind }, // water|break|glide
    TogglePomodoro,
    HotkeyStatus { preset: ToggleHotkey, registered: bool },
    Ping,
}`,
          },
          {
            kind: "code",
            title: "Example NDJSON wire frame",
            language: "json",
            code: `{"type":"pomodoro_sync","payload":{"phase":"focus","remaining_secs":1458,"is_running":true,"completed_blocks":2}}`,
          },
        ],
      },
      {
        id: "cli-contract",
        heading: "dexlet-ui CLI Flags & --tab Slugs",
        blocks: [
          {
            kind: "paragraph",
            text: "When no dexlet-ui process is listening on UI_PIPE_NAME, dexlet-overlay spawns the sibling binary with anchoring coordinates and an optional tab slug:",
          },
          {
            kind: "table",
            headers: ["Flag / Slug", "Accepted Values / Notes"],
            rows: [
              ["--tab <slug>", "stats (default), focus, tasks, notes, reminders, settings. Legacy aliases also supported: screen_time, pomodoro, todos, notepad."],
              ["--onboarding", "Opens directly onto the centered \"Name your Dexlet\" onboarding card."],
              ["--start-focus", "Signals the popover startup config to toggle Pomodoro."],
              ["--dx / --dy", "Logical pixel offset (i32) from the pet monitor's work-area origin."],
              ["--work-w / --work-h", "Logical monitor work-area dimensions (i32) used for mixed-DPI monitor matching."],
            ],
          },
        ],
      },
    ],
  },
  {
    slug: "database-schema",
    title: "Database Schema",
    shortTitle: "Database Schema",
    description:
      "SQLite WAL pragmas, schema v2 tables and migrations, DEXLET_DB_PATH override, and screen-time self-tracking exclusion.",
    category: "Developer Guide",
    keywords: ["sqlite", "wal", "schema", "tables", "migrations", "dexlet_db_path", "self-tracking"],
    badges: ["Stable"],
    sections: [
      {
        id: "wal-pragmas",
        heading: "SQLite WAL Pragmas & Concurrency",
        blocks: [
          {
            kind: "paragraph",
            text: "Every connection opened by dexlet-core::db::Storage applies these pragmas outside the migration transaction so WAL + concurrent access across dexlet-overlay and dexlet-ui never fail with SQLITE_BUSY:",
          },
          {
            kind: "code",
            title: "src/crates/dexlet-core/src/db/schema.sql (pragmas)",
            language: "sql",
            code: `PRAGMA journal_mode = WAL;\nPRAGMA synchronous = NORMAL;\nPRAGMA foreign_keys = ON;\nPRAGMA busy_timeout = 3000;`,
          },
          {
            kind: "paragraph",
            text: "Set the DEXLET_DB_PATH environment variable to point both binaries at an alternate file (or :memory: in tests).",
          },
        ],
      },
      {
        id: "tables",
        heading: "Tables (Schema v2)",
        blocks: [
          {
            kind: "table",
            headers: ["Table", "Key Columns & Purpose"],
            rows: [
              ["pet_profile", "id CHECK (id = 1), name, anchor_x, anchor_y, created_at. Onboarding is complete once row id = 1 exists."],
              ["settings", "key PRIMARY KEY, value. Key-value store for idle cutoff, Pomodoro durations, fullscreen hide, hotkey, motion_style, idle_roam_enabled, autostart."],
              ["app_usage_sessions", "id, app_exe, app_display_name, started_at, ended_at, duration_secs + idx_usage_started_at."],
              ["pomodoro_sessions", "id, phase (focus | short_break | long_break), planned_secs, actual_secs, completed, started_at, ended_at."],
              ["todos", "id, title, completed, sort_order, created_at, completed_at."],
              ["notes", "id, title, content, updated_at."],
              ["reminders", "id, title, kind (general | water | break), trigger_at, repeat_rule, enabled, last_fired_at."],
            ],
          },
          {
            kind: "callout",
            tone: "info",
            title: "Schema v2 migration",
            text: "Upgrades from schema v1 inspect PRAGMA table_info(reminders), add the kind column if missing, and seed Drink water (+60 min, every 1 hr) and Take a break (+30 min, every 1 hr) exactly once via default_reminders_seeded = 1.",
          },
        ],
      },
      {
        id: "self-tracking-exclusion",
        heading: "Self-Tracking Exclusion",
        blocks: [
          {
            kind: "paragraph",
            text: "Both UsageTracker and Storage::daily_usage_summary exclude dexlet-overlay.exe, dexlet-ui.exe, dexlet overlay, and dexlet ui (case-insensitive). Interacting with the mascot or popover never inflates Screen Time or skews Coding Share.",
          },
        ],
      },
    ],
  },
  {
    slug: "building-from-source",
    title: "Building from Source",
    shortTitle: "Building from Source",
    description:
      "Cargo commands, mandatory verification gate, LTO release profile, procedural .ico embedding, CI workflow, and branch/PR conventions.",
    category: "Developer Guide",
    keywords: ["build", "cargo", "rust", "clippy", "test", "release", "ico", "winresource", "ci", "lto"],
    badges: ["Stable", "Rust 1.89+"],
    sections: [
      {
        id: "prerequisites",
        heading: "Prerequisites & Verification Gate",
        blocks: [
          {
            kind: "paragraph",
            text: `Dexlet requires Rust ${SITE_CONFIG.msrv} (MSRV for cpui 0.4.0; src/Cargo.toml sets edition = "2021" and rust-version = "1.80"). Every pull request must pass all five commands cleanly with zero .unwrap() or .expect() calls in non-test code:`,
          },
          {
            kind: "code",
            title: "Verification gate (PowerShell)",
            language: "powershell",
            code: `${SITE_CONFIG.fmtCommand}\n${SITE_CONFIG.clippyCommand}\n${SITE_CONFIG.testCommand}\n${SITE_CONFIG.treeCommand}   # confirm zero GPU crates\n${SITE_CONFIG.buildCommand}`,
          },
          {
            kind: "paragraph",
            text: `Current workspace snapshot: ${SITE_CONFIG.testCount} unit tests across dexlet-core, dexlet-overlay, and dexlet-ui, including cpui::Offscreen rendering checks across every popover tab.`,
          },
        ],
      },
      {
        id: "release-profile",
        heading: "Release Profile & Packaging Polish",
        blocks: [
          {
            kind: "code",
            title: "src/Cargo.toml [profile.release]",
            language: "toml",
            code: `[profile.release]\nopt-level = "z"\nlto = true\ncodegen-units = 1\npanic = "abort"\nstrip = true`,
          },
          {
            kind: "list",
            items: [
              "Both binaries include #![cfg_attr(not(debug_assertions), windows_subsystem = \"windows\")] so release launches never flash a console window.",
              "Each binary's build.rs procedurally generates a multi-resolution .ico (16×16, 32×32, 48×48, 256×256) and embeds it via winresource alongside version metadata.",
              `Current stripped release binary sizes: ${SITE_CONFIG.overlayBinaryName} (${SITE_CONFIG.overlaySizeMb}) and ${SITE_CONFIG.uiBinaryName} (${SITE_CONFIG.uiSizeMb}), ${SITE_CONFIG.combinedSizeMb} combined.`,
              `Note on licensing: src/Cargo.toml declares dual licensing (${SITE_CONFIG.cargoLicense}).`,
            ],
          },
        ],
      },
      {
        id: "ci-and-workflow",
        heading: "CI Workflow & Contributing",
        blocks: [
          {
            kind: "paragraph",
            text: ".github/workflows/ci.yml runs on windows-latest for pushes to main/master and all pull requests, executing fmt --check, clippy -D warnings, test, and build --release with Cargo caching.",
          },
          {
            kind: "callout",
            tone: "tip",
            title: "Planned release automation",
            text: "A tag-triggered .github/workflows/release.yml workflow, portable ZIP bundling with SHA-256 checksums, Inno Setup installer, and MSIX packaging are on the V1 backlog.",
          },
        ],
      },
    ],
  },
];
