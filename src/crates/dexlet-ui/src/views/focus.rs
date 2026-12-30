//! Focus timer view: circular arc gauge, block dots, one context-aware CTA.

use cpui::{IconName, Ui};
use dexlet_core::{PomodoroPhase, PomodoroSessionRecord};

use crate::theme::{
    filter_recent_sessions, format_duration_hm, format_mm_ss, phase_label, MINT, SLATE_TEXT, TRACK,
};
use crate::views::{dot, ring_gauge, row_style, section_label, CONTENT_HEIGHT};

/// User actions emitted from the Focus Timer view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusAction {
    Start,
    Pause,
    Resume,
    Skip,
    Reset,
}

/// Renderable snapshot of the Pomodoro engine and recent session history.
#[derive(Debug, Clone)]
pub struct FocusData {
    pub phase: PomodoroPhase,
    pub remaining_secs: u64,
    pub default_focus_secs: u64,
    pub is_running: bool,
    pub progress: f64,
    pub completed_blocks: u32,
    pub recent_sessions: Vec<PomodoroSessionRecord>,
}

/// Render the Focus view, returning any button action clicked this frame.
pub fn show_focus(ui: &mut Ui<'_>, data: &FocusData) -> Option<FocusAction> {
    let mut action = None;
    let is_idle = data.phase == PomodoroPhase::Idle;
    let display_secs = if is_idle {
        data.default_focus_secs
    } else {
        data.remaining_secs
    };
    let phase_caption = match data.phase {
        PomodoroPhase::Idle => "Ready",
        PomodoroPhase::Focus => "Focus",
        PomodoroPhase::ShortBreak => "Short break",
        PomodoroPhase::LongBreak => "Long break",
    };

    ui.column()
        .w_fill()
        .h(CONTENT_HEIGHT)
        .gap(12)
        .items_center()
        .children(|ui| {
            ring_gauge(
                ui,
                168.0,
                9.0,
                data.progress as f32,
                &format_mm_ss(display_secs),
                Some(phase_caption),
            );

            // Focus-block dots: filled for the current cycle, quiet slate otherwise.
            ui.row().gap(7).items_center().children(|ui| {
                let done = data.completed_blocks % 4;
                for i in 0..4u32 {
                    dot(ui, if i < done { MINT } else { TRACK });
                }
            });

            // One primary action for the current state, plus quiet icon actions.
            ui.row().gap(8).items_center().children(|ui| {
                if is_idle {
                    if ui
                        .button("Start Focus")
                        .primary()
                        .icon(IconName::Play)
                        .clicked()
                    {
                        action = Some(FocusAction::Start);
                    }
                } else if data.is_running {
                    if ui.button("Pause").primary().icon(IconName::Pause).clicked() {
                        action = Some(FocusAction::Pause);
                    }
                } else if ui.button("Resume").primary().icon(IconName::Play).clicked() {
                    action = Some(FocusAction::Resume);
                }

                if ui
                    .button("Skip")
                    .ghost()
                    .icon_only()
                    .icon(IconName::SkipForward)
                    .disabled(is_idle)
                    .tooltip("Skip this phase")
                    .clicked()
                {
                    action = Some(FocusAction::Skip);
                }
                if ui
                    .button("Reset")
                    .ghost()
                    .icon_only()
                    .icon(IconName::RotateCcw)
                    .disabled(is_idle)
                    .tooltip("Reset focus")
                    .clicked()
                {
                    action = Some(FocusAction::Reset);
                }
            });

            ui.spacer();

            // Recent sessions, hiding brief accidental runs.
            let filtered = filter_recent_sessions(&data.recent_sessions);
            ui.column().w_fill().h(150.0).gap(6).children(|ui| {
                section_label(ui, "Recent");
                if filtered.is_empty() {
                    ui.text("Finished sessions will show up here.")
                        .text_sm()
                        .muted();
                } else {
                    ui.scroll().w_fill().fill().gap(6).pr(2).children(|ui| {
                        for rec in &filtered {
                            let is_focus = rec.phase == "focus";
                            let icon = if is_focus {
                                IconName::Timer
                            } else {
                                IconName::Coffee
                            };
                            let dur = format_duration_hm(rec.actual_secs);
                            ui.key(rec.id, |ui| {
                                ui.container(row_style()).children(|ui| {
                                    ui.icon(icon).size(15).text_color(if is_focus {
                                        MINT
                                    } else {
                                        SLATE_TEXT
                                    });
                                    ui.text(phase_label(&rec.phase)).font_medium();
                                    ui.spacer();
                                    ui.text(dur).text_sm().muted().tabular_nums(true);
                                    if rec.completed {
                                        ui.icon(IconName::Check).size(14).text_color(MINT);
                                    }
                                });
                            });
                        }
                    });
                }
            });
        });

    action
}
