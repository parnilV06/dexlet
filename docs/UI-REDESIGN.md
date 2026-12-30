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
| **One shape that grows.** The pill becomes the panel; parts are tied to one property set so they cannot drift apart. | Clicking Dexlet opens one borderless glass island anchored to the pet, with the same rounded silhouette across every tab. |
| **Glass = backdrop + tint + rim + shadow.** One hairline rim, one soft shadow, no nested boxes. | The panel is a single rounded translucent dark slate card with one `1 px` ice-mint rim and one soft outer shadow. Rows are flat tonal fills. |
| **Restrained colour.** Accent is for what matters. | Aurora Mint is reserved for progress arcs, the single primary action, active checks, and the mascot. Text is ice-mint or calm slate. |
| **Calm style and reduced motion.** Movement can be turned down. | Settings exposes `Motion: Spring / Calm`. Calm settles every spring immediately. |
| **Pure core, tests without Windows.** Decisions live outside the OS layer. | `spring.rs`, popover placement, usage cleanup, and coding detection are pure functions with unit tests. |
| **Crisp font shaping instead of painted stroke glyphs.** | All popover text (including onboarding) is shaped by `cpui`'s native text stack. The overlay's stroke glyphs are gone. |

We explicitly did **not** copy Smooth's taskbar replacement, shell hooks, key
hooks, Claude/Codex integrations, up to 40 languages, or its compositor
architecture. Dexlet stays a small, zero-network companion.

---

## 2. Rendering stack decision

**Chosen: Path B — frameless, layered, translucent `cpui` popover anchored to
the pet, plus a pure Rust spring module.**

* `dexlet-overlay` stays `winit` + `softbuffer` + `tiny-skia` for the
  transparent mascot and its alpha hit-mask. The `WS_EX_TRANSPARENT` fix and
  global cursor polling are unchanged.
* `dexlet-ui` remains on `cpui 0.4` + `cpui-icons 0.4`, but is no longer a
  titled dashboard window. It opens as a `decorations(false)`,
  `transparent(true)`, `always_on_top(true)`, `skip_taskbar(true)`,
  `resizable(false)` popover. `cpui` renders per-pixel alpha on Windows, so the
  rounded card's transparent corners and shadow margin click straight through
  to the desktop.
* Real DWM blur/acrylic behind an `UpdateLayeredWindow` surface conflicts with
  per-pixel layered composition without a DirectComposition rewrite. We chose
  honest translucent glass (≈86–90 % opaque midnight slate plus a soft top
  sheen) over a fragile compositor experiment. The architecture keeps the door
  open to add DirectComposition later without touching `dexlet-core`.
* Why not Path A (Direct2D + DirectComposition): it would add a DirectX
  dependency, contradict the project's zero-DirectX guardrail, and lose
  `cpui`'s text editing (selection, clipboard, caret, IME) that Notes needs.

Trade-offs: no live wallpaper blur behind the panel; the glass still tints
with the wallpaper through its own alpha. Binary size stays small and there is
still zero WebView, zero Electron, and zero GPU toolkit.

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
* **Pet reactivity:** the pet stays visible while the popover is open. Task
  checks and focus changes still send `IpcMessage::TriggerReaction` /
  `PomodoroSync` to the overlay, which updates its mood, headphones prop, and
  the compact live status mini-pill beside the mascot.
* **Mini-pill:** while a Pomodoro is running, the overlay draws a small
  translucent capsule near the pet with a mint progress ring and tabular
  `MM:SS`. Clicking the pet opens the popover on Focus.
* **Dismissal:** `Esc`, clicking the close button, clicking the pet again, or
  clicking outside (the popover loses focus) collapses the panel. A pin button
  keeps it open when focus is lost. Unpinned dismissals animate opacity to 0
  before the process exits, so memory returns to `0 MB`.
* **Navigation:** one compact segmented pill bar (`Focus`, `Tasks`, `Notes`,
  `Remind`, `Stats`) plus a small gear icon for Settings. The active pill
  slides with a spring. Panels keep a stable height so switching does not
  jump; content fades and slides in.

---

## 4. Tokens

| Token | Value | Use |
| :--- | :--- | :--- |
| `GLASS_BASE` | `#08131E` at 88 % alpha | Panel fill |
| `GLASS_ROW` | `#FFFFFF` at 4 % / hover 7 % / active 10 % | Rows, hover, pressed |
| `RIM` | `#CBEFEB` at 10 % | Single hairline border |
| `AURORA_MINT` | `#2AEAB9` | Progress arcs, primary CTA, checks, pet |
| `ICE_MINT_MIST` | `#E6F4F1` / `#CBEFEB` | Primary text |
| `SLATE_TEXT` | `#8EA3B0` | Secondary text and labels |
| `MUTED_SLATE` | `#5F7483` | Disabled text, inactive tracks |
| `SWITCH_OFF` | `#2A3E4E` track, `#B7CBD4` thumb | Off switches (neutral, never green) |
| `DANGER` | `#EF6464` | Destructive hover only |

Typography: system UI font via `cpui`; sizes `12 / 13 / 14 / 17 / 22 / 34`;
tabular numerals for every timer, duration, and percentage.

Spacing: `4 / 6 / 8 / 12 / 16 / 20 / 24`. Shell padding `16`, row padding
`12 × 9`, gap `8`.

---

## 5. Motion

`dexlet-ui/src/spring.rs` implements a damped spring with exact semi-implicit
integration (`dt` clamped to `1/120 s` steps):

* Panel / pill slide: stiffness `420`, damping `34` (critically damped feel,
  no visible overshoot).
* Active tab indicator: stiffness `520`, damping `30`.
* Pet happy bounce and task check pop use stiffness `340`, damping `18` for a
  short, faint overshoot.
* Calm mode (`Motion: Calm` in Settings, or Windows "show animations" off):
  target is applied immediately, springs never wake the timer thread.
* Presentation: only values that changed request a repaint; when every spring
  is settled and no timer is due, the popover wakes only on input or IPC.

---

## 6. Copy rules

Product copy only. No mechanism words ("Autosaves 500 ms", "local-first",
"IME", "evaluated every 5s"). Examples: "Saved", "12 words", "Recent",
"Name your Dexlet", "Start Focus", "Quiet and out of the way".
