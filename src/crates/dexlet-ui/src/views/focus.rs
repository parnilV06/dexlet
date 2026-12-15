//! Pomodoro Focus Timer view (`DashboardTab::Pomodoro`).

use dexlet_core::{PomodoroPhase, PomodoroSessionRecord};

use crate::render::{UiAction, UiCanvas};
use crate::theme::{
    format_duration_hm, format_mm_ss, ACCENT, BG_CANVAS, BG_CARD, BORDER_SUBTLE, TEXT_MUTED,
    TEXT_PRIMARY,
};

/// Renderable snapshot of the Pomodoro engine and recent session history.
#[derive(Debug, Clone)]
pub struct FocusData {
    pub phase: PomodoroPhase,
    pub remaining_secs: u64,
    pub is_running: bool,
    pub progress: f32,
    pub completed_blocks: u32,
    pub recent_sessions: Vec<PomodoroSessionRecord>,
}

/// Render the Pomodoro Focus Timer view inside `(x, y, w, h)`.
pub fn draw_focus(canvas: &mut UiCanvas<'_>, data: &FocusData, x: f32, y: f32, w: f32, _h: f32) {
    canvas.draw_text("FOCUS TIMER", x, y + 4.0, 16.0, 2.0, TEXT_PRIMARY);

    let phase_label = match data.phase {
        PomodoroPhase::Idle => "IDLE",
        PomodoroPhase::Focus => "FOCUS",
        PomodoroPhase::ShortBreak => "SHORT BREAK",
        PomodoroPhase::LongBreak => "LONG BREAK",
    };

    // Main timer card.
    let card_y = y + 42.0;
    let card_h = 216.0;
    canvas.draw_card(x, card_y, w, card_h, BG_CARD, BORDER_SUBTLE);

    // Phase badge.
    let badge_w = 128.0;
    let badge_x = x + (w - badge_w) * 0.5;
    let badge_bg = if data.phase == PomodoroPhase::Idle {
        BG_CANVAS
    } else {
        ACCENT
    };
    let badge_fg = if data.phase == PomodoroPhase::Idle {
        TEXT_MUTED
    } else {
        BG_CANVAS
    };
    canvas.fill_rounded_rect(badge_x, card_y + 18.0, badge_w, 24.0, 12.0, badge_bg);
    canvas.draw_text_centered(phase_label, x + w * 0.5, card_y + 25.5, 8.5, 1.3, badge_fg);

    // Large tabular MM:SS countdown.
    let display_secs = if data.phase == PomodoroPhase::Idle {
        25 * 60
    } else {
        data.remaining_secs
    };
    let clock = format_mm_ss(display_secs);
    canvas.draw_text_centered(&clock, x + w * 0.5, card_y + 62.0, 38.0, 4.0, TEXT_PRIMARY);

    // Progress bar + completed blocks counter.
    canvas.draw_progress_bar(
        x + 48.0,
        card_y + 122.0,
        w - 96.0,
        10.0,
        data.progress,
        BG_CANVAS,
        ACCENT,
    );

    let blocks_label = format!("BLOCKS: {} / 4", data.completed_blocks % 4);
    canvas.draw_text_centered(
        &blocks_label,
        x + w * 0.5,
        card_y + 140.0,
        8.0,
        1.2,
        TEXT_MUTED,
    );

    // Action buttons.
    let btn_y = card_y + 164.0;
    let btn_h = 34.0;
    let btn_gap = 12.0;
    let total_w = 132.0 + 108.0 + 88.0 + 88.0 + btn_gap * 3.0;
    let mut bx = x + (w - total_w) * 0.5;

    canvas.draw_button(
        UiAction::FocusStart,
        "START FOCUS",
        bx,
        btn_y,
        132.0,
        btn_h,
        ACCENT,
        BG_CANVAS,
        ACCENT,
    );
    bx += 132.0 + btn_gap;

    let pause_label = if data.is_running { "PAUSE" } else { "RESUME" };
    canvas.draw_button(
        UiAction::FocusPauseResume,
        pause_label,
        bx,
        btn_y,
        108.0,
        btn_h,
        BG_CANVAS,
        TEXT_PRIMARY,
        BORDER_SUBTLE,
    );
    bx += 108.0 + btn_gap;

    canvas.draw_button(
        UiAction::FocusSkip,
        "SKIP",
        bx,
        btn_y,
        88.0,
        btn_h,
        BG_CANVAS,
        TEXT_PRIMARY,
        BORDER_SUBTLE,
    );
    bx += 88.0 + btn_gap;

    canvas.draw_button(
        UiAction::FocusReset,
        "RESET",
        bx,
        btn_y,
        88.0,
        btn_h,
        BG_CANVAS,
        TEXT_MUTED,
        BORDER_SUBTLE,
    );

    // Recent sessions log.
    let hist_y = card_y + card_h + 24.0;
    canvas.draw_text("RECENT SESSIONS", x, hist_y, 9.5, 1.35, TEXT_MUTED);

    let panel_y = hist_y + 20.0;
    if data.recent_sessions.is_empty() {
        canvas.draw_card(x, panel_y, w, 90.0, BG_CARD, BORDER_SUBTLE);
        canvas.draw_text_centered(
            "NO FOCUS SESSIONS YET",
            x + w * 0.5,
            panel_y + 38.0,
            9.5,
            1.35,
            TEXT_MUTED,
        );
        return;
    }

    let max_rows = data.recent_sessions.len().min(6);
    let row_h = 28.0;
    let panel_h = max_rows as f32 * row_h + 18.0;
    canvas.draw_card(x, panel_y, w, panel_h, BG_CARD, BORDER_SUBTLE);

    for (i, rec) in data.recent_sessions.iter().take(max_rows).enumerate() {
        let ry = panel_y + 12.0 + i as f32 * row_h;
        let phase = match rec.phase.as_str() {
            "focus" => "FOCUS",
            "short_break" => "SHORT BREAK",
            "long_break" => "LONG BREAK",
            other => other,
        };
        let status = if rec.completed { "DONE" } else { "STOPPED" };
        let dur = format_duration_hm(rec.actual_secs);

        canvas.draw_text(phase, x + 16.0, ry, 8.5, 1.2, TEXT_PRIMARY);
        let meta = format!("{dur}   {status}");
        canvas.draw_text_right(
            &meta,
            x + w - 16.0,
            ry,
            8.0,
            1.15,
            if rec.completed { ACCENT } else { TEXT_MUTED },
        );
    }
}
