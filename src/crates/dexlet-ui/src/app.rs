//! Pet-attached glass popover shell (`DashboardApp`) with dual-pipe IPC,
//! interruptible spring motion, and adaptive wake threads.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use chrono::{Duration as ChronoDuration, Local, Timelike};
use cpui::{App, AppControl, IconName, Key, Style, Ui, Window};
use dexlet_core::db::sanitize_pet_name;
use dexlet_core::{
    send_ipc_message, AppSettings, AppUsageSummary, DashboardTab, IpcMessage, IpcServer, Note,
    PetReaction, PomodoroCommand, PomodoroPhase, Reminder, ReminderKind, SoundCue, Storage,
    TodoItem, ToggleHotkey, DEFAULT_PIPE_NAME, UI_PIPE_NAME,
};

use crate::autostart;
use crate::spring::{MotionStyle, Spring, PRESET_PANEL_DAMPING, PRESET_PANEL_STIFFNESS};
use crate::theme::{format_mm_ss, GLASS, GLASS_SOFT, MINT, MIST, MUTED_SLATE, RIM, SLATE_TEXT};
use crate::views::focus::{show_focus, FocusAction, FocusData};
use crate::views::notes::{show_notes, NoteAction, NotesMode};
use crate::views::reminders::{
    build_reminder_schedule, format_clock_12h, interval_fields_for_minutes, parse_trigger_local,
    repeat_index_for_rule, show_reminders, IntervalUnit, ReminderAction, ReminderDraft,
    ReminderMode,
};
use crate::views::settings::{show_settings, SettingsAction, POMODORO_PRESETS};
use crate::views::stats::{show_stats, StatsData, StatsRange};
use crate::views::tasks::{show_tasks, TaskAction, TaskFilter};
use crate::views::CONTENT_HEIGHT;

const NOTE_AUTOSAVE_DEBOUNCE: Duration = Duration::from_millis(500);
const DATA_REFRESH_INTERVAL: Duration = Duration::from_secs(5);
const FOCUS_LOSS_GRACE: Duration = Duration::from_millis(260);
const CLOSE_ANIMATION_MAX: Duration = Duration::from_millis(220);
/// Delta passed to the spring per wake so the panel fades in over ~180 ms.
const ENTER_STEP: Duration = Duration::from_millis(16);
const KEY_BREAK_NUDGE_MINS: &str = "break_nudge_mins";
const KEY_AUTOSTART_ENABLED: &str = "autostart_enabled";
const KEY_MOTION_STYLE: &str = "motion_style";

/// Logical popover anchor relative to the pet's monitor work area.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PopoverAnchor {
    pub dx: i32,
    pub dy: i32,
    pub work_w: i32,
    pub work_h: i32,
}

/// Startup options parsed from the command line.
#[derive(Debug, Clone)]
pub struct StartupConfig {
    pub tab: DashboardTab,
    pub onboarding: bool,
    pub anchor: Option<PopoverAnchor>,
    pub toggle_pomodoro: bool,
}

struct WakeSignal {
    active: AtomicBool,
    fast: AtomicBool,
    stop: AtomicBool,
    mutex: Mutex<()>,
    cvar: Condvar,
}

impl WakeSignal {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            active: AtomicBool::new(false),
            fast: AtomicBool::new(false),
            stop: AtomicBool::new(false),
            mutex: Mutex::new(()),
            cvar: Condvar::new(),
        })
    }

    fn set(&self, active: bool, fast: bool) {
        let prev = self.active.swap(active, Ordering::SeqCst);
        self.fast.store(fast, Ordering::SeqCst);
        if active && !prev {
            self.cvar.notify_one();
        }
    }

    fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
        self.cvar.notify_all();
    }
}

/// Main `cpui::App` state for the attached Dexlet glass popover.
pub struct DashboardApp {
    storage: Storage,
    settings: AppSettings,
    pet_name: String,
    active_tab: DashboardTab,
    onboarding: bool,
    onboarding_input: String,
    // Popover behaviour
    pinned: bool,
    ever_focused: bool,
    opened_at: Instant,
    closing_since: Option<Instant>,
    enter: Spring,
    motion_style: MotionStyle,
    anchor: Option<PopoverAnchor>,
    anchor_applied: bool,
    startup_toggle_pomodoro: bool,
    // Stats
    stats_range: StatsRange,
    stats_data: StatsData,
    last_stats_refresh: Instant,
    // Focus (mirror of the resident overlay timer)
    pomodoro_phase: PomodoroPhase,
    pomodoro_remaining_secs: u64,
    pomodoro_running: bool,
    pomodoro_blocks: u32,
    // Tasks
    todos: Vec<TodoItem>,
    task_filter: TaskFilter,
    task_input: String,
    // Notes
    notes: Vec<Note>,
    notes_mode: NotesMode,
    active_note_id: i64,
    note_title: String,
    note_body: String,
    note_dirty: bool,
    note_last_edit: Option<Instant>,
    // Reminders
    reminders: Vec<Reminder>,
    reminder_title: String,
    reminder_mode: ReminderMode,
    reminder_preset_idx: u8,
    reminder_repeat_idx: u8,
    reminder_time_input: String,
    reminder_interval_value: String,
    reminder_interval_unit: IntervalUnit,
    reminder_kind: ReminderKind,
    editing_reminder: Option<i64>,
    // Settings
    pet_name_input: String,
    break_nudge_mins: u64,
    autostart_enabled: bool,
    toggle_hotkey: ToggleHotkey,
    hotkey_registered: Option<bool>,
    settings_saved_until: Option<Instant>,
    // Background IPC + timer wake bridges
    ipc_rx: Option<mpsc::Receiver<IpcMessage>>,
    wake_signal: Arc<WakeSignal>,
    ipc_thread: Option<JoinHandle<()>>,
    timer_thread: Option<JoinHandle<()>>,
}

impl DashboardApp {
    /// Construct a new popover app opening on `initial_tab`.
    pub fn new(storage: Storage, initial_tab: DashboardTab, config: StartupConfig) -> Self {
        let now = Instant::now();
        let settings = storage.load_app_settings().unwrap_or_default();
        let profile = storage.get_pet_profile().ok().flatten();
        let pet_name = profile
            .as_ref()
            .map_or_else(|| "Dex".to_owned(), |p| p.name.clone());
        let onboarding = config.onboarding && profile.is_none();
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
        let motion_style = storage
            .get_setting(KEY_MOTION_STYLE)
            .ok()
            .flatten()
            .map_or(MotionStyle::Spring, |v| MotionStyle::from_setting(&v));
        let toggle_hotkey = storage.load_toggle_hotkey().unwrap_or_default();

        let todos = storage.list_todos().unwrap_or_default();
        let reminders = storage.list_reminders().unwrap_or_default();

        let default_note = storage.get_or_create_default_note().ok();
        let mut notes = storage.list_notes().unwrap_or_default();
        if notes.is_empty() {
            if let Some(n) = default_note {
                notes.push(n);
            }
        }
        let (active_note_id, note_title, note_body) = notes
            .first()
            .map_or((0, String::new(), String::new()), |n| {
                (n.id, n.title.clone(), n.content.clone())
            });

        let default_focus_secs = settings.pomodoro_focus_secs;
        let mut enter = Spring::preset(0.0, PRESET_PANEL_STIFFNESS, PRESET_PANEL_DAMPING);
        enter.set_target(1.0);
        if motion_style == MotionStyle::Calm {
            enter.snap_to(1.0);
        }

        let mut app = Self {
            storage,
            settings,
            pet_name_input: pet_name.clone(),
            pet_name,
            active_tab: initial_tab,
            onboarding,
            onboarding_input: String::new(),
            pinned: false,
            ever_focused: false,
            opened_at: now,
            closing_since: None,
            enter,
            motion_style,
            anchor: config.anchor,
            anchor_applied: false,
            startup_toggle_pomodoro: config.toggle_pomodoro,
            stats_range: StatsRange::Today,
            stats_data: StatsData::default(),
            last_stats_refresh: now,
            pomodoro_phase: PomodoroPhase::Idle,
            pomodoro_remaining_secs: default_focus_secs,
            pomodoro_running: false,
            pomodoro_blocks: 0,
            todos,
            task_filter: TaskFilter::All,
            task_input: String::new(),
            notes,
            notes_mode: NotesMode::List,
            active_note_id,
            note_title,
            note_body,
            note_dirty: false,
            note_last_edit: None,
            reminders,
            reminder_title: String::new(),
            reminder_mode: ReminderMode::In,
            reminder_preset_idx: 0,
            reminder_repeat_idx: 0,
            reminder_time_input: "1:00 PM".to_owned(),
            reminder_interval_value: "1".to_owned(),
            reminder_interval_unit: IntervalUnit::Hours,
            reminder_kind: ReminderKind::General,
            editing_reminder: None,
            break_nudge_mins,
            autostart_enabled,
            toggle_hotkey,
            hotkey_registered: None,
            settings_saved_until: None,
            ipc_rx: None,
            wake_signal: WakeSignal::new(),
            ipc_thread: None,
            timer_thread: None,
        };
        app.refresh_stats();
        app
    }

    fn ensure_background_workers(&mut self, app: &AppControl<'_>) {
        if self.ipc_rx.is_some() {
            return;
        }

        let waker = app.waker();
        let signal = Arc::clone(&self.wake_signal);
        let (tx, rx) = mpsc::channel();
        self.ipc_rx = Some(rx);

        let ipc_signal = Arc::clone(&signal);
        let ipc_waker = waker.clone();
        self.ipc_thread = thread::Builder::new()
            .name("dexlet-ui-ipc-bridge".to_owned())
            .spawn(move || {
                let Ok(server) = IpcServer::start(UI_PIPE_NAME) else {
                    return;
                };
                while !ipc_signal.stop.load(Ordering::SeqCst) {
                    if let Some(msg) = server.recv_timeout(Duration::from_millis(200)) {
                        if tx.send(msg).is_err() {
                            break;
                        }
                        ipc_waker.wake();
                    }
                }
            })
            .ok();

        let timer_signal = Arc::clone(&signal);
        self.timer_thread = thread::Builder::new()
            .name("dexlet-ui-timer".to_owned())
            .spawn(move || {
                while !timer_signal.stop.load(Ordering::SeqCst) {
                    if timer_signal.active.load(Ordering::SeqCst) {
                        let delay = if timer_signal.fast.load(Ordering::SeqCst) {
                            Duration::from_millis(16)
                        } else {
                            Duration::from_millis(250)
                        };
                        thread::sleep(delay);
                        if !timer_signal.stop.load(Ordering::SeqCst)
                            && timer_signal.active.load(Ordering::SeqCst)
                        {
                            waker.wake();
                        }
                    } else if let Ok(guard) = timer_signal.mutex.lock() {
                        drop(timer_signal.cvar.wait(guard));
                    } else {
                        break;
                    }
                }
            })
            .ok();
    }

    fn refresh_wake_flag(&self) {
        let animating = !self.enter.is_settled() || self.closing_since.is_some();
        let needs_tick = self.note_dirty
            || self.settings_saved_until.is_some()
            || self.active_tab == DashboardTab::ScreenTime
            || animating;
        self.wake_signal.set(needs_tick, animating);
    }

    /// Cancel a pending close if the overlay re-opens the popover mid-fade.
    fn reopen(&mut self) {
        self.closing_since = None;
        self.opened_at = Instant::now();
        self.ever_focused = false;
        self.enter.set_target(1.0);
        if self.motion_style == MotionStyle::Calm {
            self.enter.snap_to(1.0);
        }
        self.refresh_wake_flag();
    }

    fn begin_close(&mut self) {
        if self.closing_since.is_some() {
            return;
        }
        self.flush_note();
        self.closing_since = Some(Instant::now());
        self.enter.set_target(0.0);
        if self.motion_style == MotionStyle::Calm {
            self.enter.snap_to(0.0);
        }
        self.refresh_wake_flag();
    }

    fn set_tab(&mut self, tab: DashboardTab) {
        if tab == self.active_tab {
            return;
        }
        self.flush_note();
        self.active_tab = tab;
        if tab == DashboardTab::ScreenTime {
            self.refresh_stats();
        }
        if tab == DashboardTab::Notepad {
            self.reload_notes();
        }
        self.refresh_wake_flag();
    }

    /// Reload all saved notes from SQLite and keep the active note valid.
    fn reload_notes(&mut self) {
        self.notes = self.storage.list_notes().unwrap_or_default();
        if self.notes.iter().any(|n| n.id == self.active_note_id) {
            return;
        }
        if let Some(first_id) = self.notes.first().map(|n| n.id) {
            self.load_note(first_id);
        } else {
            self.clear_note();
        }
    }

    fn clear_note(&mut self) {
        self.active_note_id = 0;
        self.note_title.clear();
        self.note_body.clear();
        self.note_dirty = false;
        self.note_last_edit = None;
    }

    fn flush_note(&mut self) {
        if !self.note_dirty || self.active_note_id <= 0 {
            return;
        }
        let clean_title = if self.note_title.trim().is_empty() {
            "Quick Note".to_owned()
        } else {
            self.note_title.trim().to_owned()
        };
        let _ = self.storage.rename_note(self.active_note_id, &clean_title);
        let _ = self.storage.save_note(self.active_note_id, &self.note_body);
        let updated_at = Local::now().to_rfc3339();
        if let Some(n) = self.notes.iter_mut().find(|n| n.id == self.active_note_id) {
            n.title = clean_title;
            n.content = self.note_body.clone();
            n.updated_at = updated_at;
        }
        self.note_dirty = false;
        self.note_last_edit = None;
    }

    fn load_note(&mut self, note_id: i64) {
        if let Some(note) = self.notes.iter().find(|n| n.id == note_id) {
            self.active_note_id = note.id;
            self.note_title = note.title.clone();
            self.note_body = note.content.clone();
            self.note_dirty = false;
            self.note_last_edit = None;
        } else {
            self.clear_note();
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
                .then_with(|| a.app_display_name.cmp(&b.app_display_name))
        });

        let total_secs: u64 = entries.iter().map(|e| e.total_secs).sum();
        let coding_secs: u64 = entries
            .iter()
            .filter(|e| {
                dexlet_core::tracker::is_coding_executable(&e.app_exe, &self.settings.coding_apps)
            })
            .map(|e| e.total_secs)
            .sum();

        self.stats_data = StatsData {
            range: self.stats_range,
            total_secs,
            coding_secs,
            entries,
        };
    }

    fn send_task_complete(&self) {
        let _ = send_ipc_message(
            DEFAULT_PIPE_NAME,
            &IpcMessage::TriggerReaction {
                reaction: PetReaction::TaskComplete,
            },
        );
    }

    fn notify_settings_updated(&self) {
        let _ = send_ipc_message(DEFAULT_PIPE_NAME, &IpcMessage::SettingsUpdated);
    }

    fn notify_reminders_updated(&self) {
        let _ = send_ipc_message(DEFAULT_PIPE_NAME, &IpcMessage::RemindersUpdated);
    }

    fn clear_reminder_draft(&mut self) {
        self.reminder_title.clear();
        self.reminder_mode = ReminderMode::In;
        self.reminder_preset_idx = 0;
        self.reminder_repeat_idx = 0;
        self.reminder_time_input = "1:00 PM".to_owned();
        self.reminder_interval_value = "1".to_owned();
        self.reminder_interval_unit = IntervalUnit::Hours;
        self.reminder_kind = ReminderKind::General;
        self.editing_reminder = None;
    }

    fn load_reminder_draft(&mut self, id: i64) {
        let Some(reminder) = self.reminders.iter().find(|r| r.id == id).cloned() else {
            return;
        };
        self.editing_reminder = Some(id);
        self.reminder_title = reminder.title.clone();
        self.reminder_kind = reminder.kind;
        let rule = reminder.repeat_rule.as_deref().map(str::trim);
        self.reminder_repeat_idx = repeat_index_for_rule(rule);
        if let Some(mins) = rule
            .and_then(|r| r.strip_prefix("hourly_interval:"))
            .and_then(|raw| raw.trim().parse::<u32>().ok())
            .filter(|m| *m > 0)
        {
            let (value, unit) = interval_fields_for_minutes(mins);
            self.reminder_mode = ReminderMode::Every;
            self.reminder_interval_value = value;
            self.reminder_interval_unit = unit;
        } else {
            self.reminder_mode = ReminderMode::AtTime;
            let time = parse_trigger_local(&reminder.trigger_at)
                .map(|dt| format_clock_12h(dt.hour(), dt.minute()))
                .unwrap_or_else(|| "1:00 PM".to_owned());
            self.reminder_time_input = time;
        }
    }

    fn persist_settings(&mut self) {
        let _ = self.storage.save_app_settings(&self.settings);
        self.settings_saved_until = Some(Instant::now() + Duration::from_secs(2));
        self.notify_settings_updated();
    }

    fn handle_focus_action(&mut self, action: FocusAction) {
        let command = match action {
            FocusAction::Start => PomodoroCommand::Start,
            FocusAction::Pause => PomodoroCommand::Pause,
            FocusAction::Resume => PomodoroCommand::Resume,
            FocusAction::Skip => PomodoroCommand::Skip,
            FocusAction::Reset => PomodoroCommand::Reset,
        };
        let _ = send_ipc_message(DEFAULT_PIPE_NAME, &IpcMessage::PomodoroCommand { command });
        // Optimistic local state so buttons respond on the same frame; the
        // overlay's authoritative PomodoroSync arrives within one wake.
        match command {
            PomodoroCommand::Start => {
                self.pomodoro_phase = PomodoroPhase::Focus;
                self.pomodoro_remaining_secs = self.settings.pomodoro_focus_secs;
                self.pomodoro_running = true;
            }
            PomodoroCommand::Pause => self.pomodoro_running = false,
            PomodoroCommand::Resume => self.pomodoro_running = true,
            PomodoroCommand::Reset => {
                self.pomodoro_phase = PomodoroPhase::Idle;
                self.pomodoro_remaining_secs = self.settings.pomodoro_focus_secs;
                self.pomodoro_running = false;
            }
            PomodoroCommand::Skip | PomodoroCommand::Toggle => {}
        }
        self.refresh_wake_flag();
    }

    fn toggle_pomodoro(&mut self) {
        let command = match self.pomodoro_phase {
            PomodoroPhase::Idle => PomodoroCommand::Start,
            _ if self.pomodoro_running => PomodoroCommand::Pause,
            _ => PomodoroCommand::Resume,
        };
        self.handle_focus_action(match command {
            PomodoroCommand::Start => FocusAction::Start,
            PomodoroCommand::Pause => FocusAction::Pause,
            PomodoroCommand::Resume => FocusAction::Resume,
            _ => FocusAction::Start,
        });
    }

    fn handle_task_action(&mut self, action: TaskAction) {
        match action {
            TaskAction::Add => {
                let title = self.task_input.trim().to_owned();
                if !title.is_empty() && self.storage.add_todo(&title).is_ok() {
                    self.task_input.clear();
                    self.todos = self.storage.list_todos().unwrap_or_default();
                }
            }
            TaskAction::Toggle(id) => {
                let was_incomplete = self.todos.iter().any(|t| t.id == id && !t.completed);
                if let Ok(Some(updated)) = self.storage.toggle_todo(id) {
                    if was_incomplete && updated.completed {
                        self.send_task_complete();
                    }
                    self.todos = self.storage.list_todos().unwrap_or_default();
                }
            }
            TaskAction::MoveUp(id) => self.reorder_task(id, -1),
            TaskAction::MoveDown(id) => self.reorder_task(id, 1),
            TaskAction::Delete(id) => {
                if self.storage.delete_todo(id).unwrap_or(false) {
                    self.todos = self.storage.list_todos().unwrap_or_default();
                }
            }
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
    }

    fn handle_note_action(&mut self, action: NoteAction) {
        match action {
            NoteAction::Open(id) => {
                if id != self.active_note_id {
                    self.flush_note();
                    self.load_note(id);
                }
                self.notes_mode = NotesMode::Editor;
            }
            NoteAction::BackToList => {
                self.flush_note();
                self.notes_mode = NotesMode::List;
            }
            NoteAction::New => {
                self.flush_note();
                let title = format!("Note {}", self.notes.len() + 1);
                if let Ok(note) = self.storage.create_note(&title, "") {
                    let id = note.id;
                    self.notes.push(note);
                    self.load_note(id);
                    self.notes_mode = NotesMode::Editor;
                    let _ = send_ipc_message(
                        DEFAULT_PIPE_NAME,
                        &IpcMessage::PlaySound {
                            cue: SoundCue::NoteAdded,
                        },
                    );
                }
            }
            NoteAction::Delete(id) => {
                if id == self.active_note_id {
                    self.flush_note();
                }
                self.delete_note_and_select(id);
            }
            NoteAction::Edited => {
                self.note_dirty = true;
                self.note_last_edit = Some(Instant::now());
            }
        }
        self.refresh_wake_flag();
    }

    /// Delete a note and pick a clean fallback. Deleting the last note leaves
    /// an empty list with no active note instead of an invalid selection.
    fn delete_note_and_select(&mut self, id: i64) {
        let _ = self.storage.delete_note(id);
        self.notes = self.storage.list_notes().unwrap_or_default();
        let active_missing = !self.notes.iter().any(|n| n.id == self.active_note_id);
        if self.active_note_id == id || active_missing {
            if let Some(first_id) = self.notes.first().map(|n| n.id) {
                self.load_note(first_id);
            } else {
                self.clear_note();
                self.notes_mode = NotesMode::List;
            }
        }
    }

    fn handle_reminder_action(&mut self, action: ReminderAction) {
        match action {
            ReminderAction::Add | ReminderAction::Save => {
                let title = self.reminder_title.trim().to_owned();
                if title.is_empty() {
                    return;
                }
                let now = Local::now();
                let Ok(schedule) = build_reminder_schedule(
                    self.reminder_mode,
                    now,
                    self.reminder_preset_idx,
                    self.reminder_repeat_idx,
                    &self.reminder_time_input,
                    &self.reminder_interval_value,
                    self.reminder_interval_unit,
                ) else {
                    return;
                };
                let trigger = schedule.trigger_at.to_rfc3339();
                let saved = if let Some(id) = self.editing_reminder {
                    self.storage
                        .update_reminder(
                            id,
                            &title,
                            &trigger,
                            schedule.repeat_rule.as_deref(),
                            self.reminder_kind,
                        )
                        .ok()
                        .flatten()
                        .is_some()
                } else {
                    self.storage
                        .add_reminder_with_kind(
                            &title,
                            &trigger,
                            schedule.repeat_rule.as_deref(),
                            self.reminder_kind,
                        )
                        .is_ok()
                };
                if saved {
                    self.reminder_title.clear();
                    self.editing_reminder = None;
                    self.reminders = self.storage.list_reminders().unwrap_or_default();
                    self.notify_reminders_updated();
                }
            }
            ReminderAction::CancelEdit => self.clear_reminder_draft(),
            ReminderAction::Edit(id) => self.load_reminder_draft(id),
            ReminderAction::Toggle(id) => {
                if self.storage.toggle_reminder(id).is_ok() {
                    self.reminders = self.storage.list_reminders().unwrap_or_default();
                    self.notify_reminders_updated();
                }
            }
            ReminderAction::Delete(id) => {
                if self.storage.delete_reminder(id).unwrap_or(false) {
                    self.reminders = self.storage.list_reminders().unwrap_or_default();
                    if self.editing_reminder == Some(id) {
                        self.clear_reminder_draft();
                    }
                    self.notify_reminders_updated();
                }
            }
        }
    }

    fn handle_settings_action(&mut self, action: SettingsAction) {
        let now = Instant::now();
        match action {
            SettingsAction::SavePetName => {
                let (ax, ay) = self
                    .storage
                    .get_pet_profile()
                    .ok()
                    .flatten()
                    .map_or((-1, -1), |p| (p.anchor_x, p.anchor_y));
                if let Ok(profile) = self
                    .storage
                    .upsert_pet_profile(&self.pet_name_input, ax, ay)
                {
                    self.pet_name = profile.name.clone();
                    self.pet_name_input = profile.name;
                    self.settings_saved_until = Some(now + Duration::from_secs(2));
                    self.notify_settings_updated();
                }
            }
            SettingsAction::SetPersonality(personality) => {
                self.settings.pet_personality = personality;
                self.persist_settings();
            }
            SettingsAction::ToggleSound(enabled) => {
                self.settings.sound_enabled = enabled;
                self.persist_settings();
            }
            SettingsAction::SetSoundVolume(volume) => {
                self.settings.sound_volume = volume.min(100);
                self.persist_settings();
            }
            SettingsAction::TestSound => {
                let _ = send_ipc_message(
                    DEFAULT_PIPE_NAME,
                    &IpcMessage::PlaySound {
                        cue: SoundCue::TaskComplete,
                    },
                );
            }
            SettingsAction::ToggleFullscreen(enabled) => {
                self.settings.hide_in_fullscreen = enabled;
                self.persist_settings();
            }
            SettingsAction::SetIdleThreshold(secs) => {
                self.settings.idle_threshold_secs = secs;
                self.persist_settings();
            }
            SettingsAction::SetPomodoroPreset(idx) => {
                if let Some((focus_m, short_m, long_m, _)) = POMODORO_PRESETS.get(idx as usize) {
                    self.settings.pomodoro_focus_secs = focus_m * 60;
                    self.settings.pomodoro_short_break_secs = short_m * 60;
                    self.settings.pomodoro_long_break_secs = long_m * 60;
                    self.persist_settings();
                }
            }
            SettingsAction::SetBreakNudge(mins) => {
                self.break_nudge_mins = mins;
                let _ = self
                    .storage
                    .set_setting(KEY_BREAK_NUDGE_MINS, &mins.to_string());
                self.settings_saved_until = Some(now + Duration::from_secs(2));
                self.notify_settings_updated();
            }
            SettingsAction::SetMotionStyle(style) => {
                self.motion_style = style;
                let _ = self
                    .storage
                    .set_setting(KEY_MOTION_STYLE, style.as_setting());
                if style == MotionStyle::Calm {
                    self.enter.snap_to(self.enter.target());
                }
                self.settings_saved_until = Some(now + Duration::from_secs(2));
                self.notify_settings_updated();
            }
            SettingsAction::ToggleIdleRoam(enabled) => {
                self.settings.idle_roam_enabled = enabled;
                self.persist_settings();
            }
            SettingsAction::SetRoamInterval(mins) => {
                self.settings.roam_interval_mins = mins;
                self.persist_settings();
            }
            SettingsAction::TriggerPreview(preview) => {
                let _ =
                    send_ipc_message(DEFAULT_PIPE_NAME, &IpcMessage::TriggerPreview { preview });
                self.settings_saved_until = Some(now + Duration::from_secs(1));
            }
            SettingsAction::ToggleAutostart(enabled) => {
                if autostart::set_autostart_enabled(enabled).is_ok() {
                    self.autostart_enabled = enabled;
                    let _ = self.storage.set_setting(
                        KEY_AUTOSTART_ENABLED,
                        if enabled { "true" } else { "false" },
                    );
                    self.settings_saved_until = Some(now + Duration::from_secs(2));
                }
            }
            SettingsAction::SetToggleHotkey(preset) => {
                self.toggle_hotkey = preset;
                self.hotkey_registered = None;
                let _ = self.storage.save_toggle_hotkey(preset);
                self.settings_saved_until = Some(now + Duration::from_secs(2));
                self.notify_settings_updated();
            }
        }
    }

    fn apply_anchor(&mut self, ui: &mut Ui<'_>) {
        if self.anchor_applied {
            return;
        }
        let Some(anchor) = self.anchor else {
            return;
        };
        let monitors = ui.monitors();
        if monitors.is_empty() {
            return;
        }
        let target = monitors
            .iter()
            .min_by_key(|m| {
                let dw = (m.work_area.w - anchor.work_w as f32).abs();
                let dh = (m.work_area.h - anchor.work_h as f32).abs();
                ((dw + dh) * 10.0) as i64
            })
            .copied();
        if let Some(monitor) = target {
            ui.set_window_position(
                monitor.work_area.x + anchor.dx as f32,
                monitor.work_area.y + anchor.dy as f32,
            );
            self.anchor_applied = true;
        }
    }

    fn status_line(&self) -> String {
        if self.onboarding {
            return "Let's get you set up".to_owned();
        }
        let phase = self.pomodoro_phase;
        if self.pomodoro_running {
            let word = match phase {
                PomodoroPhase::Focus => "Focusing",
                PomodoroPhase::ShortBreak => "Short break",
                PomodoroPhase::LongBreak => "Long break",
                PomodoroPhase::Idle => "Ready",
            };
            format!("{} · {}", word, format_mm_ss(self.pomodoro_remaining_secs))
        } else if phase == PomodoroPhase::Idle {
            "Ready when you are".to_owned()
        } else {
            "Paused".to_owned()
        }
    }

    fn show_onboarding(&mut self, ui: &mut Ui<'_>) {
        let opacity = self.enter.value().clamp(0.0, 1.0);
        let mut submitted = false;
        ui.container(Style::column().w_fill().h_fill().p(12.0).opacity(opacity))
            .children(|ui| {
                ui.container(
                    Style::column()
                        .w_fill()
                        .h_fill()
                        .p(20)
                        .gap(12)
                        .justify_center()
                        .items_center()
                        .rounded(20)
                        .bg(GLASS)
                        .border(1, RIM)
                        .shadow(24, 8, crate::theme::MUTED_SLATE.alpha(0.35)),
                )
                .children(|ui| {
                    ui.icon(IconName::Sparkle).size(30).text_color(MINT);
                    ui.text("Name your Dexlet")
                        .text_size(20)
                        .font_semibold()
                        .text_color(MIST);
                    ui.text("What should I call your little companion?")
                        .text_sm()
                        .text_color(SLATE_TEXT);
                    if ui
                        .text_input(&mut self.onboarding_input)
                        .placeholder("Dex")
                        .max_length(24)
                        .w_fill()
                        .submitted()
                    {
                        submitted = true;
                    }
                    if ui.button("Let's go").primary().w_fill().clicked() {
                        submitted = true;
                    }
                    ui.text("Up to 24 characters. You can rename later.")
                        .text_sm()
                        .text_color(MUTED_SLATE);
                });
            });

        if submitted {
            self.commit_onboarding();
        }
    }

    fn commit_onboarding(&mut self) {
        let name = sanitize_pet_name(&self.onboarding_input);
        let (ax, ay) = self
            .storage
            .get_pet_profile()
            .ok()
            .flatten()
            .map_or((-1, -1), |p| (p.anchor_x, p.anchor_y));
        if self.storage.upsert_pet_profile(&name, ax, ay).is_ok() {
            self.pet_name = name;
            self.onboarding = false;
            self.send_task_complete();
            self.notify_settings_updated();
            self.begin_close();
        }
    }

    fn show_header(&mut self, ui: &mut Ui<'_>) {
        let status = self.status_line();
        ui.row().w_fill().items_center().gap(8).children(|ui| {
            ui.column().w_fill().gap(1).children(|ui| {
                ui.text(&self.pet_name)
                    .text_size(16)
                    .font_semibold()
                    .text_color(MIST)
                    .truncate();
                ui.text(status)
                    .text_sm()
                    .text_color(SLATE_TEXT)
                    .tabular_nums(true)
                    .truncate();
            });
            let settings_active = self.active_tab == DashboardTab::Settings;
            let gear = ui
                .button("Settings")
                .ghost()
                .small()
                .icon_only()
                .icon(IconName::Settings)
                .tooltip("Settings");
            let gear = if settings_active {
                gear.outline()
            } else {
                gear
            };
            if gear.clicked() {
                self.set_tab(DashboardTab::Settings);
            }
            let pin_icon = if self.pinned {
                IconName::Pin
            } else {
                IconName::PinOff
            };
            if ui
                .button("Pin popover")
                .ghost()
                .small()
                .icon_only()
                .icon(pin_icon)
                .tooltip(if self.pinned { "Unpin" } else { "Keep open" })
                .clicked()
            {
                self.pinned = !self.pinned;
            }
            if ui
                .button("Close popover")
                .ghost()
                .small()
                .icon_only()
                .icon(IconName::Close)
                .tooltip("Close")
                .clicked()
            {
                self.begin_close();
            }
        });
    }

    fn show_tabs(&mut self, ui: &mut Ui<'_>) {
        let mut tab = self.active_tab;
        let changed = ui
            .segmented(&mut tab)
            .small()
            .w_fill()
            .aria_label("Sections")
            .children(|group| {
                group
                    .item(DashboardTab::ScreenTime, "Stats")
                    .icon(IconName::Clock);
                group
                    .item(DashboardTab::Pomodoro, "Focus")
                    .icon(IconName::Timer);
                group
                    .item(DashboardTab::Todos, "Tasks")
                    .icon(IconName::Checklist);
                group
                    .item(DashboardTab::Notepad, "Notes")
                    .icon(IconName::FileText);
                group
                    .item(DashboardTab::Reminders, "Remind")
                    .icon(IconName::Bell);
            });
        if changed {
            self.set_tab(tab);
        }
    }

    fn show_body(&mut self, ui: &mut Ui<'_>) {
        match self.active_tab {
            DashboardTab::ScreenTime => {
                if show_stats(ui, &mut self.stats_range, &self.stats_data) {
                    self.stats_data.range = self.stats_range;
                    self.refresh_stats();
                }
            }
            DashboardTab::Pomodoro => {
                let recent_sessions = self
                    .storage
                    .recent_pomodoro_sessions(20)
                    .unwrap_or_default();
                let total_secs = match self.pomodoro_phase {
                    PomodoroPhase::Idle => self.settings.pomodoro_focus_secs,
                    PomodoroPhase::Focus => self.settings.pomodoro_focus_secs,
                    PomodoroPhase::ShortBreak => self.settings.pomodoro_short_break_secs,
                    PomodoroPhase::LongBreak => self.settings.pomodoro_long_break_secs,
                };
                let progress = if total_secs == 0 {
                    0.0
                } else {
                    (total_secs.saturating_sub(self.pomodoro_remaining_secs) as f64
                        / total_secs as f64)
                        .clamp(0.0, 1.0)
                };
                let data = FocusData {
                    phase: self.pomodoro_phase,
                    remaining_secs: self.pomodoro_remaining_secs,
                    default_focus_secs: self.settings.pomodoro_focus_secs,
                    is_running: self.pomodoro_running,
                    progress,
                    completed_blocks: self.pomodoro_blocks,
                    recent_sessions,
                };
                if let Some(action) = show_focus(ui, &data) {
                    self.handle_focus_action(action);
                }
            }
            DashboardTab::Todos => {
                if let Some(action) =
                    show_tasks(ui, &self.todos, &mut self.task_filter, &mut self.task_input)
                {
                    self.handle_task_action(action);
                }
            }
            DashboardTab::Notepad => {
                let now = Local::now();
                if let Some(action) = show_notes(
                    ui,
                    &self.notes,
                    self.active_note_id,
                    self.notes_mode,
                    &mut self.note_title,
                    &mut self.note_body,
                    self.note_dirty,
                    now,
                ) {
                    self.handle_note_action(action);
                }
            }
            DashboardTab::Reminders => {
                let now = Local::now();
                let draft = ReminderDraft {
                    title: &mut self.reminder_title,
                    mode: &mut self.reminder_mode,
                    preset_idx: &mut self.reminder_preset_idx,
                    repeat_idx: &mut self.reminder_repeat_idx,
                    time_input: &mut self.reminder_time_input,
                    interval_value: &mut self.reminder_interval_value,
                    interval_unit: &mut self.reminder_interval_unit,
                    kind: &mut self.reminder_kind,
                };
                if let Some(action) = show_reminders(
                    ui,
                    &self.reminders,
                    now,
                    draft,
                    self.editing_reminder.is_some(),
                ) {
                    self.handle_reminder_action(action);
                }
            }
            DashboardTab::Settings => {
                let saved_flash = self.settings_saved_until.is_some();
                if let Some(action) = show_settings(
                    ui,
                    &mut self.pet_name_input,
                    &self.settings,
                    self.break_nudge_mins,
                    self.motion_style,
                    self.autostart_enabled,
                    self.toggle_hotkey,
                    self.hotkey_registered,
                    saved_flash,
                ) {
                    self.handle_settings_action(action);
                }
            }
        }
    }
}

impl App for DashboardApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if ui.window() != Window::MAIN {
            return;
        }
        self.apply_anchor(ui);

        // Esc collapses the popover back into the pet.
        if ui.take_key(Key::Escape) {
            self.begin_close();
        }

        // Clicking outside (focus loss) collapses an unpinned popover.
        let focused = ui.window_focused();
        if focused {
            self.ever_focused = true;
        }
        if !self.onboarding
            && !self.pinned
            && self.ever_focused
            && !focused
            && self.closing_since.is_none()
            && self.opened_at.elapsed() > FOCUS_LOSS_GRACE
        {
            self.begin_close();
        }

        if self.onboarding {
            self.show_onboarding(ui);
            return;
        }

        let opacity = self.enter.value().clamp(0.0, 1.0);
        let slide = (1.0 - opacity) * 10.0;

        ui.container(Style::column().w_fill().h_fill().p(12.0).opacity(opacity))
            .children(|ui| {
                ui.container(
                    Style::column()
                        .w_fill()
                        .h_fill()
                        .mt(slide)
                        .p(14)
                        .gap(10)
                        .rounded(20)
                        .bg(GLASS)
                        .border(1, RIM)
                        .shadow(24, 8, crate::theme::MUTED_SLATE.alpha(0.35)),
                )
                .children(|ui| {
                    // Subtle lighter sheen band at the top of the glass.
                    ui.container(Style::column().w_fill().h(1).bg(GLASS_SOFT).rounded(1));
                    self.show_header(ui);
                    ui.row().w_fill().gap(6).items_center().children(|ui| {
                        self.show_tabs(ui);
                    });
                    ui.container(Style::column().w_fill().h(CONTENT_HEIGHT))
                        .children(|ui| {
                            self.show_body(ui);
                        });
                });
            });
    }

    fn close_requested(&mut self, _window: Window) -> bool {
        self.flush_note();
        true
    }

    fn update(&mut self, app: &mut AppControl<'_>) {
        self.ensure_background_workers(app);
        let now = Instant::now();

        // Advance the popover entrance/exit spring.
        if !self.enter.is_settled() {
            self.enter.step(ENTER_STEP.as_secs_f32(), self.motion_style);
        }
        if let Some(since) = self.closing_since {
            if now.saturating_duration_since(since) >= CLOSE_ANIMATION_MAX {
                self.flush_note();
                let _ = send_ipc_message(DEFAULT_PIPE_NAME, &IpcMessage::ClosePopover);
                app.quit();
                return;
            }
        }

        // One-shot startup action (tray "Start / Pause Focus").
        if self.startup_toggle_pomodoro {
            self.startup_toggle_pomodoro = false;
            self.toggle_pomodoro();
        }

        // Drain incoming IPC requests from dexlet-overlay.
        let mut messages = Vec::new();
        if let Some(rx) = self.ipc_rx.as_ref() {
            while let Ok(msg) = rx.try_recv() {
                messages.push(msg);
            }
        }
        for msg in messages {
            match msg {
                IpcMessage::FocusTab { tab } => {
                    self.set_tab(tab);
                    app.focus_window(Window::MAIN);
                }
                IpcMessage::OpenPopover {
                    tab,
                    dx,
                    dy,
                    work_w,
                    work_h,
                } => {
                    self.reopen();
                    self.set_tab(tab);
                    self.anchor = Some(PopoverAnchor {
                        dx,
                        dy,
                        work_w,
                        work_h,
                    });
                    self.anchor_applied = false;
                    app.focus_window(Window::MAIN);
                }
                IpcMessage::OpenOnboarding {
                    dx,
                    dy,
                    work_w,
                    work_h,
                } => {
                    self.reopen();
                    self.anchor = Some(PopoverAnchor {
                        dx,
                        dy,
                        work_w,
                        work_h,
                    });
                    self.anchor_applied = false;
                    self.onboarding = true;
                    app.focus_window(Window::MAIN);
                }
                IpcMessage::ClosePopover => self.begin_close(),
                IpcMessage::TogglePomodoro => self.toggle_pomodoro(),
                IpcMessage::PomodoroSync {
                    phase,
                    remaining_secs,
                    is_running,
                    completed_blocks,
                } => {
                    self.pomodoro_phase = phase;
                    self.pomodoro_remaining_secs = remaining_secs;
                    self.pomodoro_running = is_running;
                    self.pomodoro_blocks = completed_blocks;
                }
                IpcMessage::HotkeyStatus { preset, registered } => {
                    self.toggle_hotkey = preset;
                    self.hotkey_registered = Some(registered);
                }
                IpcMessage::SettingsUpdated
                | IpcMessage::PomodoroCommand { .. }
                | IpcMessage::TriggerReaction { .. }
                | IpcMessage::RemindersUpdated
                | IpcMessage::TriggerPreview { .. }
                | IpcMessage::PlaySound { .. }
                | IpcMessage::WakePet
                | IpcMessage::Ping => {}
            }
        }

        // Debounced note autosave (500 ms after last keystroke).
        if self.note_dirty {
            if let Some(last) = self.note_last_edit {
                if now.saturating_duration_since(last) >= NOTE_AUTOSAVE_DEBOUNCE {
                    self.flush_note();
                }
            }
        }

        // Clear Settings "Saved" flash badge.
        if let Some(until) = self.settings_saved_until {
            if now >= until {
                self.settings_saved_until = None;
            }
        }

        // Periodically refresh screen time stats while viewing Stats.
        if self.active_tab == DashboardTab::ScreenTime
            && now.saturating_duration_since(self.last_stats_refresh) >= DATA_REFRESH_INTERVAL
        {
            self.last_stats_refresh = now;
            self.refresh_stats();
        }

        self.refresh_wake_flag();

        if app.windows().is_empty() {
            self.flush_note();
            app.quit();
        }
    }
}

impl Drop for DashboardApp {
    fn drop(&mut self) {
        self.flush_note();
        let _ = send_ipc_message(DEFAULT_PIPE_NAME, &IpcMessage::ClosePopover);
        self.wake_signal.stop();
        if let Some(handle) = self.timer_thread.take() {
            let _ = handle.join();
        }
        if let Some(handle) = self.ipc_thread.take() {
            let _ = handle.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::aurora_theme;
    use cpui::{Context, Offscreen};

    fn seeded_app(onboarding: bool) -> DashboardApp {
        let storage = Storage::open_in_memory().expect("memory db");
        if !onboarding {
            let _ = storage.upsert_pet_profile("Nova", 0, 0);
        }
        if let Ok(a) = storage.add_todo("Draft the project update") {
            let _ = a;
        }
        if let Ok(b) = storage.add_todo("Reply to Mira about Friday") {
            let _ = storage.toggle_todo(b.id);
        }
        if let Ok(c) = storage.add_todo("Water the desk plant") {
            let _ = c;
        }
        let _ = storage.create_note("Ideas", "Small things, done well.");
        let _ = storage.add_reminder("Stretch and look away", "2026-12-30T15:00", Some("daily"));
        let _ = storage.add_reminder("Call the dentist", "2026-12-30T17:30", None);
        if let Ok(id) = storage.insert_pomodoro_session("focus", 1500, "2026-12-30T09:00") {
            let _ = storage.complete_pomodoro_session(id, 1500, true, "2026-12-30T09:25");
        }
        if let Ok(id) = storage.insert_pomodoro_session("focus", 300, "2026-12-30T09:30") {
            let _ = storage.complete_pomodoro_session(id, 300, true, "2026-12-30T09:35");
        }
        if let Ok(id) = storage.insert_pomodoro_session("short_break", 300, "2026-12-30T09:26") {
            let _ = storage.complete_pomodoro_session(id, 300, true, "2026-12-30T09:31");
        }
        let today = "2026-12-30";
        for (exe, name, secs) in [
            ("code.exe", "Visual Studio Code", 5400),
            ("chrome.exe", "Google Chrome", 2100),
            ("slack.exe", "Slack", 900),
        ] {
            let _ = storage.insert_or_extend_usage_session(
                None,
                exe,
                name,
                &format!("{today}T08:00"),
                &format!("{today}T10:00"),
                secs,
            );
        }
        let config = StartupConfig {
            tab: DashboardTab::Pomodoro,
            onboarding,
            anchor: None,
            toggle_pomodoro: false,
        };
        let mut app = DashboardApp::new(storage, DashboardTab::Pomodoro, config);
        app.motion_style = MotionStyle::Calm;
        app.enter.snap_to(1.0);
        app.pomodoro_phase = PomodoroPhase::Focus;
        app.pomodoro_remaining_secs = 1112;
        app.pomodoro_running = true;
        app.pomodoro_blocks = 2;
        app
    }

    fn dump_raw(name: &str, width: u32, height: u32, pixels: &[u32]) {
        let Ok(dir) = std::env::var("DEXLET_PREVIEW_DIR") else {
            return;
        };
        let mut bytes = Vec::with_capacity(pixels.len() * 4);
        for px in pixels {
            bytes.extend_from_slice(&px.to_le_bytes());
        }
        let path = std::path::Path::new(&dir).join(format!("{name}_{width}x{height}.raw"));
        let _ = std::fs::write(path, bytes);
    }

    #[test]
    fn every_tab_and_onboarding_render_offscreen() {
        let mut app = seeded_app(false);
        let mut target = Offscreen::new(392.0, 552.0, 1.0).expect("offscreen target");
        let mut ctx = Context::new(aurora_theme());

        for (tab, name) in [
            (DashboardTab::ScreenTime, "stats"),
            (DashboardTab::Pomodoro, "focus"),
            (DashboardTab::Todos, "tasks"),
            (DashboardTab::Notepad, "notes"),
            (DashboardTab::Reminders, "reminders"),
            (DashboardTab::Settings, "settings"),
        ] {
            app.active_tab = tab;
            ctx.frame(&mut target, &mut app);
            ctx.frame(&mut target, &mut app);
            let snap = target.snapshot();
            dump_raw(name, snap.width, snap.height, &snap.pixels);
        }

        // Notes editor view as well as the list view.
        app.active_tab = DashboardTab::Notepad;
        app.notes_mode = NotesMode::Editor;
        ctx.frame(&mut target, &mut app);
        ctx.frame(&mut target, &mut app);
        let snap = target.snapshot();
        dump_raw("notes_editor", snap.width, snap.height, &snap.pixels);

        // Reminders composer in `At time` and `Every` modes.
        app.active_tab = DashboardTab::Reminders;
        app.reminder_mode = ReminderMode::AtTime;
        ctx.frame(&mut target, &mut app);
        ctx.frame(&mut target, &mut app);
        let snap = target.snapshot();
        dump_raw("reminders_at", snap.width, snap.height, &snap.pixels);

        app.reminder_mode = ReminderMode::Every;
        ctx.frame(&mut target, &mut app);
        ctx.frame(&mut target, &mut app);
        let snap = target.snapshot();
        dump_raw("reminders_every", snap.width, snap.height, &snap.pixels);

        let mut first_run = seeded_app(true);
        ctx.frame(&mut target, &mut first_run);
        ctx.frame(&mut target, &mut first_run);
        let snap = target.snapshot();
        dump_raw("onboarding", snap.width, snap.height, &snap.pixels);
        assert!(first_run.onboarding);
    }

    #[test]
    fn default_dashboard_tab_is_stats() {
        let storage = Storage::open_in_memory().expect("memory db");
        let _ = storage.upsert_pet_profile("Nova", 0, 0);
        let config = StartupConfig {
            tab: DashboardTab::ScreenTime,
            onboarding: false,
            anchor: None,
            toggle_pomodoro: false,
        };
        let app = DashboardApp::new(storage, DashboardTab::ScreenTime, config);
        assert_eq!(app.active_tab, DashboardTab::ScreenTime);
    }

    #[test]
    fn notes_create_switch_delete_keep_state_consistent() {
        let storage = Storage::open_in_memory().expect("memory db");
        let _ = storage.upsert_pet_profile("Nova", 0, 0);
        let first = storage.create_note("First", "alpha body").expect("first");
        let second = storage.create_note("Second", "beta body").expect("second");
        let config = StartupConfig {
            tab: DashboardTab::Notepad,
            onboarding: false,
            anchor: None,
            toggle_pomodoro: false,
        };
        let mut app = DashboardApp::new(storage, DashboardTab::Notepad, config);
        assert_eq!(app.notes.len(), 2);
        assert_eq!(app.notes_mode, NotesMode::List);
        assert_eq!(app.active_note_id, first.id);

        // Clicking a note opens it immediately in the editor.
        app.handle_note_action(NoteAction::Open(second.id));
        assert_eq!(app.notes_mode, NotesMode::Editor);
        assert_eq!(app.active_note_id, second.id);
        assert_eq!(app.note_title, "Second");
        assert_eq!(app.note_body, "beta body");

        // Editing and switching notes flushes synchronously to SQLite.
        app.note_title = "Second edited".to_owned();
        app.note_body = "beta body changed".to_owned();
        app.handle_note_action(NoteAction::Edited);
        assert!(app.note_dirty);
        app.handle_note_action(NoteAction::Open(first.id));
        assert!(!app.note_dirty);
        assert_eq!(app.active_note_id, first.id);
        let persisted = app.storage.list_notes().expect("notes");
        let saved_second = persisted
            .iter()
            .find(|note| note.id == second.id)
            .expect("second persists");
        assert_eq!(saved_second.title, "Second edited");
        assert_eq!(saved_second.content, "beta body changed");

        // + New creates a note and edits it right away.
        app.handle_note_action(NoteAction::New);
        assert_eq!(app.notes.len(), 3);
        assert_eq!(app.notes_mode, NotesMode::Editor);
        let new_id = app.active_note_id;
        assert_ne!(new_id, first.id);
        assert_eq!(app.note_title, "Note 3");

        // Back to list flushes the pending edits.
        app.note_title = "Third".to_owned();
        app.handle_note_action(NoteAction::Edited);
        app.handle_note_action(NoteAction::BackToList);
        assert_eq!(app.notes_mode, NotesMode::List);
        assert!(!app.note_dirty);

        // Deleting the active note falls back to a remaining note.
        app.handle_note_action(NoteAction::Delete(new_id));
        assert_eq!(app.notes.len(), 2);
        assert_ne!(app.active_note_id, new_id);
        assert!(app.notes.iter().any(|note| note.id == app.active_note_id));

        // Deleting every remaining note clears selection gracefully and returns to List.
        let remaining: Vec<i64> = app.notes.iter().map(|note| note.id).collect();
        app.notes_mode = NotesMode::Editor;
        for id in remaining {
            app.handle_note_action(NoteAction::Delete(id));
        }
        assert!(app.notes.is_empty());
        assert_eq!(app.active_note_id, 0);
        assert_eq!(app.notes_mode, NotesMode::List);
        assert!(app.note_title.is_empty());
        assert!(app.note_body.is_empty());
    }

    #[test]
    fn reminder_edit_save_updates_kind_and_one_minute_interval() {
        let storage = Storage::open_in_memory().expect("memory db");
        let _ = storage.upsert_pet_profile("Nova", 0, 0);
        let water = storage
            .list_reminders()
            .expect("seeded reminders")
            .into_iter()
            .find(|r| r.kind == ReminderKind::Water)
            .expect("default water reminder");
        let config = StartupConfig {
            tab: DashboardTab::Reminders,
            onboarding: false,
            anchor: None,
            toggle_pomodoro: false,
        };
        let mut app = DashboardApp::new(storage, DashboardTab::Reminders, config);

        // Editing loads title, schedule, repeat, style, and switches to Save.
        app.handle_reminder_action(ReminderAction::Edit(water.id));
        assert_eq!(app.editing_reminder, Some(water.id));
        assert_eq!(app.reminder_title, "Drink water");
        assert_eq!(app.reminder_kind, ReminderKind::Water);
        assert_eq!(app.reminder_mode, ReminderMode::Every);
        assert_eq!(app.reminder_interval_value, "1");
        assert_eq!(app.reminder_interval_unit, IntervalUnit::Hours);

        // Save changes style, title, and a 1-minute trial interval.
        app.reminder_title = "Trial sip".to_owned();
        app.reminder_kind = ReminderKind::Break;
        app.reminder_interval_value = "1".to_owned();
        app.reminder_interval_unit = IntervalUnit::Minutes;
        app.handle_reminder_action(ReminderAction::Save);
        assert_eq!(app.editing_reminder, None);
        assert!(app.reminder_title.is_empty());
        let saved = app
            .storage
            .list_reminders()
            .expect("reminders")
            .into_iter()
            .find(|r| r.id == water.id)
            .expect("updated reminder persists");
        assert_eq!(saved.title, "Trial sip");
        assert_eq!(saved.kind, ReminderKind::Break);
        assert_eq!(saved.repeat_rule.as_deref(), Some("hourly_interval:1"));

        // Cancel clears the edit state without touching SQLite.
        app.handle_reminder_action(ReminderAction::Edit(water.id));
        assert_eq!(app.reminder_title, "Trial sip");
        app.reminder_title = "Not saved".to_owned();
        app.handle_reminder_action(ReminderAction::CancelEdit);
        assert_eq!(app.editing_reminder, None);
        assert!(app.reminder_title.is_empty());
        let unchanged = app
            .storage
            .list_reminders()
            .expect("reminders")
            .into_iter()
            .find(|r| r.id == water.id)
            .expect("reminder still exists");
        assert_eq!(unchanged.title, "Trial sip");
    }

    #[test]
    fn idle_roam_toggle_persists_to_settings() {
        let storage = Storage::open_in_memory().expect("memory db");
        let _ = storage.upsert_pet_profile("Nova", 0, 0);
        let config = StartupConfig {
            tab: DashboardTab::Settings,
            onboarding: false,
            anchor: None,
            toggle_pomodoro: false,
        };
        let mut app = DashboardApp::new(storage, DashboardTab::Settings, config);
        assert!(app.settings.idle_roam_enabled);
        app.handle_settings_action(SettingsAction::ToggleIdleRoam(false));
        assert!(!app.settings.idle_roam_enabled);
        assert!(
            !app.storage
                .load_app_settings()
                .expect("settings")
                .idle_roam_enabled
        );
    }
}
