//! Resident `dexlet-overlay` process: frameless transparent mascot, live status
//! mini-pill, pet-attached glass popover launcher, and native system tray.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod drag;
mod hit_test;
mod hotkey;
mod pet;
mod render;
mod roam;
mod sound;
mod toast;
mod tray;
mod visibility;
mod window;

use std::num::NonZeroU32;
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::{Local, Timelike};
use dexlet_core::ipc::UI_PIPE_NAME;
use dexlet_core::{
    default_platform_tracker, send_ipc_message, AppSettings, DashboardTab, IpcMessage, IpcServer,
    PetReaction, PlatformTracker, PomodoroCommand, PomodoroEngine, PomodoroPhase, PreviewKind,
    Reminder, ReminderKind, ReminderScheduler, SoundCue, Storage, ToggleHotkey, UsageTracker,
    DEFAULT_PIPE_NAME,
};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::window::{Window, WindowId};

use crate::drag::{DragController, ReleaseOutcome};
use crate::hit_test::{is_inside_canvas_logical_sized, screen_cursor_to_local_logical};
use crate::hotkey::HotkeyService;
use crate::pet::{PetContext, PetStateMachine};
use crate::render::pill::PillState;
use crate::render::toast::{ToastVisual, TOAST_CANVAS_LOGICAL_H};
use crate::render::{OverlayRenderer, MASCOT_ANCHOR_X, MASCOT_ANCHOR_Y};
use crate::roam::{RoamCancel, RoamFrame, RoamGuards, RoamState, TrickKind};
use crate::sound::{SoundEngine, SoundGuards};
use crate::toast::{ToastAction, ToastItem, ToastState};
use crate::tray::{OverlayTray, TrayAction};
use crate::visibility::VisibilityState;
use crate::window::{
    logical_work_offset, logical_work_size, popover_placement, toast_placement,
    work_area_for_point, CANVAS_LOGICAL_SIZE, POPOVER_WINDOW_H, POPOVER_WINDOW_W,
};

const ENGINE_TICK_INTERVAL: Duration = Duration::from_secs(1);
const REMINDER_CHECK_INTERVAL: Duration = Duration::from_secs(5);
const KEY_BREAK_NUDGE_MINS: &str = "break_nudge_mins";
const HITTEST_POLL_INSIDE: Duration = Duration::from_millis(30);
const HITTEST_POLL_OUTSIDE: Duration = Duration::from_millis(100);

/// Mascot footprint in logical overlay pixels used as the popover anchor.
const MASCOT_FOOTPRINT_W: f64 = 56.0;
const MASCOT_FOOTPRINT_H: f64 = 52.0;

/// Current glide environment: `(home top-left, window size, monitor work area)`.
type RoamEnv = ((i32, i32), (i32, i32), window::WorkArea);

/// Events forwarded to the `winit` event loop from background threads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UserEvent {
    ToggleHotkey,
}

/// Result of clicking the mascot or its live Focus mini-pill.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PetClick {
    Onboarding,
    ClosePopover,
    OpenTab(DashboardTab),
}

/// Pure click routing: the live mini-pill jumps straight to Focus, while a
/// plain pet click toggles the popover on the default `Stats` tab.
fn pet_click_action(needs_onboarding: bool, pill_hit: bool, popover_open: bool) -> PetClick {
    if needs_onboarding {
        PetClick::Onboarding
    } else if pill_hit {
        PetClick::OpenTab(DashboardTab::Pomodoro)
    } else if popover_open {
        PetClick::ClosePopover
    } else {
        PetClick::OpenTab(DashboardTab::ScreenTime)
    }
}

fn start_hotkey_service(preset: ToggleHotkey, proxy: &EventLoopProxy<UserEvent>) -> HotkeyService {
    let proxy = proxy.clone();
    HotkeyService::start(preset, move || {
        let _ = proxy.send_event(UserEvent::ToggleHotkey);
    })
}

struct OverlayApp {
    storage: Storage,
    settings: AppSettings,
    platform: Box<dyn PlatformTracker>,
    usage_tracker: UsageTracker,
    reminders: ReminderScheduler,
    ipc_server: Option<IpcServer>,
    tray: Option<OverlayTray>,
    pet: PetStateMachine,
    sound: SoundEngine,
    pomodoro: PomodoroEngine,
    last_ui_pomodoro_sync: Option<(PomodoroPhase, u64, bool, u32)>,
    last_ui_sync_push: Instant,
    drag: DragController,
    modifiers: ModifiersState,
    window: Option<Arc<Window>>,
    surface: Option<softbuffer::Surface<Arc<Window>, Arc<Window>>>,
    renderer: Option<OverlayRenderer>,
    last_hittest: bool,
    last_cursor_local: (f64, f64),
    visibility: VisibilityState,
    applied_visible: bool,
    proxy: EventLoopProxy<UserEvent>,
    hotkey: HotkeyService,
    hotkey_preset: ToggleHotkey,
    hotkey_registered: bool,
    next_engine_tick: Instant,
    next_hittest_poll: Instant,
    last_reminder_check: Instant,
    continuous_active_secs: u64,
    pet_ctx: PetContext,
    popover_open_tab: Option<DashboardTab>,
    needs_onboarding: bool,
    onboarding_opened: bool,
    toast: ToastState,
    toast_canvas_active: bool,
    roam: RoamState,
    roam_home: Option<(i32, i32)>,
    roam_frame: Option<RoamFrame>,
    break_nudge_mins: u64,
    motion_calm: bool,
}

impl OverlayApp {
    fn new(storage: Storage, proxy: EventLoopProxy<UserEvent>) -> Self {
        let now = Instant::now();
        let settings = storage.load_app_settings().unwrap_or_default();
        let personality = settings.pet_personality;
        let roam_interval_mins = settings.roam_interval_mins;
        let hotkey_preset = storage.load_toggle_hotkey().unwrap_or_default();
        let hotkey = start_hotkey_service(hotkey_preset, &proxy);
        let hotkey_registered = hotkey.registered();
        let tray = OverlayTray::new(hotkey_preset);
        let needs_onboarding = storage.get_pet_profile().ok().flatten().is_none();
        let ipc_server = IpcServer::start_default().ok();
        let break_nudge_mins = storage
            .get_setting(KEY_BREAK_NUDGE_MINS)
            .ok()
            .flatten()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);
        let motion_calm = storage
            .get_setting("motion_style")
            .ok()
            .flatten()
            .is_some_and(|v| v.eq_ignore_ascii_case("calm"));

        Self {
            storage,
            settings,
            platform: default_platform_tracker(),
            usage_tracker: UsageTracker::new(),
            reminders: ReminderScheduler::new(),
            ipc_server,
            tray,
            pet: PetStateMachine::with_personality(now, personality),
            sound: SoundEngine::new(),
            pomodoro: PomodoroEngine::new(),
            last_ui_pomodoro_sync: None,
            last_ui_sync_push: Instant::now(),
            drag: DragController::new(),
            modifiers: ModifiersState::empty(),
            window: None,
            surface: None,
            renderer: None,
            last_hittest: true,
            last_cursor_local: (0.0, 0.0),
            visibility: VisibilityState::new(),
            applied_visible: true,
            proxy,
            hotkey,
            hotkey_preset,
            hotkey_registered,
            next_engine_tick: now + ENGINE_TICK_INTERVAL,
            next_hittest_poll: now,
            last_reminder_check: now,
            continuous_active_secs: 0,
            pet_ctx: PetContext::default(),
            popover_open_tab: None,
            needs_onboarding,
            onboarding_opened: false,
            toast: ToastState::new(now),
            toast_canvas_active: false,
            roam: RoamState::with_config(now, roam_interval_mins, personality),
            roam_home: None,
            roam_frame: None,
            break_nudge_mins,
            motion_calm,
        }
    }

    fn saved_anchor(&self) -> Option<(i32, i32)> {
        self.storage
            .get_pet_profile()
            .ok()
            .flatten()
            .map(|p| (p.anchor_x, p.anchor_y))
    }

    fn sound_guards(&self) -> SoundGuards {
        SoundGuards {
            enabled: self.settings.sound_enabled,
            volume: self.settings.sound_volume,
            asleep: self.pet.is_manual_sleep() || self.pet_ctx.is_deep_sleep,
            manual_hidden: self.visibility.manual_hidden(),
            fullscreen_suppressed: self.visibility.fullscreen_detected()
                && !self.visibility.summoned_over_fullscreen(),
            focus_active: self.pomodoro.phase() == PomodoroPhase::Focus,
            personality: self.settings.pet_personality,
        }
    }

    fn play_sound(&mut self, cue: SoundCue, now: Instant) {
        let guards = self.sound_guards();
        self.sound.play(cue, &guards, now);
    }

    fn enqueue_reminder_toast(&mut self, reminder: &Reminder, now: Instant) {
        self.pet.wake();
        let item = ToastItem {
            title: reminder.title.clone(),
            subtitle: reminder_toast_subtitle(reminder),
            kind: reminder.kind,
        };
        self.toast.enqueue(item, now);
        self.pet.trigger_reminder_mood(reminder.kind, now);
        let cue = match reminder.kind {
            ReminderKind::Water => SoundCue::ReminderWater,
            ReminderKind::Break => SoundCue::ReminderBreak,
            ReminderKind::General => SoundCue::ReminderGeneral,
        };
        self.play_sound(cue, now);
    }

    fn handle_toast_action(&mut self, action: ToastAction, now: Instant) {
        if self.toast.apply(action, now).is_some() {
            match action {
                ToastAction::Done => {
                    self.pet.trigger_reaction(PetReaction::TaskComplete, now);
                    self.play_sound(SoundCue::TaskComplete, now);
                }
                ToastAction::Snooze => {
                    self.pet.trigger_pet_clicked(now);
                    self.play_sound(SoundCue::PetPlayful, now);
                }
                ToastAction::Dismiss => {}
            }
        }
    }

    fn perform_preview(&mut self, preview: PreviewKind, now: Instant) {
        match preview {
            PreviewKind::Water => {
                self.toast.enqueue(
                    ToastItem {
                        title: "Time to drink water".to_owned(),
                        subtitle: "Preview · Every 1 hr".to_owned(),
                        kind: ReminderKind::Water,
                    },
                    now,
                );
                self.pet.trigger_reminder_mood(ReminderKind::Water, now);
                self.sound.play_preview(
                    SoundCue::ReminderWater,
                    self.settings.sound_enabled,
                    self.settings.sound_volume,
                    now,
                );
            }
            PreviewKind::Break => {
                self.toast.enqueue(
                    ToastItem {
                        title: "Take a stretch break".to_owned(),
                        subtitle: "Preview · Every 1 hr".to_owned(),
                        kind: ReminderKind::Break,
                    },
                    now,
                );
                self.pet.trigger_reminder_mood(ReminderKind::Break, now);
                self.sound.play_preview(
                    SoundCue::ReminderBreak,
                    self.settings.sound_enabled,
                    self.settings.sound_volume,
                    now,
                );
            }
            PreviewKind::Glide => self.preview_trick(TrickKind::Glide, now),
            PreviewKind::Peek => self.preview_trick(TrickKind::PeekABoo, now),
            PreviewKind::Loop => self.preview_trick(TrickKind::SkyLoop, now),
        }
    }

    fn preview_trick(&mut self, kind: TrickKind, now: Instant) {
        // Explicit user-triggered trick preview cleanly closes the popover and
        // any active toast first so tick_roam never cancels it immediately.
        if self.popover_open_tab.is_some() {
            self.close_popover();
        }
        if self.toast.is_active() {
            let _ = self.toast.apply(ToastAction::Dismiss, now);
            self.sync_toast_canvas(self.visibility.is_visible());
        }
        if self.roam.is_active() {
            self.cancel_roam(now, RoamCancel::SnapHome);
        }
        let Some((home, win, area)) = self.current_roam_env() else {
            return;
        };
        let mut guards = self.roam_guards();
        guards.awake = true;
        guards.popover_open = false;
        guards.roam_enabled = true;
        guards.toast_active = false;
        guards.focus_active = false;
        guards.dragging = false;
        if !guards.can_start() {
            return;
        }
        if self
            .roam
            .trigger_kind_now(kind, now, home, win, area, &guards)
        {
            self.roam_home = Some(home);
            self.sound.play_preview(
                SoundCue::Glide,
                self.settings.sound_enabled,
                self.settings.sound_volume,
                now,
            );
            if let Some(frame) = self.roam.tick(now, home, win, area, &guards) {
                self.apply_roam_frame(frame);
            }
        }
    }

    fn current_roam_env(&self) -> Option<RoamEnv> {
        let window = self.window.as_ref()?;
        let outer = window.outer_position().ok()?;
        let inner = window.inner_size();
        let scale = window.scale_factor();
        let center = (
            outer.x + (f64::from(MASCOT_ANCHOR_X) * scale).round() as i32,
            outer.y + (f64::from(MASCOT_ANCHOR_Y) * scale).round() as i32,
        );
        let area = work_area_for_point(center);
        Some((
            (outer.x, outer.y),
            (inner.width as i32, inner.height as i32),
            area,
        ))
    }

    fn roam_guards(&self) -> RoamGuards {
        let phase = self.pomodoro.phase();
        RoamGuards {
            awake: !self.pet.is_manual_sleep() && !self.pet_ctx.is_deep_sleep,
            visible: self.visibility.is_visible(),
            manual_hidden: self.visibility.manual_hidden(),
            fullscreen_suppressed: self.visibility.fullscreen_detected()
                && !self.visibility.summoned_over_fullscreen(),
            popover_open: self.popover_open_tab.is_some(),
            dragging: self.drag.is_dragging(),
            toast_active: self.toast.is_active(),
            roam_enabled: self.settings.idle_roam_enabled,
            calm_mode: self.motion_calm,
            focus_active: matches!(phase, PomodoroPhase::Focus),
        }
    }

    fn apply_roam_frame(&mut self, frame: RoamFrame) {
        if let Some(window) = self.window.as_ref() {
            window.set_outer_position(PhysicalPosition::new(frame.x, frame.y));
        }
        self.roam_frame = Some(frame);
    }

    fn cancel_roam(&mut self, now: Instant, mode: RoamCancel) {
        if !self.roam.is_active() {
            return;
        }
        let fallback_home = self
            .roam_home
            .or_else(|| self.saved_anchor())
            .unwrap_or((0, 0));
        if let Some(pos) = self.roam.cancel(now, mode, fallback_home) {
            self.roam_frame = None;
            self.roam_home = None;
            if let Some(window) = self.window.as_ref() {
                window.set_outer_position(PhysicalPosition::new(pos.0, pos.1));
            }
            self.reanchor_popover();
        }
    }

    /// Advance Desktop Glide. Never writes the saved anchor; returns the
    /// window to its exact resting anchor on completion or cancellation.
    fn tick_roam(&mut self, now: Instant) {
        let guards = self.roam_guards();
        if self.roam.is_active() {
            let must_cancel = !guards.awake
                || guards.manual_hidden
                || !guards.visible
                || guards.fullscreen_suppressed
                || guards.popover_open
                || guards.dragging
                || guards.calm_mode
                || self.pomodoro.phase() == PomodoroPhase::Focus;
            if must_cancel {
                let mode = if guards.popover_open {
                    RoamCancel::GlideHome
                } else {
                    RoamCancel::SnapHome
                };
                self.cancel_roam(now, mode);
                return;
            }
            let Some(origin_home) = self.roam_home else {
                self.cancel_roam(now, RoamCancel::SnapHome);
                return;
            };
            let Some((_, win, area)) = self.current_roam_env() else {
                self.cancel_roam(now, RoamCancel::SnapHome);
                return;
            };
            match self.roam.tick(now, origin_home, win, area, &guards) {
                Some(frame) => self.apply_roam_frame(frame),
                None => {
                    self.roam_frame = None;
                    self.roam_home = None;
                    if let Some(window) = self.window.as_ref() {
                        window.set_outer_position(PhysicalPosition::new(
                            origin_home.0,
                            origin_home.1,
                        ));
                    }
                    self.reanchor_popover();
                }
            }
            return;
        }

        if !self.visibility.is_visible() || guards.dragging {
            return;
        }
        let Some(due) = self.roam.next_at() else {
            return;
        };
        if now < due || !guards.can_start() {
            return;
        }
        let Some((home, win, area)) = self.current_roam_env() else {
            return;
        };
        self.roam_home = Some(home);
        match self.roam.tick(now, home, win, area, &guards) {
            Some(frame) => {
                self.play_sound(SoundCue::Glide, now);
                self.apply_roam_frame(frame);
            }
            None => self.roam_home = None,
        }
    }

    fn current_toast_visual(&self) -> Option<ToastVisual> {
        if !self.visibility.is_visible() {
            return None;
        }
        let item = self.toast.active()?;
        let window = self.window.as_ref()?;
        let outer = window.outer_position().ok()?;
        let scale = window.scale_factor();
        let center = (
            outer.x + (f64::from(MASCOT_ANCHOR_X) * scale).round() as i32,
            outer.y + (f64::from(MASCOT_ANCHOR_Y) * scale).round() as i32,
        );
        let area = work_area_for_point(center);
        let placement = toast_placement((outer.x, outer.y), scale, MASCOT_ANCHOR_Y, area);
        Some(ToastVisual {
            title: item.title.clone(),
            subtitle: item.subtitle.clone(),
            kind: item.kind,
            queued: self.toast.queued_count().min(9) as u32,
            placement,
        })
    }

    fn sync_toast_canvas(&mut self, display_allowed: bool) {
        let want = display_allowed && self.toast.is_active();
        if want == self.toast_canvas_active {
            return;
        }
        let height = if want {
            f64::from(TOAST_CANVAS_LOGICAL_H)
        } else {
            CANVAS_LOGICAL_SIZE
        };
        if let Some(window) = self.window.as_ref() {
            let _ = window.request_inner_size(LogicalSize::new(CANVAS_LOGICAL_SIZE, height));
        }
        self.toast_canvas_active = want;
    }

    fn tick_toast(&mut self, now: Instant) {
        let display_allowed = self.visibility.is_visible();
        let (lx, ly) = self.resolve_local_logical_cursor();
        let hovered = self
            .renderer
            .as_ref()
            .is_some_and(|renderer| renderer.toast_contains(lx, ly));
        let _ = self.toast.tick(now, hovered, display_allowed);
        self.sync_toast_canvas(display_allowed);
    }

    fn render_frame(&mut self) {
        if !self.visibility.is_visible() {
            return;
        }
        let (Some(window), Some(surface), Some(renderer)) = (
            self.window.as_ref(),
            self.surface.as_mut(),
            self.renderer.as_mut(),
        ) else {
            return;
        };

        if !renderer.is_dirty() {
            return;
        }

        let size = window.inner_size();
        let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else {
            return;
        };

        if surface.resize(w, h).is_err() {
            return;
        }
        renderer.resize(w.get(), h.get(), window.scale_factor());

        if let Ok(mut buffer) = surface.buffer_mut() {
            if renderer.render_if_dirty(&mut buffer) {
                let _ = buffer.present();
            }
        }
    }

    fn set_hittest(&mut self, is_hit: bool) {
        let Some(window) = self.window.as_ref() else {
            return;
        };
        if is_hit != self.last_hittest && window.set_cursor_hittest(is_hit).is_ok() {
            self.last_hittest = is_hit;
        }
    }

    fn should_hit_logical(&self, lx: f64, ly: f64, scale: f64) -> bool {
        if self.drag.is_dragging() {
            return true;
        }
        if self
            .renderer
            .as_ref()
            .is_some_and(|r| r.toast_contains(lx, ly))
        {
            return true;
        }
        if self.renderer.as_ref().is_some_and(|r| r.pill().hit(lx, ly)) {
            return true;
        }
        self.renderer
            .as_ref()
            .is_some_and(|r| r.hit_mask().is_hit_forgiving(lx, ly, scale))
    }

    fn update_cursor_hittest(&mut self, phys_x: f64, phys_y: f64) {
        let scale = self.window.as_ref().map_or(1.0, |w| w.scale_factor());
        let s = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        let is_hit = self.should_hit_logical(phys_x / s, phys_y / s, s);
        self.set_hittest(is_hit);
    }

    /// Resolve window-local logical cursor coordinates using global Win32 cursor
    /// polling so clicks immediately after `set_cursor_hittest(true)` never see
    /// stale `(0.0, 0.0)` coordinates.
    fn resolve_local_logical_cursor(&mut self) -> (f64, f64) {
        if let (Some(window), Some(screen_pos)) =
            (self.window.as_ref(), self.platform.cursor_position())
        {
            let scale = window.scale_factor();
            if let Ok(origin) = window.inner_position() {
                if let Some((lx, ly)) =
                    screen_cursor_to_local_logical(screen_pos, (origin.x, origin.y), scale)
                {
                    self.last_cursor_local = (lx * scale, ly * scale);
                    return (lx, ly);
                }
            }
        }
        self.logical_cursor()
    }

    /// Poll global screen cursor coordinates so `WS_EX_TRANSPARENT` can never
    /// deadlock `WindowEvent::CursorMoved` when re-entering the mascot silhouette.
    fn poll_global_hittest(&mut self) -> Duration {
        if !self.visibility.is_visible() {
            return HITTEST_POLL_OUTSIDE;
        }
        let (Some(window), Some(screen_pos)) =
            (self.window.as_ref(), self.platform.cursor_position())
        else {
            return HITTEST_POLL_OUTSIDE;
        };
        let scale = window.scale_factor();
        let Ok(origin) = window.inner_position() else {
            return HITTEST_POLL_OUTSIDE;
        };
        let Some((lx, ly)) =
            screen_cursor_to_local_logical(screen_pos, (origin.x, origin.y), scale)
        else {
            return HITTEST_POLL_OUTSIDE;
        };

        let (canvas_w, canvas_h) = self.renderer.as_ref().map_or(
            (CANVAS_LOGICAL_SIZE as f32, CANVAS_LOGICAL_SIZE as f32),
            |r| r.canvas_logical_size(),
        );
        let inside =
            is_inside_canvas_logical_sized(lx, ly, f64::from(canvas_w), f64::from(canvas_h));
        if inside {
            self.last_cursor_local = (lx * scale, ly * scale);
            let is_hit = self.should_hit_logical(lx, ly, scale);
            self.set_hittest(is_hit);
            HITTEST_POLL_INSIDE
        } else {
            if !self.drag.is_dragging() {
                self.set_hittest(false);
            }
            if self.drag.is_dragging() {
                HITTEST_POLL_INSIDE
            } else {
                HITTEST_POLL_OUTSIDE
            }
        }
    }

    fn current_screen_cursor(&self) -> (i32, i32) {
        if let Some(pos) = self.platform.cursor_position() {
            return pos;
        }
        if let Some(window) = self.window.as_ref() {
            if let Ok(outer) = window.outer_position() {
                return (
                    outer.x.saturating_add(self.last_cursor_local.0 as i32),
                    outer.y.saturating_add(self.last_cursor_local.1 as i32),
                );
            }
        }
        (
            self.last_cursor_local.0 as i32,
            self.last_cursor_local.1 as i32,
        )
    }

    fn logical_cursor(&self) -> (f64, f64) {
        let scale = self.window.as_ref().map_or(1.0, |w| w.scale_factor());
        let s = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        (self.last_cursor_local.0 / s, self.last_cursor_local.1 / s)
    }

    fn mascot_screen_center(&self) -> Option<(f32, f32)> {
        let window = self.window.as_ref()?;
        let outer = window.outer_position().ok()?;
        let scale = window.scale_factor() as f32;
        Some((
            outer.x as f32 + MASCOT_ANCHOR_X * scale,
            outer.y as f32 + MASCOT_ANCHOR_Y * scale,
        ))
    }

    /// Compute the edge-aware popover anchor relative to the pet's monitor:
    /// `(dx, dy, work_w, work_h)` in logical pixels.
    fn compute_anchor(&self) -> Option<(i32, i32, i32, i32)> {
        let window = self.window.as_ref()?;
        let outer = window.outer_position().ok()?;
        let scale = window.scale_factor();
        let s = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };

        let cxf = f64::from(outer.x) + f64::from(MASCOT_ANCHOR_X) * s;
        let cyf = f64::from(outer.y) + f64::from(MASCOT_ANCHOR_Y) * s;
        let half_w = MASCOT_FOOTPRINT_W * 0.5 * s;
        let half_h = MASCOT_FOOTPRINT_H * 0.5 * s;
        let pet = (
            (cxf - half_w).round() as i32,
            (cyf - half_h).round() as i32,
            (cxf + half_w).round() as i32,
            (cyf + half_h).round() as i32,
        );
        let center = ((pet.0 + pet.2) / 2, (pet.1 + pet.3) / 2);
        let area = work_area_for_point(center);
        let pop_w = (f64::from(POPOVER_WINDOW_W) * s).round() as i32;
        let pop_h = (f64::from(POPOVER_WINDOW_H) * s).round() as i32;
        let placement = popover_placement(pet, pop_w, pop_h, area);
        let (dx, dy) = logical_work_offset(placement, area, s);
        let (ww, wh) = logical_work_size(area, s);
        Some((dx, dy, ww, wh))
    }

    fn spawn_ui(args: &[&str]) -> bool {
        let Ok(current_exe) = std::env::current_exe() else {
            return false;
        };
        let Some(dir) = current_exe.parent() else {
            return false;
        };
        let exe_name = if cfg!(windows) {
            "dexlet-ui.exe"
        } else {
            "dexlet-ui"
        };
        let ui_path = dir.join(exe_name);
        Command::new(ui_path).args(args).spawn().is_ok()
    }

    fn open_popover(&mut self, tab: DashboardTab) {
        self.cancel_roam(Instant::now(), RoamCancel::SnapHome);
        let Some((dx, dy, work_w, work_h)) = self.compute_anchor() else {
            return;
        };
        let msg = IpcMessage::OpenPopover {
            tab,
            dx,
            dy,
            work_w,
            work_h,
        };
        if send_ipc_message(UI_PIPE_NAME, &msg).is_ok() {
            self.popover_open_tab = Some(tab);
            self.push_pomodoro_sync(true);
            self.push_hotkey_status();
            return;
        }
        let slug = tab.slug();
        let dxs = dx.to_string();
        let dys = dy.to_string();
        let wws = work_w.to_string();
        let whs = work_h.to_string();
        if Self::spawn_ui(&[
            "--tab", slug, "--dx", &dxs, "--dy", &dys, "--work-w", &wws, "--work-h", &whs,
        ]) {
            self.popover_open_tab = Some(tab);
            self.last_ui_pomodoro_sync = None;
            self.push_hotkey_status();
        }
    }

    /// Tell the open popover whether the global hotkey is active.
    fn push_hotkey_status(&self) {
        if self.popover_open_tab.is_none() {
            return;
        }
        let _ = send_ipc_message(
            UI_PIPE_NAME,
            &IpcMessage::HotkeyStatus {
                preset: self.hotkey_preset,
                registered: self.hotkey_registered,
            },
        );
    }

    /// Restart the global hotkey when the preset changes and sync tray/popover.
    fn apply_hotkey(&mut self, preset: ToggleHotkey) {
        self.hotkey.stop();
        self.hotkey = start_hotkey_service(preset, &self.proxy);
        self.hotkey_preset = preset;
        self.hotkey_registered = self.hotkey.registered();
        if let Some(tray) = self.tray.as_ref() {
            tray.set_toggle_hotkey_label(preset);
        }
        self.push_hotkey_status();
    }

    /// Toggle the mascot between visible and tucked away without exiting.
    fn toggle_visibility(&mut self, now: Instant) {
        let _ = self.visibility.toggle();
        self.apply_visibility(now);
    }

    /// Apply the visibility state machine to the real window, preserving
    /// `HWND_TOPMOST` and collapsing the popover whenever Dexlet hides.
    fn apply_visibility(&mut self, now: Instant) {
        let visible = self.visibility.is_visible();
        if !visible {
            self.cancel_roam(now, RoamCancel::SnapHome);
        }
        if !visible && self.popover_open_tab.is_some() {
            self.close_popover();
        }
        let Some(window) = self.window.as_ref() else {
            return;
        };
        if visible {
            window::force_always_on_top(window);
        }
        if visible != self.applied_visible {
            window.set_visible(visible);
            self.applied_visible = visible;
            if visible {
                if let Some(renderer) = self.renderer.as_mut() {
                    renderer.mark_dirty();
                }
                window.request_redraw();
                self.next_hittest_poll = now;
            }
        }
    }

    fn open_onboarding(&mut self) {
        let Some((dx, dy, work_w, work_h)) = self.compute_anchor() else {
            return;
        };
        let msg = IpcMessage::OpenOnboarding {
            dx,
            dy,
            work_w,
            work_h,
        };
        if send_ipc_message(UI_PIPE_NAME, &msg).is_ok() {
            return;
        }
        let dxs = dx.to_string();
        let dys = dy.to_string();
        let wws = work_w.to_string();
        let whs = work_h.to_string();
        let _ = Self::spawn_ui(&[
            "--onboarding",
            "--dx",
            &dxs,
            "--dy",
            &dys,
            "--work-w",
            &wws,
            "--work-h",
            &whs,
        ]);
    }

    fn close_popover(&mut self) {
        let _ = send_ipc_message(UI_PIPE_NAME, &IpcMessage::ClosePopover);
        self.popover_open_tab = None;
    }

    fn reanchor_popover(&mut self) {
        let Some(tab) = self.popover_open_tab else {
            return;
        };
        let Some((dx, dy, work_w, work_h)) = self.compute_anchor() else {
            return;
        };
        let _ = send_ipc_message(
            UI_PIPE_NAME,
            &IpcMessage::OpenPopover {
                tab,
                dx,
                dy,
                work_w,
                work_h,
            },
        );
    }

    fn pomodoro_snapshot(&self) -> (PomodoroPhase, u64, bool, u32) {
        (
            self.pomodoro.phase(),
            self.pomodoro.remaining().as_secs(),
            self.pomodoro.is_running(),
            self.pomodoro.completed_focus_blocks(),
        )
    }

    /// Push the timer snapshot to the popover, at most twice a second unless
    /// `force` is set (used right after opening or after a command).
    fn push_pomodoro_sync(&mut self, force: bool) {
        if self.popover_open_tab.is_none() {
            return;
        }
        let snapshot = self.pomodoro_snapshot();
        let now = Instant::now();
        let changed = self.last_ui_pomodoro_sync != Some(snapshot);
        let due =
            now.saturating_duration_since(self.last_ui_sync_push) >= Duration::from_millis(500);
        if !force && !changed && !due {
            return;
        }
        self.last_ui_pomodoro_sync = Some(snapshot);
        self.last_ui_sync_push = now;
        let (phase, remaining_secs, is_running, completed_blocks) = snapshot;
        let _ = send_ipc_message(
            UI_PIPE_NAME,
            &IpcMessage::PomodoroSync {
                phase,
                remaining_secs,
                is_running,
                completed_blocks,
            },
        );
    }

    fn handle_pomodoro_command(&mut self, command: PomodoroCommand) {
        let now = Instant::now();
        let resolved = if command == PomodoroCommand::Toggle {
            match self.pomodoro.phase() {
                PomodoroPhase::Idle => PomodoroCommand::Start,
                _ if self.pomodoro.is_running() => PomodoroCommand::Pause,
                _ => PomodoroCommand::Resume,
            }
        } else {
            command
        };
        match resolved {
            PomodoroCommand::Start => {
                let _ = self
                    .pomodoro
                    .start_focus(now, &self.storage, &self.settings);
                self.cancel_roam(now, RoamCancel::SnapHome);
            }
            PomodoroCommand::Pause => self.pomodoro.pause(now),
            PomodoroCommand::Resume => self.pomodoro.resume(now),
            PomodoroCommand::Skip => {
                if let Ok(Some(ev)) = self.pomodoro.skip_phase(now, &self.storage, &self.settings) {
                    if ev.completed_phase == PomodoroPhase::Focus {
                        self.pet.trigger_reaction(PetReaction::TaskComplete, now);
                        self.play_sound(SoundCue::FocusComplete, now);
                    }
                }
            }
            PomodoroCommand::Reset => {
                let _ = self.pomodoro.reset(&self.storage);
            }
            PomodoroCommand::Toggle => {}
        }
        self.push_pomodoro_sync(true);
    }

    /// Advance the resident Focus timer and celebrate completed focus blocks.
    fn tick_pomodoro(&mut self, now: Instant) {
        if self.pomodoro.is_running() {
            if let Ok(Some(ev)) = self.pomodoro.tick(&self.storage, &self.settings) {
                if ev.completed_phase == PomodoroPhase::Focus {
                    self.pet.trigger_reaction(PetReaction::TaskComplete, now);
                    self.play_sound(SoundCue::FocusComplete, now);
                }
            }
        }
        self.push_pomodoro_sync(false);
    }

    fn poll_ipc(&mut self, now: Instant) {
        let mut messages = Vec::new();
        if let Some(server) = self.ipc_server.as_ref() {
            while let Some(msg) = server.try_recv() {
                messages.push(msg);
            }
        }

        let mut settings_changed = false;
        for msg in messages {
            match msg {
                IpcMessage::TriggerReaction { reaction } => {
                    self.pet.trigger_reaction(reaction, now);
                    if reaction == PetReaction::TaskComplete {
                        self.play_sound(SoundCue::TaskComplete, now);
                    }
                }
                IpcMessage::PlaySound { cue } => {
                    self.play_sound(cue, now);
                }
                IpcMessage::PomodoroCommand { command } => {
                    self.handle_pomodoro_command(command);
                }
                IpcMessage::WakePet => {
                    self.pet.wake();
                }
                IpcMessage::ClosePopover => {
                    self.popover_open_tab = None;
                }
                IpcMessage::SettingsUpdated => {
                    settings_changed = true;
                }
                IpcMessage::RemindersUpdated => {
                    self.last_reminder_check =
                        now.checked_sub(REMINDER_CHECK_INTERVAL).unwrap_or(now);
                }
                IpcMessage::TriggerPreview { preview } => {
                    self.perform_preview(preview, now);
                }
                IpcMessage::FocusTab { .. }
                | IpcMessage::OpenPopover { .. }
                | IpcMessage::OpenOnboarding { .. }
                | IpcMessage::PomodoroSync { .. }
                | IpcMessage::TogglePomodoro
                | IpcMessage::HotkeyStatus { .. }
                | IpcMessage::Ping => {}
            }
        }

        if settings_changed {
            if let Ok(settings) = self.storage.load_app_settings() {
                self.pet.set_personality(settings.pet_personality, now);
                self.roam.set_schedule_config(
                    now,
                    settings.roam_interval_mins,
                    settings.pet_personality,
                );
                self.settings = settings;
                self.last_ui_pomodoro_sync = None;
            }
            if let Ok(Some(profile)) = self.storage.get_pet_profile() {
                let _ = profile;
                self.needs_onboarding = false;
            }
            self.break_nudge_mins = self
                .storage
                .get_setting(KEY_BREAK_NUDGE_MINS)
                .ok()
                .flatten()
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0);
            self.motion_calm = self
                .storage
                .get_setting("motion_style")
                .ok()
                .flatten()
                .is_some_and(|v| v.eq_ignore_ascii_case("calm"));
            let preset = self.storage.load_toggle_hotkey().unwrap_or_default();
            self.apply_hotkey(preset);
            self.apply_visibility(now);
        }
    }

    fn poll_tray(&mut self, event_loop: &ActiveEventLoop, now: Instant) {
        let action = self.tray.as_ref().and_then(OverlayTray::poll_action);
        let Some(action) = action else {
            return;
        };

        match action {
            TrayAction::OpenDashboard => self.open_popover(DashboardTab::ScreenTime),
            TrayAction::ToggleVisibility => self.toggle_visibility(now),
            TrayAction::TogglePomodoro => self.handle_pomodoro_command(PomodoroCommand::Toggle),
            TrayAction::ToggleSleep => {
                let sleeping = self.pet.toggle_manual_sleep();
                if sleeping {
                    self.cancel_roam(now, RoamCancel::SnapHome);
                }
                self.update_pet_pose(now);
            }
            TrayAction::ResetPosition => {
                if self.roam.is_active() {
                    self.cancel_roam(now, RoamCancel::SnapHome);
                }
                self.roam_frame = None;
                self.roam_home = None;
                let area = window::primary_work_area();
                let (w, h) = self.window.as_ref().map_or((240, 240), |win| {
                    let s = win.inner_size();
                    (s.width as i32, s.height as i32)
                });
                let (x, y) = window::default_anchor_position(area, w, h);
                if let Some(win) = self.window.as_ref() {
                    win.set_outer_position(PhysicalPosition::new(x, y));
                }
                let _ = self.storage.update_pet_anchor(x, y);
                self.reanchor_popover();
            }
            TrayAction::Quit => {
                self.shutdown();
                event_loop.exit();
            }
        }
    }

    fn run_engine_tick(&mut self, now: Instant) {
        if let Ok(status) =
            self.usage_tracker
                .tick(self.platform.as_ref(), &self.storage, &self.settings)
        {
            if status.is_idle {
                self.continuous_active_secs = 0;
            } else {
                self.continuous_active_secs = self.continuous_active_secs.saturating_add(1);
            }

            let is_distraction = status.active_window.as_ref().is_some_and(|win| {
                self.settings
                    .distraction_apps
                    .iter()
                    .any(|d| d.eq_ignore_ascii_case(&win.exe_name))
            });

            self.pet_ctx.is_idle = status.is_idle;
            self.pet_ctx.is_deep_sleep = status.is_deep_sleep;
            self.pet_ctx.is_coding_app = status.is_coding_app;
            self.pet_ctx.is_distraction_app = is_distraction;
            self.pet_ctx.continuous_active_secs = self.continuous_active_secs;

            let should_hide = self.settings.hide_in_fullscreen && status.is_fullscreen;
            self.visibility.update_fullscreen(should_hide);
        }
        // Preserve HWND_TOPMOST while visible and apply hide/summon transitions.
        self.apply_visibility(now);

        if now.saturating_duration_since(self.last_reminder_check) >= REMINDER_CHECK_INTERVAL {
            self.last_reminder_check = now;
            let break_reminder_enabled = self.storage.list_reminders().ok().is_some_and(|list| {
                list.iter()
                    .any(|r| r.enabled && r.kind == ReminderKind::Break)
            });
            if let Ok(due) = self.reminders.evaluate_due(Local::now(), &self.storage) {
                for reminder in &due {
                    self.enqueue_reminder_toast(reminder, now);
                }
            }
            // Reconcile the legacy Stretch break nudge with the default
            // "Take a break" reminder so the user is never alerted twice.
            if !break_reminder_enabled && self.break_nudge_mins > 0 {
                if self.reminders.should_trigger_break_nudge_mins(
                    self.continuous_active_secs,
                    self.break_nudge_mins,
                ) {
                    self.pet.wake();
                    self.toast.enqueue(
                        ToastItem {
                            title: "Time to stretch".to_owned(),
                            subtitle: "Take a break".to_owned(),
                            kind: ReminderKind::Break,
                        },
                        now,
                    );
                    self.pet.trigger_reminder_mood(ReminderKind::Break, now);
                    self.play_sound(SoundCue::ReminderBreak, now);
                }
            } else {
                // Reset the legacy streak timer while a Break reminder handles breaks.
                let _ = self.reminders.should_trigger_break_nudge_mins(0, 0);
            }
            self.pet_ctx.break_nudge_active = false;
        }
    }

    fn pill_state(&self) -> PillState {
        let phase = self.pomodoro.phase();
        let is_active = self.pomodoro.is_running()
            && phase != PomodoroPhase::Idle
            && self.popover_open_tab.is_none()
            && !self.needs_onboarding;
        PillState {
            visible: is_active,
            progress: self.pomodoro.progress(),
            remaining_secs: self.pomodoro.remaining().as_secs(),
            is_break: matches!(phase, PomodoroPhase::ShortBreak | PomodoroPhase::LongBreak),
        }
    }

    fn update_pet_pose(&mut self, now: Instant) {
        if !self.visibility.is_visible() {
            return;
        }

        self.pet_ctx.pomodoro_phase = self.pomodoro.phase();
        self.pet_ctx.completed_focus_blocks = self.pomodoro.completed_focus_blocks();
        self.pet_ctx.popover_open = self.popover_open_tab.is_some();
        self.pet_ctx.toast_active = self.toast.is_active();
        if let Some(frame) = self.roam_frame {
            self.pet_ctx.roam_active = self.roam.is_active();
            self.pet_ctx.roam_tilt_deg = frame.tilt_deg;
            self.pet_ctx.roam_trail = frame.trail;
            self.pet_ctx.roam_dir = frame.dir;
            self.pet_ctx.roam_body_y = frame.body_offset_y;
            self.pet_ctx.roam_happy = frame.happy_eyes;
            self.pet_ctx.roam_clip_bottom_y = frame.clip_bottom_y;
        } else {
            self.pet_ctx.roam_active = false;
            self.pet_ctx.roam_tilt_deg = 0.0;
            self.pet_ctx.roam_trail = 0.0;
            self.pet_ctx.roam_dir = 0.0;
            self.pet_ctx.roam_body_y = 0.0;
            self.pet_ctx.roam_happy = false;
            self.pet_ctx.roam_clip_bottom_y = None;
        }
        self.pet_ctx.cursor_delta = self
            .mascot_screen_center()
            .zip(self.platform.cursor_position())
            .map(|((cx, cy), (mx, my))| (mx as f32 - cx, my as f32 - cy));

        let pose = self.pet.tick(now, Local::now(), &self.pet_ctx);
        let pill = self.pill_state();
        let toast_visual = self.current_toast_visual();
        if let (Some(renderer), Some(window)) = (self.renderer.as_mut(), self.window.as_ref()) {
            let pose_changed = renderer.set_pose(pose);
            let pill_changed = renderer.set_pill(pill);
            let toast_changed = renderer.set_toast(toast_visual);
            if pose_changed || pill_changed || toast_changed {
                window.request_redraw();
            }
        }
    }

    fn handle_left_press(&mut self) {
        // Any click on the pet aborts an active glide back to its resting anchor.
        self.cancel_roam(Instant::now(), RoamCancel::SnapHome);
        let _ = self.resolve_local_logical_cursor();
        let Some(window) = self.window.as_ref() else {
            return;
        };
        let Ok(outer) = window.outer_position() else {
            return;
        };
        let screen_cursor = self.current_screen_cursor();
        self.drag.on_press((outer.x, outer.y), screen_cursor);
        self.set_hittest(true);
    }

    fn handle_left_release(&mut self) {
        let (window_pos, win_w, win_h) = {
            let Some(window) = self.window.as_ref() else {
                return;
            };
            let Ok(outer) = window.outer_position() else {
                return;
            };
            let inner = window.inner_size();
            ((outer.x, outer.y), inner.width as i32, inner.height as i32)
        };

        let (lx, ly) = self.resolve_local_logical_cursor();
        let now = Instant::now();
        let pet_rect = self
            .mascot_screen_center()
            .map(|(cx, cy)| (cx as i32, cy as i32))
            .unwrap_or((window_pos.0 + 120, window_pos.1 + 188));
        let area = work_area_for_point(pet_rect);

        match self.drag.on_release(now, window_pos, win_w, win_h, area) {
            ReleaseOutcome::None => {}
            ReleaseOutcome::Click => {
                let toast_hit = self.renderer.as_ref().and_then(|renderer| {
                    if let Some(action) = renderer.toast_action_at(lx, ly) {
                        Some(Some(action))
                    } else if renderer.toast_contains(lx, ly) {
                        Some(None)
                    } else {
                        None
                    }
                });
                if let Some(action) = toast_hit {
                    if let Some(action) = action {
                        self.handle_toast_action(action, now);
                    }
                    self.update_pet_pose(now);
                } else {
                    let pill_hit = self
                        .renderer
                        .as_ref()
                        .is_some_and(|renderer| renderer.pill().hit(lx, ly));
                    match pet_click_action(
                        self.needs_onboarding,
                        pill_hit,
                        self.popover_open_tab.is_some(),
                    ) {
                        PetClick::Onboarding => {
                            self.onboarding_opened = true;
                            self.open_onboarding();
                        }
                        PetClick::ClosePopover => self.close_popover(),
                        PetClick::OpenTab(tab) => self.open_popover(tab),
                    }
                }
            }
            ReleaseOutcome::DoubleClick => {
                self.pet.trigger_pet_clicked(now);
                self.play_sound(SoundCue::PetPlayful, now);
                self.update_pet_pose(now);
            }
            ReleaseOutcome::DragFinished { anchor } => {
                if let Some(window) = self.window.as_ref() {
                    window.set_outer_position(PhysicalPosition::new(anchor.0, anchor.1));
                }
                let _ = self.storage.update_pet_anchor(anchor.0, anchor.1);
                self.reanchor_popover();
            }
        }

        let (lx, ly) = self.last_cursor_local;
        // Recompute the hit-test against the refreshed pose/mask.
        let scale = self.window.as_ref().map_or(1.0, |w| w.scale_factor());
        let s = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        let is_hit = self.should_hit_logical(lx / s, ly / s, s);
        self.set_hittest(is_hit);
    }

    fn shutdown(&mut self) {
        self.hotkey.stop();
        let _ = self.usage_tracker.flush(&self.storage);
        let _ = send_ipc_message(UI_PIPE_NAME, &IpcMessage::ClosePopover);
    }
}

impl ApplicationHandler<UserEvent> for OverlayApp {
    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::ToggleHotkey => self.toggle_visibility(Instant::now()),
        }
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let work_area = window::primary_work_area();
        let approx_size = window::CANVAS_LOGICAL_SIZE as i32;
        let position = window::resolve_initial_position(
            self.saved_anchor(),
            work_area,
            approx_size,
            approx_size,
        );
        let attrs = window::build_window_attributes(position);

        let Ok(win) = event_loop.create_window(attrs) else {
            eprintln!("dexlet-overlay: failed to create overlay window");
            event_loop.exit();
            return;
        };
        let win = Arc::new(win);

        let inner = win.inner_size();
        let pet_center = (position.0 + approx_size / 2, position.1 + approx_size / 2);
        let monitor_area = work_area_for_point(pet_center);
        let clamped = window::resolve_initial_position(
            self.saved_anchor(),
            monitor_area,
            inner.width as i32,
            inner.height as i32,
        );
        if clamped != position {
            win.set_outer_position(PhysicalPosition::new(clamped.0, clamped.1));
        }

        let Ok(context) = softbuffer::Context::new(Arc::clone(&win)) else {
            eprintln!("dexlet-overlay: failed to create softbuffer context");
            event_loop.exit();
            return;
        };
        let Ok(surface) = softbuffer::Surface::new(&context, Arc::clone(&win)) else {
            eprintln!("dexlet-overlay: failed to create softbuffer surface");
            event_loop.exit();
            return;
        };

        let Some(renderer) = OverlayRenderer::new(inner.width, inner.height, win.scale_factor())
        else {
            eprintln!("dexlet-overlay: failed to allocate tiny-skia pixmap");
            event_loop.exit();
            return;
        };

        self.window = Some(win);
        self.surface = Some(surface);
        self.renderer = Some(renderer);
        self.apply_visibility(Instant::now());
        self.render_frame();
        // Poll real global cursor position instead of stale (0.0, 0.0) so we never
        // deadlock on WS_EX_TRANSPARENT right at launch.
        let delay = self.poll_global_hittest();
        self.next_hittest_poll = Instant::now() + delay;

        if self.needs_onboarding && !self.onboarding_opened {
            self.onboarding_opened = true;
            self.open_onboarding();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                self.shutdown();
                event_loop.exit();
            }
            WindowEvent::ModifiersChanged(mods) => {
                self.modifiers = mods.state();
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                if matches!(event.logical_key, Key::Named(NamedKey::Escape)) {
                    if self.popover_open_tab.is_some() {
                        self.close_popover();
                    } else {
                        self.shutdown();
                        event_loop.exit();
                    }
                }
            }
            WindowEvent::Resized(size) => {
                if let (Some(renderer), Some(window)) =
                    (self.renderer.as_mut(), self.window.as_ref())
                {
                    renderer.resize(size.width, size.height, window.scale_factor());
                    window.request_redraw();
                }
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                if let (Some(renderer), Some(window)) =
                    (self.renderer.as_mut(), self.window.as_ref())
                {
                    let inner = window.inner_size();
                    renderer.resize(inner.width, inner.height, window.scale_factor());
                    renderer.mark_dirty();
                    window.request_redraw();
                }
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => match state {
                ElementState::Pressed => self.handle_left_press(),
                ElementState::Released => self.handle_left_release(),
            },
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Right,
                ..
            } => {
                let _ = self.resolve_local_logical_cursor();
                if self.modifiers.shift_key() {
                    self.handle_pomodoro_command(PomodoroCommand::Toggle);
                } else {
                    self.open_popover(DashboardTab::ScreenTime);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.last_cursor_local = (position.x, position.y);
                let screen_cursor = self.current_screen_cursor();
                let scale = self
                    .window
                    .as_ref()
                    .map_or(1.0, |window| window.scale_factor());
                if let Some((nx, ny)) = self.drag.on_move(screen_cursor, scale) {
                    if let Some(window) = self.window.as_ref() {
                        window.set_outer_position(PhysicalPosition::new(nx, ny));
                    }
                    self.set_hittest(true);
                } else {
                    self.update_cursor_hittest(position.x, position.y);
                }
            }
            WindowEvent::RedrawRequested => {
                self.render_frame();
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let now = Instant::now();
        self.poll_ipc(now);
        self.poll_tray(event_loop, now);

        if now >= self.next_hittest_poll {
            let delay = self.poll_global_hittest();
            self.next_hittest_poll = now + delay;
        }

        if now >= self.next_engine_tick {
            self.run_engine_tick(now);
            self.next_engine_tick = now + ENGINE_TICK_INTERVAL;
        }

        self.tick_roam(now);
        self.tick_toast(now);
        self.tick_pomodoro(now);
        self.update_pet_pose(now);

        let mut next_wakeup = self
            .next_engine_tick
            .min(self.next_hittest_poll)
            .min(self.pet.next_wakeup(now));
        if let Some(at) = self.roam.next_wakeup(now) {
            next_wakeup = next_wakeup.min(at);
        }
        if self.visibility.is_visible() {
            if let Some(at) = self.toast.next_deadline(now) {
                next_wakeup = next_wakeup.min(at);
            }
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(next_wakeup));
    }
}

fn format_clock_12h(hour: u32, minute: u32) -> String {
    let (h12, suffix) = match hour {
        0 => (12, "AM"),
        1..=11 => (hour, "AM"),
        12 => (12, "PM"),
        _ => (hour - 12, "PM"),
    };
    format!("{h12}:{minute:02} {suffix}")
}

fn reminder_toast_subtitle(reminder: &Reminder) -> String {
    match reminder.repeat_rule.as_deref().map(str::trim) {
        Some("daily") => "Daily".to_owned(),
        Some("weekdays") => "Weekdays".to_owned(),
        Some(rule) => match rule
            .strip_prefix("hourly_interval:")
            .and_then(|raw| raw.trim().parse::<u32>().ok())
        {
            Some(mins) if mins > 0 => {
                let hours = mins / 60;
                let rem = mins % 60;
                match (hours, rem) {
                    (0, m) => format!("Every {m} min"),
                    (h, 0) => format!("Every {h} hr"),
                    (h, m) => format!("Every {h} hr {m} min"),
                }
            }
            _ => "Reminder".to_owned(),
        },
        None => chrono::DateTime::parse_from_rfc3339(&reminder.trigger_at)
            .map(|dt| {
                let local = dt.with_timezone(&Local);
                format_clock_12h(local.hour(), local.minute())
            })
            .unwrap_or_else(|_| reminder.trigger_at.clone()),
    }
}

fn main() -> std::process::ExitCode {
    // Single-instance guard: if an existing overlay is listening, wake it and exit cleanly.
    if send_ipc_message(DEFAULT_PIPE_NAME, &IpcMessage::WakePet).is_ok() {
        return std::process::ExitCode::SUCCESS;
    }

    let storage = match Storage::open_default() {
        Ok(storage) => storage,
        Err(err) => {
            eprintln!("dexlet-overlay: failed to open SQLite storage: {err}");
            return std::process::ExitCode::FAILURE;
        }
    };

    let event_loop = match EventLoop::<UserEvent>::with_user_event().build() {
        Ok(el) => el,
        Err(err) => {
            eprintln!("dexlet-overlay: failed to initialize event loop: {err}");
            return std::process::ExitCode::FAILURE;
        }
    };
    let proxy = event_loop.create_proxy();

    let mut app = OverlayApp::new(storage, proxy);
    if let Err(err) = event_loop.run_app(&mut app) {
        eprintln!("dexlet-overlay: event loop exited with error: {err}");
        return std::process::ExitCode::FAILURE;
    }
    app.shutdown();
    std::process::ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pet_click_routes_mini_pill_to_focus_and_plain_click_to_stats() {
        assert_eq!(
            pet_click_action(false, false, false),
            PetClick::OpenTab(DashboardTab::ScreenTime)
        );
        assert_eq!(
            pet_click_action(false, true, false),
            PetClick::OpenTab(DashboardTab::Pomodoro)
        );
        assert_eq!(pet_click_action(true, false, false), PetClick::Onboarding);
        assert_eq!(pet_click_action(false, false, true), PetClick::ClosePopover);
    }
}
