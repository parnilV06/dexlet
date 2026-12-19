//! Pomodoro Focus Timer view (`DashboardTab::Pomodoro`).

use cpui::{IconName, Style, Ui};
use dexlet_core::{PomodoroPhase, PomodoroSessionRecord};

use crate::theme::{filter_recent_sessions, format_duration_hm, format_mm_ss, MINT, SLATE};
use crate::views::{card_style, page_header};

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

/// Render the Focus Timer view, returning any button action clicked this frame.
pub fn show_focus(ui: &mut Ui<'_>, data: &FocusData) -> Option<FocusAction> {
    let mut action = None;

    ui.column().fill().p(24).gap(18).children(|ui| {
        page_header(
            ui,
            "Focus Timer",
            "Synced live with Dexlet's headphones mood and local history",
        );

        // Centered timer card.
        ui.container(card_style().p(24).gap(16).items_center()).children(|ui| {
            let (phase_label, is_active) = match data.phase {
                PomodoroPhase::Idle => ("Idle", false),
                PomodoroPhase::Focus => ("Focus", true),
                PomodoroPhase::ShortBreak => ("Short Break", true),
                PomodoroPhase::LongBreak => ("Long Break", true),
            };
            if is_active {
                ui.badge(phase_label).primary();
            } else {
                ui.badge(phase_label);
            }

            let display_secs = if data.phase == PomodoroPhase::Idle {
                data.default_focus_secs
            } else {
                data.remaining_secs
            };
            ui.text(format_mm_ss(display_secs))
                .text_size(52)
                .font_bold()
                .tabular_nums(true);

            ui.container(Style::column().w_fill().max_w(420).gap(8).items_center()).children(|ui| {
                ui.progress(data.progress);
                ui.text(format_args!(
                    "Focus block {} / 4 toward Long Break",
                    data.completed_blocks % 4
                ))
                .text_sm()
                .muted()
                .tabular_nums(true);
            });

            // Context-aware primary CTA: NEVER show Start Focus and Pause side-by-side.
            let is_idle = data.phase == PomodoroPhase::Idle;
            ui.row().gap(10).items_center().children(|ui| {
                if is_idle {
                    if ui.button("Start Focus").primary().icon(IconName::Play).clicked() {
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
                    .outline()
                    .icon(IconName::SkipForward)
                    .disabled(is_idle)
                    .clicked()
                {
                    action = Some(FocusAction::Skip);
                }
                if ui
                    .button("Reset")
                    .ghost()
                    .icon(IconName::RotateCcw)
                    .disabled(is_idle)
                    .clicked()
                {
                    action = Some(FocusAction::Reset);
                }
            });
        });

        // Filtered Recent Sessions card (hides aborted runs < 10s).
        let filtered = filter_recent_sessions(&data.recent_sessions);
        ui.container(card_style().h_fill()).children(|ui| {
            ui.heading("Recent Sessions");
            if filtered.is_empty() {
                ui.empty("No completed sessions yet")
                    .icon(IconName::Timer)
                    .description("Completed focus blocks and breaks appear here. Brief aborted runs under 10s are hidden.");
            } else {
                ui.scroll().fill().gap(8).pr(4).children(|ui| {
                    for rec in &filtered {
                        let phase_name = match rec.phase.as_str() {
                            "focus" => "Focus",
                            "short_break" => "Short Break",
                            "long_break" => "Long Break",
                            other => other,
                        };
                        let dur = format_duration_hm(rec.actual_secs);

                        ui.key(rec.id, |ui| {
                            let row_style = Style::row()
                                .w_fill()
                                .px(12)
                                .py(10)
                                .items_center()
                                .justify_between()
                                .bg(SLATE)
                                .rounded(8);
                            ui.container(row_style).children(|ui| {
                                ui.row().gap(8).items_center().children(|ui| {
                                    ui.icon(IconName::Clock).size(15).text_color(MINT);
                                    ui.text(phase_name).font_medium();
                                });
                                ui.row().gap(10).items_center().children(|ui| {
                                    ui.text(dur).text_sm().muted().tabular_nums(true);
                                    if rec.completed {
                                        ui.badge("Done").primary();
                                    } else {
                                        ui.badge("Stopped");
                                    }
                                });
                            });
                        });
                    }
                });
            }
        });
    });

    action
}
