//! Resident `dexlet-overlay` process: frameless transparent mascot, live status
//! mini-pill, pet-attached glass popover launcher, and native system tray.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod drag;
mod hit_test;
mod pet;
mod render;
mod tray;
mod window;

use std::num::NonZeroU32;
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::Local;
use dexlet_core::ipc::UI_PIPE_NAME;
use dexlet_core::{
    default_platform_tracker, send_ipc_message, AppSettings, DashboardTab, IpcMessage, IpcServer,
    PetReaction, PlatformTracker, PomodoroPhase, ReminderScheduler, Storage, UsageTracker,
    DEFAULT_PIPE_NAME,
};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::window::{Window, WindowId};

use crate::drag::{DragController, ReleaseOutcome};
use crate::hit_test::{is_inside_canvas_logical, screen_cursor_to_local_logical};
use crate::pet::{PetContext, PetStateMachine};
use crate::render::pill::PillState;
use crate::render::{OverlayRenderer, MASCOT_ANCHOR_X, MASCOT_ANCHOR_Y};
use crate::tray::{OverlayTray, TrayAction};
use crate::window::{
    logical_work_offset, logical_work_size, popover_placement, work_area_for_point,
    POPOVER_WINDOW_H, POPOVER_WINDOW_W,
};

const ENGINE_TICK_INTERVAL: Duration = Duration::from_secs(1);
const REMINDER_CHECK_INTERVAL: Duration = Duration::from_secs(5);
const HITTEST_POLL_INSIDE: Duration = Duration::from_millis(30);
const HITTEST_POLL_OUTSIDE: Duration = Duration::from_millis(100);

/// Mascot footprint in logical overlay pixels used as the popover anchor.
const MASCOT_FOOTPRINT_W: f64 = 56.0;
const MASCOT_FOOTPRINT_H: f64 = 52.0;

struct OverlayApp {
    storage: Storage,
    settings: AppSettings,
    platform: Box<dyn PlatformTracker>,
    usage_tracker: UsageTracker,
    reminders: ReminderScheduler,
    ipc_server: Option<IpcServer>,
    tray: Option<OverlayTray>,
    pet: PetStateMachine,
    drag: DragController,
    modifiers: ModifiersState,
    window: Option<Arc<Window>>,
    surface: Option<softbuffer::Surface<Arc<Window>, Arc<Window>>>,
    renderer: Option<OverlayRenderer>,
    last_hittest: bool,
    last_cursor_local: (f64, f64),
    is_hidden_fullscreen: bool,
    next_engine_tick: Instant,
    next_hittest_poll: Instant,
    last_reminder_check: Instant,
    continuous_active_secs: u64,
    pet_ctx: PetContext,
    synced_phase: PomodoroPhase,
    synced_remaining_secs: u64,
    synced_running: bool,
    popover_open_tab: Option<DashboardTab>,
    needs_onboarding: bool,
    onboarding_opened: bool,
}

impl OverlayApp {
    fn new(storage: Storage) -> Self {
        let now = Instant::now();
        let settings = storage.load_app_settings().unwrap_or_default();
        let needs_onboarding = storage.get_pet_profile().ok().flatten().is_none();
        let ipc_server = IpcServer::start_default().ok();

        Self {
            storage,
            settings,
            platform: default_platform_tracker(),
            usage_tracker: UsageTracker::new(),
            reminders: ReminderScheduler::new(),
            ipc_server,
            tray: OverlayTray::new(),
            pet: PetStateMachine::new(now),
            drag: DragController::new(),
            modifiers: ModifiersState::empty(),
            window: None,
            surface: None,
            renderer: None,
            last_hittest: true,
            last_cursor_local: (0.0, 0.0),
            is_hidden_fullscreen: false,
            next_engine_tick: now + ENGINE_TICK_INTERVAL,
            next_hittest_poll: now,
            last_reminder_check: now,
            continuous_active_secs: 0,
            pet_ctx: PetContext::default(),
            synced_phase: PomodoroPhase::Idle,
            synced_remaining_secs: 0,
            synced_running: false,
            popover_open_tab: None,
            needs_onboarding,
            onboarding_opened: false,
        }
    }

    fn saved_anchor(&self) -> Option<(i32, i32)> {
        self.storage
            .get_pet_profile()
            .ok()
            .flatten()
            .map(|p| (p.anchor_x, p.anchor_y))
    }

    fn render_frame(&mut self) {
        if self.is_hidden_fullscreen {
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
        if self.is_hidden_fullscreen {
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

        let inside = is_inside_canvas_logical(lx, ly);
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

    fn toggle_pomodoro(&mut self) {
        if send_ipc_message(UI_PIPE_NAME, &IpcMessage::TogglePomodoro).is_err() {
            self.open_popover(DashboardTab::Pomodoro);
        }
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
                }
                IpcMessage::PomodoroSync {
                    phase,
                    remaining_secs,
                    is_running,
                } => {
                    self.synced_phase = phase;
                    self.synced_remaining_secs = remaining_secs;
                    self.synced_running = is_running;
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
                IpcMessage::FocusTab { .. }
                | IpcMessage::OpenPopover { .. }
                | IpcMessage::OpenOnboarding { .. }
                | IpcMessage::TogglePomodoro
                | IpcMessage::Ping => {}
            }
        }

        if settings_changed {
            if let Ok(settings) = self.storage.load_app_settings() {
                self.settings = settings;
            }
            if let Ok(Some(profile)) = self.storage.get_pet_profile() {
                let _ = profile;
                self.needs_onboarding = false;
            }
        }
    }

    fn poll_tray(&mut self, event_loop: &ActiveEventLoop, now: Instant) {
        let action = self.tray.as_ref().and_then(OverlayTray::poll_action);
        let Some(action) = action else {
            return;
        };

        match action {
            TrayAction::OpenDashboard => self.open_popover(DashboardTab::Pomodoro),
            TrayAction::TogglePomodoro => self.toggle_pomodoro(),
            TrayAction::ToggleSleep => {
                self.pet.toggle_manual_sleep();
                self.update_pet_pose(now);
            }
            TrayAction::ResetPosition => {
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
            if should_hide != self.is_hidden_fullscreen {
                self.is_hidden_fullscreen = should_hide;
                if let Some(window) = self.window.as_ref() {
                    window.set_visible(!should_hide);
                }
            }
        }

        if now.saturating_duration_since(self.last_reminder_check) >= REMINDER_CHECK_INTERVAL {
            self.last_reminder_check = now;
            if let Ok(due) = self.reminders.evaluate_due(Local::now(), &self.storage) {
                if !due.is_empty() {
                    self.pet.trigger_reaction(PetReaction::ReminderPing, now);
                }
            }
            if self
                .reminders
                .should_trigger_break_nudge(self.continuous_active_secs, &self.settings)
            {
                self.pet_ctx.break_nudge_active = true;
            } else if self.continuous_active_secs == 0 {
                self.pet_ctx.break_nudge_active = false;
            }
        }
    }

    fn pill_state(&self) -> PillState {
        let is_active = self.synced_running
            && self.synced_phase != PomodoroPhase::Idle
            && self.popover_open_tab.is_none()
            && !self.needs_onboarding;
        let total_secs = match self.synced_phase {
            PomodoroPhase::Focus => self.settings.pomodoro_focus_secs,
            PomodoroPhase::ShortBreak => self.settings.pomodoro_short_break_secs,
            PomodoroPhase::LongBreak => self.settings.pomodoro_long_break_secs,
            PomodoroPhase::Idle => 0,
        };
        let progress = if total_secs == 0 {
            0.0
        } else {
            let elapsed = total_secs.saturating_sub(self.synced_remaining_secs);
            (elapsed as f32 / total_secs as f32).clamp(0.0, 1.0)
        };
        PillState {
            visible: is_active,
            progress,
            remaining_secs: self.synced_remaining_secs,
            is_break: matches!(
                self.synced_phase,
                PomodoroPhase::ShortBreak | PomodoroPhase::LongBreak
            ),
        }
    }

    fn update_pet_pose(&mut self, now: Instant) {
        if self.is_hidden_fullscreen {
            return;
        }

        self.pet_ctx.pomodoro_phase = self.synced_phase;
        self.pet_ctx.cursor_delta = self
            .mascot_screen_center()
            .zip(self.platform.cursor_position())
            .map(|((cx, cy), (mx, my))| (mx as f32 - cx, my as f32 - cy));

        let pose = self.pet.tick(now, Local::now(), &self.pet_ctx);
        let pill = self.pill_state();
        if let (Some(renderer), Some(window)) = (self.renderer.as_mut(), self.window.as_ref()) {
            let pose_changed = renderer.set_pose(pose);
            let pill_changed = renderer.set_pill(pill);
            if pose_changed || pill_changed {
                window.request_redraw();
            }
        }
    }

    fn handle_left_press(&mut self) {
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
                if self.needs_onboarding {
                    self.onboarding_opened = true;
                    self.open_onboarding();
                } else if self.popover_open_tab.is_some() {
                    self.close_popover();
                } else {
                    let _ = (lx, ly);
                    self.open_popover(DashboardTab::Pomodoro);
                }
            }
            ReleaseOutcome::DoubleClick => {
                self.pet.trigger_pet_clicked(now);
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
        let _ = self.usage_tracker.flush(&self.storage);
        let _ = send_ipc_message(UI_PIPE_NAME, &IpcMessage::ClosePopover);
    }
}

impl ApplicationHandler for OverlayApp {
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
                    self.toggle_pomodoro();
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

        self.update_pet_pose(now);

        let next_wakeup = self
            .next_engine_tick
            .min(self.next_hittest_poll)
            .min(self.pet.next_wakeup(now));
        event_loop.set_control_flow(ControlFlow::WaitUntil(next_wakeup));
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

    let event_loop = match EventLoop::new() {
        Ok(el) => el,
        Err(err) => {
            eprintln!("dexlet-overlay: failed to initialize event loop: {err}");
            return std::process::ExitCode::FAILURE;
        }
    };

    let mut app = OverlayApp::new(storage);
    if let Err(err) = event_loop.run_app(&mut app) {
        eprintln!("dexlet-overlay: event loop exited with error: {err}");
        return std::process::ExitCode::FAILURE;
    }
    app.shutdown();
    std::process::ExitCode::SUCCESS
}
