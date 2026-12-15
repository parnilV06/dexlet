//! Single-instance zero-GPU `dexlet-ui` companion dashboard shell (Phase 4 — Chunk 4.2).

use std::collections::HashMap;
use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::{Duration as ChronoDuration, Local};
use dexlet_core::db::MAX_PET_NAME_LEN;
use dexlet_core::{
    send_ipc_message, AppSettings, AppUsageSummary, DashboardTab, IpcMessage, IpcServer, Note,
    PetReaction, PomodoroEngine, PomodoroPhase, Reminder, Storage, TodoItem, DEFAULT_PIPE_NAME,
    UI_PIPE_NAME,
};
use tiny_skia::{Color, Pixmap};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::window::{Window, WindowId};

use crate::autostart;
use crate::input::TextFieldState;
use crate::render::{blit_pixmap_to_buffer, HitRect, UiAction, UiCanvas};
use crate::theme::{
    ACCENT, BG_CANVAS, BG_CARD, BORDER_SUBTLE, DEFAULT_HEIGHT, DEFAULT_WIDTH, MIN_HEIGHT,
    MIN_WIDTH, SIDEBAR_WIDTH, TEXT_MUTED, TEXT_PRIMARY,
};
use crate::views::focus::{draw_focus, FocusData};
use crate::views::notes::{draw_notes, NotesViewData};
use crate::views::reminders::{
    draw_reminders, preset_minutes_for_index, repeat_rule_for_index, RemindersViewData,
};
use crate::views::settings::{draw_settings, SettingsViewData, POMODORO_PRESETS};
use crate::views::stats::{draw_stats, StatsData, StatsRange};
use crate::views::tasks::{draw_tasks, TaskFilter, TasksViewData};

const IPC_POLL_INTERVAL: Duration = Duration::from_millis(250);
const DATA_REFRESH_INTERVAL: Duration = Duration::from_secs(5);
const NOTE_AUTOSAVE_DEBOUNCE: Duration = Duration::from_millis(500);
const KEY_BREAK_NUDGE_MINS: &str = "break_nudge_mins";
const KEY_AUTOSTART_ENABLED: &str = "autostart_enabled";

const NAV_TABS: [(DashboardTab, &str); 6] = [
    (DashboardTab::ScreenTime, "STATS"),
    (DashboardTab::Pomodoro, "FOCUS"),
    (DashboardTab::Todos, "TASKS"),
    (DashboardTab::Notepad, "NOTES"),
    (DashboardTab::Reminders, "REMINDERS"),
    (DashboardTab::Settings, "SETTINGS"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveField {
    None,
    TaskNew,
    NoteTitle,
    NoteBody,
    ReminderTitle,
    SettingsPetName,
}

/// Main `winit` application controller for the companion dashboard.
pub struct DashboardApp {
    storage: Storage,
    settings: AppSettings,
    pet_name: String,
    active_tab: DashboardTab,
    stats_range: StatsRange,
    stats_data: StatsData,
    pomodoro: PomodoroEngine,
    // Tasks
    todos: Vec<TodoItem>,
    task_filter: TaskFilter,
    task_input: TextFieldState,
    // Notes
    notes: Vec<Note>,
    active_note_id: i64,
    note_title_input: TextFieldState,
    note_body_input: TextFieldState,
    note_dirty: bool,
    note_last_edit: Option<Instant>,
    // Reminders
    reminders: Vec<Reminder>,
    reminder_input: TextFieldState,
    reminder_preset_idx: u8,
    reminder_repeat_idx: u8,
    // Settings
    pet_name_input: TextFieldState,
    break_nudge_mins: u64,
    autostart_enabled: bool,
    settings_saved_until: Option<Instant>,
    // Window / input / IPC
    active_field: ActiveField,
    modifiers: ModifiersState,
    ipc_server: Option<IpcServer>,
    window: Option<Arc<Window>>,
    surface: Option<softbuffer::Surface<Arc<Window>, Arc<Window>>>,
    pixmap: Option<Pixmap>,
    hits: Vec<HitRect>,
    cursor_local: (f64, f64),
    dirty: bool,
    next_poll: Instant,
    last_stats_refresh: Instant,
}

impl DashboardApp {
    /// Construct a new [`DashboardApp`] opening on `initial_tab`.
    pub fn new(storage: Storage, initial_tab: DashboardTab) -> Self {
        let now = Instant::now();
        let settings = storage.load_app_settings().unwrap_or_default();
        let pet_name = storage
            .get_pet_profile()
            .ok()
            .flatten()
            .map_or_else(|| "DEX".to_owned(), |p| p.name);
        let break_nudge_mins = storage
            .get_setting(KEY_BREAK_NUDGE_MINS)
            .ok()
            .flatten()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);
        let autostart_enabled = storage
            .get_setting(KEY_AUTOSTART_ENABLED)
            .ok()
            .flatten()
            .map_or_else(autostart::is_autostart_enabled, |v| v == "true");

        let todos = storage.list_todos().unwrap_or_default();
        let reminders = storage.list_reminders().unwrap_or_default();

        let default_note = storage.get_or_create_default_note().ok();
        let mut notes = storage.list_notes().unwrap_or_default();
        if notes.is_empty() {
            if let Some(n) = default_note {
                notes.push(n);
            }
        }
        let (active_note_id, init_title, init_body) = notes
            .first()
            .map_or((0, String::new(), String::new()), |n| {
                (n.id, n.title.clone(), n.content.clone())
            });

        let ipc_server = IpcServer::start(UI_PIPE_NAME).ok();

        let mut app = Self {
            storage,
            settings,
            pet_name_input: TextFieldState::with_text(&pet_name, false, MAX_PET_NAME_LEN),
            pet_name,
            active_tab: initial_tab,
            stats_range: StatsRange::Today,
            stats_data: StatsData::default(),
            pomodoro: PomodoroEngine::new(),
            todos,
            task_filter: TaskFilter::All,
            task_input: TextFieldState::new(false, 120),
            notes,
            active_note_id,
            note_title_input: TextFieldState::with_text(init_title, false, 48),
            note_body_input: TextFieldState::with_text(init_body, true, 4000),
            note_dirty: false,
            note_last_edit: None,
            reminders,
            reminder_input: TextFieldState::new(false, 100),
            reminder_preset_idx: 0,
            reminder_repeat_idx: 0,
            break_nudge_mins,
            autostart_enabled,
            settings_saved_until: None,
            active_field: ActiveField::None,
            modifiers: ModifiersState::empty(),
            ipc_server,
            window: None,
            surface: None,
            pixmap: None,
            hits: Vec::new(),
            cursor_local: (0.0, 0.0),
            dirty: true,
            next_poll: now + IPC_POLL_INTERVAL,
            last_stats_refresh: now,
        };
        app.refresh_stats();
        app
    }

    fn set_focus(&mut self, field: ActiveField) {
        self.active_field = field;
        self.task_input.focused = field == ActiveField::TaskNew;
        self.note_title_input.focused = field == ActiveField::NoteTitle;
        self.note_body_input.focused = field == ActiveField::NoteBody;
        self.reminder_input.focused = field == ActiveField::ReminderTitle;
        self.pet_name_input.focused = field == ActiveField::SettingsPetName;
        self.dirty = true;
    }

    fn flush_note(&mut self) {
        if !self.note_dirty || self.active_note_id <= 0 {
            return;
        }
        let _ = self
            .storage
            .rename_note(self.active_note_id, &self.note_title_input.text);
        let _ = self
            .storage
            .save_note(self.active_note_id, &self.note_body_input.text);
        if let Some(n) = self.notes.iter_mut().find(|n| n.id == self.active_note_id) {
            n.title = if self.note_title_input.text.trim().is_empty() {
                "Quick Note".to_owned()
            } else {
                self.note_title_input.text.trim().to_owned()
            };
            n.content = self.note_body_input.text.clone();
        }
        self.note_dirty = false;
        self.note_last_edit = None;
        self.dirty = true;
    }

    fn load_note_into_editor(&mut self, note_id: i64) {
        if let Some(note) = self.notes.iter().find(|n| n.id == note_id) {
            self.active_note_id = note.id;
            self.note_title_input = TextFieldState::with_text(&note.title, false, 48);
            self.note_body_input = TextFieldState::with_text(&note.content, true, 4000);
            self.note_dirty = false;
            self.note_last_edit = None;
            self.dirty = true;
        }
    }

    fn submit_task(&mut self) {
        let title = self.task_input.text.trim().to_owned();
        if title.is_empty() {
            return;
        }
        if self.storage.add_todo(&title).is_ok() {
            self.task_input.clear();
            self.todos = self.storage.list_todos().unwrap_or_default();
            self.dirty = true;
        }
    }

    fn reorder_task(&mut self, id: i64, delta: isize) {
        let Some(pos) = self.todos.iter().position(|t| t.id == id) else {
            return;
        };
        let target = pos as isize + delta;
        if target < 0 || target as usize >= self.todos.len() {
            return;
        }
        self.todos.swap(pos, target as usize);
        let ids: Vec<i64> = self.todos.iter().map(|t| t.id).collect();
        let _ = self.storage.reorder_todos(&ids);
        self.dirty = true;
    }

    fn submit_reminder(&mut self) {
        let title = self.reminder_input.text.trim().to_owned();
        if title.is_empty() {
            return;
        }
        let mins = preset_minutes_for_index(self.reminder_preset_idx);
        let trigger_at = (Local::now() + ChronoDuration::minutes(mins)).to_rfc3339();
        let repeat = repeat_rule_for_index(self.reminder_repeat_idx);
        if self
            .storage
            .add_reminder(&title, &trigger_at, repeat)
            .is_ok()
        {
            self.reminder_input.clear();
            self.reminders = self.storage.list_reminders().unwrap_or_default();
            self.dirty = true;
        }
    }

    fn save_pet_name(&mut self, now: Instant) {
        let (ax, ay) = self
            .storage
            .get_pet_profile()
            .ok()
            .flatten()
            .map_or((-1, -1), |p| (p.anchor_x, p.anchor_y));
        if let Ok(profile) = self
            .storage
            .upsert_pet_profile(&self.pet_name_input.text, ax, ay)
        {
            self.pet_name = profile.name.clone();
            self.pet_name_input = TextFieldState::with_text(&profile.name, false, MAX_PET_NAME_LEN);
            self.settings_saved_until = Some(now + Duration::from_secs(2));
            self.dirty = true;
        }
    }

    fn refresh_stats(&mut self) {
        let today = Local::now().date_naive();
        let mut combined: HashMap<(String, String), u64> = HashMap::new();

        let days = match self.stats_range {
            StatsRange::Today => 1,
            StatsRange::Last7Days => 7,
        };

        for offset in 0..days {
            let date = today - ChronoDuration::days(offset);
            let prefix = date.format("%Y-%m-%d").to_string();
            if let Ok(rows) = self.storage.daily_usage_summary(&prefix) {
                for row in rows {
                    *combined
                        .entry((row.app_exe, row.app_display_name))
                        .or_insert(0) += row.total_secs;
                }
            }
        }

        let mut entries: Vec<AppUsageSummary> = combined
            .into_iter()
            .map(
                |((app_exe, app_display_name), total_secs)| AppUsageSummary {
                    app_exe,
                    app_display_name,
                    total_secs,
                },
            )
            .collect();
        entries.sort_by(|a, b| {
            b.total_secs
                .cmp(&a.total_secs)
                .then_with(|| a.app_exe.cmp(&b.app_exe))
        });

        let total_secs: u64 = entries.iter().map(|e| e.total_secs).sum();
        let coding_secs: u64 = entries
            .iter()
            .filter(|e| {
                self.settings
                    .coding_apps
                    .iter()
                    .any(|c| c.eq_ignore_ascii_case(&e.app_exe))
            })
            .map(|e| e.total_secs)
            .sum();

        self.stats_data = StatsData {
            range: self.stats_range,
            total_secs,
            coding_secs,
            entries,
        };
        self.dirty = true;
    }

    fn broadcast_pomodoro_sync(&self) {
        let msg = IpcMessage::PomodoroSync {
            phase: self.pomodoro.phase(),
            remaining_secs: self.pomodoro.remaining().as_secs(),
            is_running: self.pomodoro.is_running(),
        };
        let _ = send_ipc_message(DEFAULT_PIPE_NAME, &msg);
    }

    fn handle_key_press(&mut self, key: Key) {
        let now = Instant::now();
        let field = self.active_field;
        if field == ActiveField::None {
            return;
        }

        match key {
            Key::Named(NamedKey::Enter) => {
                let submitted = match field {
                    ActiveField::TaskNew => self.task_input.on_enter(),
                    ActiveField::NoteTitle => self.note_title_input.on_enter(),
                    ActiveField::NoteBody => {
                        let res = self.note_body_input.on_enter();
                        self.note_dirty = true;
                        self.note_last_edit = Some(now);
                        res
                    }
                    ActiveField::ReminderTitle => self.reminder_input.on_enter(),
                    ActiveField::SettingsPetName => self.pet_name_input.on_enter(),
                    ActiveField::None => false,
                };
                if submitted {
                    match field {
                        ActiveField::TaskNew => self.submit_task(),
                        ActiveField::NoteTitle => self.flush_note(),
                        ActiveField::ReminderTitle => self.submit_reminder(),
                        ActiveField::SettingsPetName => self.save_pet_name(now),
                        ActiveField::NoteBody | ActiveField::None => {}
                    }
                }
                self.dirty = true;
            }
            Key::Named(NamedKey::Backspace) => {
                let changed = match field {
                    ActiveField::TaskNew => self.task_input.backspace(),
                    ActiveField::NoteTitle => self.note_title_input.backspace(),
                    ActiveField::NoteBody => self.note_body_input.backspace(),
                    ActiveField::ReminderTitle => self.reminder_input.backspace(),
                    ActiveField::SettingsPetName => self.pet_name_input.backspace(),
                    ActiveField::None => false,
                };
                if changed {
                    if matches!(field, ActiveField::NoteTitle | ActiveField::NoteBody) {
                        self.note_dirty = true;
                        self.note_last_edit = Some(now);
                    }
                    self.dirty = true;
                }
            }
            Key::Named(NamedKey::Space) => {
                self.insert_text_char(' ', now);
            }
            Key::Character(text) => {
                if self.modifiers.control_key()
                    || self.modifiers.alt_key()
                    || self.modifiers.super_key()
                {
                    return;
                }
                for ch in text.chars() {
                    self.insert_text_char(ch, now);
                }
            }
            _ => {}
        }

        if self.dirty {
            if let Some(window) = self.window.as_ref() {
                window.request_redraw();
            }
        }
    }

    fn insert_text_char(&mut self, ch: char, now: Instant) {
        let changed = match self.active_field {
            ActiveField::TaskNew => self.task_input.insert_char(ch),
            ActiveField::NoteTitle => self.note_title_input.insert_char(ch),
            ActiveField::NoteBody => self.note_body_input.insert_char(ch),
            ActiveField::ReminderTitle => self.reminder_input.insert_char(ch),
            ActiveField::SettingsPetName => self.pet_name_input.insert_char(ch),
            ActiveField::None => false,
        };
        if changed {
            if matches!(
                self.active_field,
                ActiveField::NoteTitle | ActiveField::NoteBody
            ) {
                self.note_dirty = true;
                self.note_last_edit = Some(now);
            }
            self.dirty = true;
        }
    }

    fn handle_action(&mut self, action: UiAction) {
        let now = Instant::now();
        match action {
            UiAction::SelectTab(tab) => {
                if self.active_tab != tab {
                    self.flush_note();
                    self.set_focus(ActiveField::None);
                    self.active_tab = tab;
                    if tab == DashboardTab::ScreenTime {
                        self.refresh_stats();
                    }
                    self.dirty = true;
                }
            }
            UiAction::StatsToday => {
                if self.stats_range != StatsRange::Today {
                    self.stats_range = StatsRange::Today;
                    self.refresh_stats();
                }
            }
            UiAction::StatsSevenDays => {
                if self.stats_range != StatsRange::Last7Days {
                    self.stats_range = StatsRange::Last7Days;
                    self.refresh_stats();
                }
            }
            UiAction::FocusStart => {
                let _ = self
                    .pomodoro
                    .start_focus(now, &self.storage, &self.settings);
                self.broadcast_pomodoro_sync();
                self.dirty = true;
            }
            UiAction::FocusPauseResume => {
                if self.pomodoro.is_running() {
                    self.pomodoro.pause(now);
                } else {
                    self.pomodoro.resume(now);
                }
                self.broadcast_pomodoro_sync();
                self.dirty = true;
            }
            UiAction::FocusSkip => {
                if let Ok(Some(ev)) = self.pomodoro.skip_phase(now, &self.storage, &self.settings) {
                    if ev.completed_phase == PomodoroPhase::Focus {
                        let _ = send_ipc_message(
                            DEFAULT_PIPE_NAME,
                            &IpcMessage::TriggerReaction {
                                reaction: PetReaction::TaskComplete,
                            },
                        );
                    }
                }
                self.broadcast_pomodoro_sync();
                self.dirty = true;
            }
            UiAction::FocusReset => {
                let _ = self.pomodoro.reset(&self.storage);
                self.broadcast_pomodoro_sync();
                self.dirty = true;
            }
            // Tasks
            UiAction::TaskFocusInput => self.set_focus(ActiveField::TaskNew),
            UiAction::TaskAdd => self.submit_task(),
            UiAction::TaskFilter(id) => {
                self.task_filter = TaskFilter::from_id(id);
                self.dirty = true;
            }
            UiAction::TaskToggle(id) => {
                let was_incomplete = self.todos.iter().any(|t| t.id == id && !t.completed);
                if let Ok(Some(updated)) = self.storage.toggle_todo(id) {
                    if was_incomplete && updated.completed {
                        let _ = send_ipc_message(
                            DEFAULT_PIPE_NAME,
                            &IpcMessage::TriggerReaction {
                                reaction: PetReaction::TaskComplete,
                            },
                        );
                    }
                    self.todos = self.storage.list_todos().unwrap_or_default();
                    self.dirty = true;
                }
            }
            UiAction::TaskMoveUp(id) => self.reorder_task(id, -1),
            UiAction::TaskMoveDown(id) => self.reorder_task(id, 1),
            UiAction::TaskDelete(id) => {
                if self.storage.delete_todo(id).unwrap_or(false) {
                    self.todos = self.storage.list_todos().unwrap_or_default();
                    self.dirty = true;
                }
            }
            // Notes
            UiAction::NoteNew => {
                self.flush_note();
                let title = format!("Note {}", self.notes.len() + 1);
                if let Ok(note) = self.storage.create_note(&title, "") {
                    let id = note.id;
                    self.notes.push(note);
                    self.load_note_into_editor(id);
                    self.set_focus(ActiveField::NoteBody);
                }
            }
            UiAction::NoteSelect(id) => {
                if id != self.active_note_id {
                    self.flush_note();
                    self.load_note_into_editor(id);
                }
            }
            UiAction::NoteDelete => {
                if self.notes.len() > 1 {
                    let deleting = self.active_note_id;
                    let _ = self.storage.delete_note(deleting);
                    self.notes = self.storage.list_notes().unwrap_or_default();
                    if let Some(first_id) = self.notes.first().map(|n| n.id) {
                        self.load_note_into_editor(first_id);
                    }
                }
            }
            UiAction::NoteFocusTitle => self.set_focus(ActiveField::NoteTitle),
            UiAction::NoteFocusBody => self.set_focus(ActiveField::NoteBody),
            // Reminders
            UiAction::ReminderFocusTitle => self.set_focus(ActiveField::ReminderTitle),
            UiAction::ReminderPreset(idx) => {
                self.reminder_preset_idx = idx;
                self.dirty = true;
            }
            UiAction::ReminderRepeat(idx) => {
                self.reminder_repeat_idx = idx;
                self.dirty = true;
            }
            UiAction::ReminderAdd => self.submit_reminder(),
            UiAction::ReminderToggle(id) => {
                if self.storage.toggle_reminder(id).is_ok() {
                    self.reminders = self.storage.list_reminders().unwrap_or_default();
                    self.dirty = true;
                }
            }
            UiAction::ReminderDelete(id) => {
                if self.storage.delete_reminder(id).unwrap_or(false) {
                    self.reminders = self.storage.list_reminders().unwrap_or_default();
                    self.dirty = true;
                }
            }
            // Settings
            UiAction::SettingsFocusPetName => self.set_focus(ActiveField::SettingsPetName),
            UiAction::SettingsSavePetName => self.save_pet_name(now),
            UiAction::SettingsToggleFullscreen => {
                self.settings.hide_in_fullscreen = !self.settings.hide_in_fullscreen;
                let _ = self.storage.save_app_settings(&self.settings);
                self.settings_saved_until = Some(now + Duration::from_secs(2));
                self.dirty = true;
            }
            UiAction::SettingsIdleThreshold(secs) => {
                self.settings.idle_threshold_secs = secs;
                let _ = self.storage.save_app_settings(&self.settings);
                self.settings_saved_until = Some(now + Duration::from_secs(2));
                self.dirty = true;
            }
            UiAction::SettingsPomodoroPreset(idx) => {
                if let Some((focus_m, short_m, long_m, _)) = POMODORO_PRESETS.get(idx as usize) {
                    self.settings.pomodoro_focus_secs = focus_m * 60;
                    self.settings.pomodoro_short_break_secs = short_m * 60;
                    self.settings.pomodoro_long_break_secs = long_m * 60;
                    let _ = self.storage.save_app_settings(&self.settings);
                    self.settings_saved_until = Some(now + Duration::from_secs(2));
                    self.dirty = true;
                }
            }
            UiAction::SettingsBreakNudge(mins) => {
                self.break_nudge_mins = mins;
                let _ = self
                    .storage
                    .set_setting(KEY_BREAK_NUDGE_MINS, &mins.to_string());
                self.settings_saved_until = Some(now + Duration::from_secs(2));
                self.dirty = true;
            }
            UiAction::SettingsToggleAutostart => {
                let target = !self.autostart_enabled;
                if autostart::set_autostart_enabled(target).is_ok() {
                    self.autostart_enabled = target;
                    let _ = self
                        .storage
                        .set_setting(KEY_AUTOSTART_ENABLED, &target.to_string());
                    self.settings_saved_until = Some(now + Duration::from_secs(2));
                    self.dirty = true;
                }
            }
        }

        if self.dirty {
            if let Some(window) = self.window.as_ref() {
                window.request_redraw();
            }
        }
    }

    fn poll_ipc(&mut self) {
        let mut focus_tab = None;
        if let Some(server) = self.ipc_server.as_ref() {
            while let Some(msg) = server.try_recv() {
                if let IpcMessage::FocusTab { tab } = msg {
                    focus_tab = Some(tab);
                }
            }
        }

        if let Some(tab) = focus_tab {
            self.flush_note();
            self.active_tab = tab;
            if tab == DashboardTab::ScreenTime {
                self.refresh_stats();
            }
            self.dirty = true;
            if let Some(window) = self.window.as_ref() {
                window.set_minimized(false);
                window.focus_window();
                window.request_redraw();
            }
        }
    }

    fn render_frame(&mut self) {
        if !self.dirty {
            return;
        }
        let (Some(window), Some(surface), Some(pixmap)) = (
            self.window.as_ref(),
            self.surface.as_mut(),
            self.pixmap.as_mut(),
        ) else {
            return;
        };

        let size = window.inner_size();
        let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else {
            return;
        };

        if pixmap.width() != w.get() || pixmap.height() != h.get() {
            let Some(new_pm) = Pixmap::new(w.get(), h.get()) else {
                return;
            };
            *pixmap = new_pm;
        }
        if surface.resize(w, h).is_err() {
            return;
        }

        let scale = window.scale_factor();
        let logical_w = size.width as f32 / scale as f32;
        let logical_h = size.height as f32 / scale as f32;

        pixmap.fill(Color::from_rgba8(
            BG_CANVAS[0],
            BG_CANVAS[1],
            BG_CANVAS[2],
            BG_CANVAS[3],
        ));

        let recent_sessions = self
            .storage
            .recent_pomodoro_sessions(10)
            .unwrap_or_default();
        let focus_data = FocusData {
            phase: self.pomodoro.phase(),
            remaining_secs: self.pomodoro.remaining().as_secs(),
            is_running: self.pomodoro.is_running(),
            progress: self.pomodoro.progress(),
            completed_blocks: self.pomodoro.completed_focus_blocks(),
            recent_sessions,
        };
        let saved_flash = self
            .settings_saved_until
            .is_some_and(|until| Instant::now() < until);

        let mut canvas = UiCanvas::new(pixmap, scale);

        // Sidebar panel (#173247).
        canvas.fill_rounded_rect(0.0, 0.0, SIDEBAR_WIDTH, logical_h, 0.0, BG_CARD);
        canvas.fill_rounded_rect(SIDEBAR_WIDTH - 1.0, 0.0, 1.0, logical_h, 0.0, BORDER_SUBTLE);

        canvas.draw_text("DEXLET", 22.0, 22.0, 16.0, 2.2, ACCENT);
        let subtitle = format!("COMPANION: {}", self.pet_name);
        canvas.draw_text(&subtitle, 22.0, 44.0, 7.2, 1.1, TEXT_MUTED);

        for (i, (tab, label)) in NAV_TABS.iter().enumerate() {
            let active = self.active_tab == *tab;
            let by = 78.0 + i as f32 * 44.0;
            canvas.draw_button(
                UiAction::SelectTab(*tab),
                label,
                16.0,
                by,
                SIDEBAR_WIDTH - 32.0,
                34.0,
                if active { ACCENT } else { BG_CANVAS },
                if active { BG_CANVAS } else { TEXT_PRIMARY },
                if active { ACCENT } else { BORDER_SUBTLE },
            );
        }

        let cx = SIDEBAR_WIDTH + 28.0;
        let cy = 24.0;
        let cw = (logical_w - SIDEBAR_WIDTH - 56.0).max(200.0);
        let ch = (logical_h - 48.0).max(200.0);

        match self.active_tab {
            DashboardTab::ScreenTime => {
                draw_stats(&mut canvas, &self.stats_data, cx, cy, cw, ch);
            }
            DashboardTab::Pomodoro => {
                draw_focus(&mut canvas, &focus_data, cx, cy, cw, ch);
            }
            DashboardTab::Todos => {
                let data = TasksViewData {
                    items: &self.todos,
                    filter: self.task_filter,
                    input_text: &self.task_input.text,
                    input_focused: self.task_input.focused,
                };
                draw_tasks(&mut canvas, &data, cx, cy, cw, ch);
            }
            DashboardTab::Notepad => {
                let data = NotesViewData {
                    notes: &self.notes,
                    active_note_id: self.active_note_id,
                    title_text: &self.note_title_input.text,
                    title_focused: self.note_title_input.focused,
                    body_text: &self.note_body_input.text,
                    body_focused: self.note_body_input.focused,
                    dirty: self.note_dirty,
                };
                draw_notes(&mut canvas, &data, cx, cy, cw, ch);
            }
            DashboardTab::Reminders => {
                let data = RemindersViewData {
                    items: &self.reminders,
                    title_text: &self.reminder_input.text,
                    title_focused: self.reminder_input.focused,
                    preset_idx: self.reminder_preset_idx,
                    repeat_idx: self.reminder_repeat_idx,
                };
                draw_reminders(&mut canvas, &data, cx, cy, cw, ch);
            }
            DashboardTab::Settings => {
                let data = SettingsViewData {
                    pet_name_input: &self.pet_name_input.text,
                    pet_name_focused: self.pet_name_input.focused,
                    settings: &self.settings,
                    break_nudge_mins: self.break_nudge_mins,
                    autostart_enabled: self.autostart_enabled,
                    saved_flash,
                };
                draw_settings(&mut canvas, &data, cx, cy, cw, ch);
            }
        }

        self.hits = canvas.hits;
        if let Ok(mut buffer) = surface.buffer_mut() {
            blit_pixmap_to_buffer(pixmap, &mut buffer);
            let _ = buffer.present();
        }
        self.dirty = false;
    }
}

impl ApplicationHandler for DashboardApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let attrs = Window::default_attributes()
            .with_title("Dexlet — Companion Dashboard")
            .with_inner_size(LogicalSize::new(DEFAULT_WIDTH, DEFAULT_HEIGHT))
            .with_min_inner_size(LogicalSize::new(MIN_WIDTH, MIN_HEIGHT))
            .with_resizable(true);

        let Ok(win) = event_loop.create_window(attrs) else {
            eprintln!("dexlet-ui: failed to create dashboard window");
            event_loop.exit();
            return;
        };
        let win = Arc::new(win);

        let Ok(context) = softbuffer::Context::new(Arc::clone(&win)) else {
            eprintln!("dexlet-ui: failed to create softbuffer context");
            event_loop.exit();
            return;
        };
        let Ok(surface) = softbuffer::Surface::new(&context, Arc::clone(&win)) else {
            eprintln!("dexlet-ui: failed to create softbuffer surface");
            event_loop.exit();
            return;
        };
        let size = win.inner_size();
        let Some(pixmap) = Pixmap::new(size.width.max(1), size.height.max(1)) else {
            eprintln!("dexlet-ui: failed to allocate pixmap");
            event_loop.exit();
            return;
        };

        self.window = Some(win);
        self.surface = Some(surface);
        self.pixmap = Some(pixmap);
        self.dirty = true;
        self.render_frame();
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                self.flush_note();
                event_loop.exit();
            }
            WindowEvent::ModifiersChanged(mods) => {
                self.modifiers = mods.state();
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                self.handle_key_press(event.logical_key);
            }
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                self.dirty = true;
                if let Some(window) = self.window.as_ref() {
                    window.request_redraw();
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor_local = (position.x, position.y);
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => {
                let scale = self.window.as_ref().map_or(1.0, |w| w.scale_factor());
                let s = if scale.is_finite() && scale > 0.0 {
                    scale as f32
                } else {
                    1.0
                };
                let lx = self.cursor_local.0 as f32 / s;
                let ly = self.cursor_local.1 as f32 / s;
                let clicked = self
                    .hits
                    .iter()
                    .rev()
                    .find(|hit| hit.contains(lx, ly))
                    .map(|hit| hit.action);
                if let Some(action) = clicked {
                    self.handle_action(action);
                } else if self.active_field != ActiveField::None {
                    self.set_focus(ActiveField::None);
                    if let Some(window) = self.window.as_ref() {
                        window.request_redraw();
                    }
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
        self.poll_ipc();

        // Debounced note autosave (500 ms after last keystroke).
        if self.note_dirty {
            if let Some(last) = self.note_last_edit {
                if now.saturating_duration_since(last) >= NOTE_AUTOSAVE_DEBOUNCE {
                    self.flush_note();
                }
            }
        }

        if let Some(until) = self.settings_saved_until {
            if now >= until {
                self.settings_saved_until = None;
                self.dirty = true;
            }
        }

        if self.pomodoro.is_running() {
            let prev_secs = self.pomodoro.remaining().as_secs();
            if let Ok(Some(ev)) = self.pomodoro.tick(&self.storage, &self.settings) {
                if ev.completed_phase == PomodoroPhase::Focus {
                    let _ = send_ipc_message(
                        DEFAULT_PIPE_NAME,
                        &IpcMessage::TriggerReaction {
                            reaction: PetReaction::TaskComplete,
                        },
                    );
                }
                self.broadcast_pomodoro_sync();
                self.dirty = true;
            } else if self.pomodoro.remaining().as_secs() != prev_secs {
                self.dirty = true;
            }
        }

        if self.active_tab == DashboardTab::ScreenTime
            && now.saturating_duration_since(self.last_stats_refresh) >= DATA_REFRESH_INTERVAL
        {
            self.last_stats_refresh = now;
            self.refresh_stats();
        }

        if self.dirty {
            if let Some(window) = self.window.as_ref() {
                window.request_redraw();
            }
        }

        self.next_poll = now + IPC_POLL_INTERVAL;
        event_loop.set_control_flow(ControlFlow::WaitUntil(self.next_poll));
    }
}
