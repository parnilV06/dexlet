# Dexlet UI/UX Redesign — "The Pet Is the Interface"

This note records the design study, the rendering decision, and the concrete
geometry, token, and motion rules for the glass popover that replaced the
separate opaque dashboard. It is a design companion to `docs/LLD.md`.

---

## 1. What we borrowed from `fursonek/smooth`

Source studied: `docs/DESIGN.md`, `README.md`, and the crate roles (`motion`,
`shapes`, `compose`) of `fursonek/smooth`. Smooth is a Windows 11 shell; Dexlet
is a companion pet with a small set of daily tools. We took principles, not
features or code.

| Smooth idea | How Dexlet applies it |
| :--- | :--- |
| **Nothing runs when nothing happens.** Sleep between events. | The overlay still waits in `ControlFlow::WaitUntil`; the popover wakes only while a timer runs, a note debounce is pending, or a spring is moving. |
| **One shape that grows.** The pill becomes the panel; parts share one silhouette. | Clicking Dexlet opens one borderless glass island anchored to the pet, with the same rounded silhouette across every tab. |
| **Glass = tint + rim + shadow.** One hairline rim, one soft shadow, no nested boxes. | The panel is a single rounded translucent dark slate card with one `1 px` ice-mint rim and one soft outer shadow. Rows are flat tonal fills. |
| **Restrained colour.** Accent is for what matters. | Aurora Mint is reserved for progress arcs, the single primary action, active checks, and the mascot. Text is ice-mint or calm slate. |
| **Calm style and reduced motion.** Movement can be turned down. | Settings exposes `Motion: Spring / Calm`. Calm settles every spring immediately. |
| **Pure core, tests without Windows.** Decisions live outside the OS layer. | `spring.rs`, popover placement, usage cleanup, and coding detection are pure functions with unit tests. |
| **Crisp font shaping instead of painted stroke glyphs.** | All popover text (including onboarding) is shaped by `cpui`'s native text stack. The overlay's stroke-glyph UI is gone; only the mini-pill uses tiny seven-segment digits. |

We explicitly did **not** copy Smooth's taskbar replacement, shell hooks, key
hooks, Claude/Codex integrations, up to 40 languages, or its compositor
architecture. Dexlet stays a small, zero-network companion.

---

## 2. Rendering stack decision

**Chosen: Path B — frameless, layered, translucent `cpui` popover anchored to
the pet, plus a pure Rust spring module.**

* `dexlet-overlay` stays `winit` + `softbuffer` + `tiny-skia` for the
  transparent mascot, its alpha hit-mask, and the live mini-pill. The
  `WS_EX_TRANSPARENT` fix and global cursor polling are unchanged.
* `dexlet-ui` remains on `cpui 0.4` + `cpui-icons 0.4`, but is no longer a
  titled dashboard window. It opens as a `decorations(false)`,
  `transparent(true)`, `always_on_top(true)`, `skip_taskbar(true)`,
  `resizable(false)` popover. `cpui` keeps per-pixel alpha on Windows, so the
  rounded card's transparent corners and shadow margin show what is behind
  them. The narrow `12 px` shadow margin still belongs to the popover window;
  an unpinned click there dismisses the popover like any other outside click.
* Real DWM blur/acrylic behind a layered surface conflicts with per-pixel
  layered composition without a DirectComposition rewrite. We chose honest
  translucent glass (95 % opaque midnight slate plus a soft top sheen) over a
  fragile compositor experiment. The architecture keeps the door open to add
  DirectComposition later without touching `dexlet-core`.
* Why not Path A (Direct2D + DirectComposition): it would add a DirectX
  dependency, contradict the project's zero-DirectX guardrail, and lose
  `cpui`'s text editing (selection, clipboard, caret, IME) that Notes needs.

Trade-offs: no live wallpaper blur behind the panel; the glass still tints
with the wallpaper through its own alpha. The popover paints in thick opaque
surfaces with no acrylic backdrop, and the prompt cards use no nested borders.
Binary size stays small and there is still zero WebView, zero Electron, and
zero GPU toolkit.

---

## 3. Pet-anchored popover

* **Window footprint:** `392 × 552` logical px; `12 px` transparent margin all
  around for the soft shadow; visible panel `368 × 528`, radius `20 px`
  (capsules `999 px`, inner controls `10–12 px`).
* **Anchor maths (pure, tested in `dexlet-overlay/src/window.rs`):**
  * Let `P` be the mascot's screen rect and `W` the work area of the monitor
    that contains `P`'s centre (`EnumDisplayMonitors` + `GetMonitorInfoW`,
    falling back to the primary work area).
  * Horizontal: centre the panel over the pet, clamp inside `W` with an `8 px`
    margin.
  * Vertical: prefer **above** the pet with a `10 px` gap when it fits; else
    **below** with the same gap; else clamp inside `W`.
  * The overlay sends the resulting top-left offset from `W`'s origin, plus
    `W`'s logical size, via `IpcMessage::OpenPopover`.
* **Focus timer ownership:** the resident `dexlet-overlay` owns the
  `PomodoroEngine`. `dexlet-ui` sends `PomodoroCommand` (start / pause /
  resume / skip / reset) and mirrors the state the overlay pushes back as
  `PomodoroSync`. Closing the popover therefore never stops a running timer.
* **Pet reactivity:** the pet stays visible while the popover is open. Task
  checks send `IpcMessage::TriggerReaction`, and completed focus blocks
  trigger `TaskComplete` directly in the overlay; the overlay updates its
  mood, headphones prop, and mini-pill.
* **Mini-pill:** while a Pomodoro is running and the popover is closed, the
  overlay draws a small translucent capsule above the pet with a mint progress
  ring and seven-segment `MM:SS`. Clicking the pill opens the popover on
  Focus; clicking the pet opens it on Stats. A global show/hide hotkey
  (`Ctrl+Alt+D` by default) hides Dexlet into the background or summons it
  on top of everything, including fullscreen games.
* **Dismissal:** `Esc`, clicking the close button, clicking the pet again, or
  clicking outside (the popover loses focus) collapses the panel. A pin button
  keeps it open when focus is lost. Unpinned dismissals animate the panel out
  before the process exits, so memory returns to `0 MB`.
* **Navigation:** one compact segmented pill bar (`Focus`, `Tasks`, `Notes`,
  `Stats`, `Focus`, `Tasks`, `Notes`, `Remind`, with `Stats` first and default);
  the Settings gear sits in the header next to Pin and
  Close, and shows an outlined active state when Settings is open. The active
  pill slides with a spring. Panels keep a stable height so switching does not
  jump; content swaps in place. Onboarding is a separate centered glass card
  inside the same popover.

---

## 4. Tokens

| Token | Value | Use |
| :--- | :--- | :--- |
| `GLASS` | `#08131E` at 95 % alpha | Panel fill (crisp over text-heavy apps) |
| `GLASS_SOFT` | `#0E2130` at 55 % alpha | Top sheen band |
| `ROW_TINT` | `#FFFFFF` at 4.5 % alpha | Flat row fills |
| `ROW_TINT_HOVER` | `#FFFFFF` at 8.5 % alpha | Hovered rows and list items |
| `RIM` | `#CBEFEB` at 10 % alpha | Single hairline border |
| `AURORA_MINT` | `#2AEAB9` | Progress arcs, primary CTA, checks, pet |
| `MIST` | `#E6F4F1` | Primary text |
| `SLATE_TEXT` | `#8EA3B0` | Secondary text and labels |
| `MUTED_SLATE` | `#5F7483` | Disabled text, inactive tracks |
| `TRACK` | `#FFFFFF` at 8 % alpha | Progress arcs, bars, dot tracks |
| `SWITCH_OFF` | `#C3D5DC` thumb (cpui default neutral) | Off switches (neutral, never green) |
| `DANGER` | `#EF6464` | Destructive hover only |

Typography: system UI font via `cpui`; theme sizes `11.5 / 13.5 / 15 / 18`
(heading `16` for the pet name, `30` bold for the Focus ring and the Stats
share); tabular numerals for every timer, duration, and percentage.

Spacing: `4 / 6 / 8 / 10 / 12 / 14 / 20`; shell padding `14`, row padding
`10 × 8`, main gap `10`, content height `398`.

---

## 5. Motion

`dexlet-ui/src/spring.rs` implements a damped spring with exact semi-implicit
integration (`dt` clamped to `1/120 s` steps):

* Panel entrance/exit: stiffness `420`, damping `34`, stepped every `16 ms`
  by the fast timer thread while moving; opacity and a small scale/rise use
  the same progress. Exit is capped at `220 ms` before the process quits.
* Tab indicator and switches: `cpui`'s built-in spring motion.
* Calm mode (`Motion: Calm` in Settings): targets apply immediately and the
  fast `16 ms` wake mode is never requested.
* Presentation: only values that changed request a repaint; when the entrance
  spring has settled and no timer or note debounce is due, the popover wakes
  on input or IPC only.

---

## 6. Copy rules

Product copy only. No mechanism words ("Autosaves 500 ms", "local-first",
"IME", "evaluated every 5s"). Examples: "Saved", "12 words", "Recent",
"Name your Dexlet", "Start Focus", "Ready when you are", "Today · 1:00 PM · Once".
