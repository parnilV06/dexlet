//! `cpui` companion dashboard shell (`DashboardApp`) with dual-pipe IPC and
//! adaptive background wake threads.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use chrono::{Duration as ChronoDuration, Local};
use cpui::{App, AppControl, IconName, Style, Ui, Window};
use dexlet_core::{
    send_ipc_message, AppSettings, AppUsageSummary, DashboardTab, IpcMessage, IpcServer, Note,
    PetReaction, PomodoroEngine, PomodoroPhase, Reminder, Storage, TodoItem, DEFAULT_PIPE_NAME,
    UI_PIPE_NAME,
};

use crate::autostart;
use crate::theme::{HAIRLINE, MINT, SURFACE_ELEVATED};
use crate::views::focus::{show_focus, FocusAction, FocusData};
use crate::views::notes::{show_notes, NoteAction};
use crate::views::reminders::{
    preset_minutes_for_index, repeat_rule_for_index, show_reminders, ReminderAction,
};
use crate::views::settings::{show_settings, SettingsAction, POMODORO_PRESETS};
use crate::views::stats::{show_stats, StatsData, StatsRange};
use crate::views::tasks::{show_tasks, TaskAction, TaskFilter};

const NOTE_AUTOSAVE_DEBOUNCE: Duration = Duration::from_millis(500);
const DATA_REFRESH_INTERVAL: Duration = Duration::from_secs(5);
const KEY_BREAK_NUDGE_MINS: &str = "break_nudge_mins";
const KEY_AUTOSTART_ENABLED: &str = "autostart_enabled";

const NAV_ITEMS: [(DashboardTab, &str, IconName); 6] = [
    (DashboardTab::ScreenTime, "Stats", IconName::Clock),
    (DashboardTab::Pomodoro, "Focus", IconName::Timer),
    (DashboardTab::Todos, "Tasks", IconName::Checklist),
    (DashboardTab::Notepad, "Notes", IconName::FileText),
    (DashboardTab::Reminders, "Reminders", IconName::Bell),
    (DashboardTab::Settings, "Settings", IconName::Settings),
];

struct WakeSignal {
    active: AtomicBool,
    stop: AtomicBool,
    mutex: Mutex<()>,
    cvar: Condvar,
}

impl WakeSignal {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            active: AtomicBool::new(false),
            stop: AtomicBool::new(false),
            mutex: Mutex::new(()),
            cvar: Condvar::new(),
        })
    }

    fn set_active(&self, active: bool) {
        let prev = self.active.swap(active, Ordering::SeqCst);
        if active && !prev {
            self.cvar.notify_one();
        }
    }

    fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
        self.cvar.notify_all();
    }
}

/// Main `cpui::App` state for the on-demand Dexlet dashboard.
pub struct DashboardApp {
    storage: Storage,
    settings: AppSettings,
    pet_name: String,
    active_tab: DashboardTab,
    // Stats
    stats_range: StatsRange,
    stats_data: StatsData,
    last_stats_refresh: Instant,
    // Focus
    pomodoro: PomodoroEngine,
    // Tasks
    todos: Vec<TodoItem>,
    task_filter: TaskFilter,
    task_input: String,
    // Notes
    notes: Vec<Note>,
    active_note_id: i64,
    note_title: String,
    note_body: String,
    note_dirty: bool,
    note_last_edit: Option<Instant>,
    // Reminders
    reminders: Vec<Reminder>,
    reminder_title: String,
    reminder_preset_idx: u8,
    reminder_repeat_idx: u8,
    // Settings
    pet_name_input: String,
    break_nudge_mins: u64,
    autostart_enabled: bool,
    settings_saved_until: Option<Instant>,
    // Background IPC + timer wake bridges
    ipc_rx: Option<mpsc::Receiver<IpcMessage>>,
    wake_signal: Arc<WakeSignal>,
    ipc_thread: Option<JoinHandle<()>>,
    timer_thread: Option<JoinHandle<()>>,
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
            .map_or_else(|| "Dex".to_owned(), |p| p.name);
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
        let (active_note_id, note_title, note_body) = notes
            .first()
            .map_or((0, String::new(), String::new()), |n| {
                (n.id, n.title.clone(), n.content.clone())
            });

        let mut app = Self {
            storage,
            settings,
            pet_name_input: pet_name.clone(),
            pet_name,
            active_tab: initial_tab,
            stats_range: StatsRange::Today,
            stats_data: StatsData::default(),
            last_stats_refresh: now,
            pomodoro: PomodoroEngine::new(),
            todos,
            task_filter: TaskFilter::All,
            task_input: String::new(),
            notes,
            active_note_id,
            note_title,
            note_body,
            note_dirty: false,
            note_last_edit: None,
            reminders,
            reminder_title: String::new(),
            reminder_preset_idx: 0,
            reminder_repeat_idx: 0,
            break_nudge_mins,
            autostart_enabled,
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
                        thread::sleep(Duration::from_millis(250));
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
        let needs_tick = self.pomodoro.is_running()
            || self.note_dirty
            || self.settings_saved_until.is_some()
            || self.active_tab == DashboardTab::ScreenTime;
        self.wake_signal.set_active(needs_tick);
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
        if let Some(n) = self.notes.iter_mut().find(|n| n.id == self.active_note_id) {
            n.title = clean_title;
            n.content = self.note_body.clone();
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
    }

    fn broadcast_pomodoro_sync(&self) {
        let msg = IpcMessage::PomodoroSync {
            phase: self.pomodoro.phase(),
            remaining_secs: self.pomodoro.remaining().as_secs(),
            is_running: self.pomodoro.is_running(),
        };
        let _ = send_ipc_message(DEFAULT_PIPE_NAME, &msg);
    }

    fn send_task_complete(&self) {
        let _ = send_ipc_message(
            DEFAULT_PIPE_NAME,
            &IpcMessage::TriggerReaction {
                reaction: PetReaction::TaskComplete,
            },
        );
    }

    fn handle_focus_action(&mut self, action: FocusAction) {
        let now = Instant::now();
        match action {
            FocusAction::Start => {
                let _ = self
                    .pomodoro
                    .start_focus(now, &self.storage, &self.settings);
            }
            FocusAction::Pause => self.pomodoro.pause(now),
            FocusAction::Resume => self.pomodoro.resume(now),
            FocusAction::Skip => {
                if let Ok(Some(ev)) = self.pomodoro.skip_phase(now, &self.storage, &self.settings) {
                    if ev.completed_phase == PomodoroPhase::Focus {
                        self.send_task_complete();
                    }
                }
            }
            FocusAction::Reset => {
                let _ = self.pomodoro.reset(&self.storage);
            }
        }
        self.broadcast_pomodoro_sync();
        self.refresh_wake_flag();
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
            NoteAction::New => {
                self.flush_note();
                let title = format!("Note {}", self.notes.len() + 1);
                if let Ok(note) = self.storage.create_note(&title, "") {
                    let id = note.id;
                    self.notes.push(note);
                    self.load_note(id);
                }
            }
            NoteAction::Select(id) => {
                if id != self.active_note_id {
                    self.flush_note();
                    self.load_note(id);
                }
            }
            NoteAction::Delete => {
                if self.notes.len() > 1 {
                    let _ = self.storage.delete_note(self.active_note_id);
                    self.notes = self.storage.list_notes().unwrap_or_default();
                    if let Some(first_id) = self.notes.first().map(|n| n.id) {
                        self.load_note(first_id);
                    }
                }
            }
            NoteAction::Edited => {
                self.note_dirty = true;
                self.note_last_edit = Some(Instant::now());
            }
        }
        self.refresh_wake_flag();
    }

    fn handle_reminder_action(&mut self, action: ReminderAction) {
        match action {
            ReminderAction::Add => {
                let title = self.reminder_title.trim().to_owned();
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
                    self.reminder_title.clear();
                    self.reminders = self.storage.list_reminders().unwrap_or_default();
                }
            }
            ReminderAction::Toggle(id) => {
                if self.storage.toggle_reminder(id).is_ok() {
                    self.reminders = self.storage.list_reminders().unwrap_or_default();
                }
            }
            ReminderAction::Delete(id) => {
                if self.storage.delete_reminder(id).unwrap_or(false) {
                    self.reminders = self.storage.list_reminders().unwrap_or_default();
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
                }
            }
            SettingsAction::ToggleFullscreen(enabled) => {
                self.settings.hide_in_fullscreen = enabled;
                let _ = self.storage.save_app_settings(&self.settings);
                self.settings_saved_until = Some(now + Duration::from_secs(2));
            }
            SettingsAction::SetIdleThreshold(secs) => {
                self.settings.idle_threshold_secs = secs;
                let _ = self.storage.save_app_settings(&self.settings);
                self.settings_saved_until = Some(now + Duration::from_secs(2));
            }
            SettingsAction::SetPomodoroPreset(idx) => {
                if let Some((focus_m, short_m, long_m, _)) = POMODORO_PRESETS.get(idx as usize) {
                    self.settings.pomodoro_focus_secs = focus_m * 60;
                    self.settings.pomodoro_short_break_secs = short_m * 60;
                    self.settings.pomodoro_long_break_secs = long_m * 60;
                    let _ = self.storage.save_app_settings(&self.settings);
                    self.settings_saved_until = Some(now + Duration::from_secs(2));
                }
            }
            SettingsAction::SetBreakNudge(mins) => {
                self.break_nudge_mins = mins;
                let _ = self
                    .storage
                    .set_setting(KEY_BREAK_NUDGE_MINS, &mins.to_string());
                self.settings_saved_until = Some(now + Duration::from_secs(2));
            }
            SettingsAction::ToggleAutostart(target) => {
                if autostart::set_autostart_enabled(target).is_ok() {
                    self.autostart_enabled = target;
                    let _ = self
                        .storage
                        .set_setting(KEY_AUTOSTART_ENABLED, &target.to_string());
                    self.settings_saved_until = Some(now + Duration::from_secs(2));
                }
            }
        }
        self.refresh_wake_flag();
    }
}

impl App for DashboardApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let prev_tab = self.active_tab;

        ui.row().fill().children(|ui| {
            // Clean elevated Aurora sidebar.
            let sidebar = Style::column()
                .w(200)
                .h_fill()
                .p(12)
                .gap(4)
                .bg(SURFACE_ELEVATED)
                .border(1, HAIRLINE);
            ui.container(sidebar).children(|ui| {
                ui.column().px(8).pt(8).pb(14).gap(2).children(|ui| {
                    ui.row().gap(8).items_center().children(|ui| {
                        ui.icon(IconName::Sparkle).size(18).text_color(MINT);
                        ui.heading("Dexlet").text_color(MINT);
                    });
                    ui.text(format_args!("Companion: {}", self.pet_name))
                        .text_sm()
                        .muted()
                        .truncate();
                });

                for (tab, label, icon) in NAV_ITEMS {
                    ui.sidebar_item(&mut self.active_tab, tab, label).icon(icon);
                }
            });

            // Main view area.
            ui.column()
                .w_fill()
                .h_fill()
                .children(|ui| match self.active_tab {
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
                        let data = FocusData {
                            phase: self.pomodoro.phase(),
                            remaining_secs: self.pomodoro.remaining().as_secs(),
                            default_focus_secs: self.settings.pomodoro_focus_secs,
                            is_running: self.pomodoro.is_running(),
                            progress: f64::from(self.pomodoro.progress()),
                            completed_blocks: self.pomodoro.completed_focus_blocks(),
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
                        if let Some(action) = show_notes(
                            ui,
                            &self.notes,
                            self.active_note_id,
                            &mut self.note_title,
                            &mut self.note_body,
                            self.note_dirty,
                        ) {
                            self.handle_note_action(action);
                        }
                    }
                    DashboardTab::Reminders => {
                        if let Some(action) = show_reminders(
                            ui,
                            &self.reminders,
                            &mut self.reminder_title,
                            &mut self.reminder_preset_idx,
                            &mut self.reminder_repeat_idx,
                        ) {
                            self.handle_reminder_action(action);
                        }
                    }
                    DashboardTab::Settings => {
                        let saved_flash = self
                            .settings_saved_until
                            .is_some_and(|until| Instant::now() < until);
                        if let Some(action) = show_settings(
                            ui,
                            &mut self.pet_name_input,
                            &self.settings,
                            self.break_nudge_mins,
                            self.autostart_enabled,
                            saved_flash,
                        ) {
                            self.handle_settings_action(action);
                        }
                    }
                });
        });

        if self.active_tab != prev_tab {
            self.flush_note();
            if self.active_tab == DashboardTab::ScreenTime {
                self.refresh_stats();
            }
            self.refresh_wake_flag();
        }
    }

    fn close_requested(&mut self, _window: Window) -> bool {
        self.flush_note();
        true
    }

    fn update(&mut self, app: &mut AppControl<'_>) {
        self.ensure_background_workers(app);
        let now = Instant::now();

        // Drain incoming IPC FocusTab requests from dexlet-overlay.
        let mut requested_tab = None;
        if let Some(rx) = self.ipc_rx.as_ref() {
            while let Ok(msg) = rx.try_recv() {
                if let IpcMessage::FocusTab { tab } = msg {
                    requested_tab = Some(tab);
                }
            }
        }
        if let Some(tab) = requested_tab {
            if tab != self.active_tab {
                self.flush_note();
                self.active_tab = tab;
                if tab == DashboardTab::ScreenTime {
                    self.refresh_stats();
                }
            }
            app.focus_window(Window::MAIN);
        }

        // Advance active Pomodoro timer.
        if self.pomodoro.is_running() {
            if let Ok(Some(ev)) = self.pomodoro.tick(&self.storage, &self.settings) {
                if ev.completed_phase == PomodoroPhase::Focus {
                    self.send_task_complete();
                }
                self.broadcast_pomodoro_sync();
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
        self.wake_signal.stop();
        if let Some(handle) = self.timer_thread.take() {
            let _ = handle.join();
        }
        if let Some(handle) = self.ipc_thread.take() {
            let _ = handle.join();
        }
    }
}
