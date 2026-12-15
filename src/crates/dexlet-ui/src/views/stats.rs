//! Screen Time analytics view (`DashboardTab::ScreenTime`).

use dexlet_core::AppUsageSummary;

use crate::render::{UiAction, UiCanvas};
use crate::theme::{
    format_duration_hm, format_percentage, percentage_ratio, ACCENT, BG_CANVAS, BG_CARD,
    BORDER_SUBTLE, TEXT_MUTED, TEXT_PRIMARY,
};

/// Date window selected in the Screen Time view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StatsRange {
    #[default]
    Today,
    Last7Days,
}

/// Snapshot of aggregated screen-time data rendered by [`draw_stats`].
#[derive(Debug, Clone, Default)]
pub struct StatsData {
    pub range: StatsRange,
    pub total_secs: u64,
    pub coding_secs: u64,
    pub entries: Vec<AppUsageSummary>,
}

/// Render the Screen Time analytics view inside `(x, y, w, h)`.
pub fn draw_stats(canvas: &mut UiCanvas<'_>, data: &StatsData, x: f32, y: f32, w: f32, _h: f32) {
    // Header + range toggle.
    canvas.draw_text("SCREEN TIME", x, y + 4.0, 16.0, 2.0, TEXT_PRIMARY);

    let today_active = data.range == StatsRange::Today;
    canvas.draw_button(
        UiAction::StatsToday,
        "TODAY",
        x + w - 188.0,
        y,
        88.0,
        28.0,
        if today_active { ACCENT } else { BG_CARD },
        if today_active {
            BG_CANVAS
        } else {
            TEXT_PRIMARY
        },
        if today_active { ACCENT } else { BORDER_SUBTLE },
    );
    canvas.draw_button(
        UiAction::StatsSevenDays,
        "7 DAYS",
        x + w - 92.0,
        y,
        92.0,
        28.0,
        if !today_active { ACCENT } else { BG_CARD },
        if !today_active {
            BG_CANVAS
        } else {
            TEXT_PRIMARY
        },
        if !today_active { ACCENT } else { BORDER_SUBTLE },
    );

    // Three summary cards.
    let gap = 14.0;
    let card_w = (w - gap * 2.0) / 3.0;
    let card_y = y + 44.0;
    let card_h = 84.0;

    let top_app = data
        .entries
        .first()
        .map_or("NONE", |e| e.app_display_name.as_str());
    let top_app_short = truncate_chars(top_app, 14);
    let total_str = format_duration_hm(data.total_secs);
    let focus_pct = format_percentage(data.coding_secs, data.total_secs);

    let cards = [
        ("TOTAL ACTIVE", total_str.as_str(), ACCENT),
        ("TOP APP", top_app_short.as_str(), TEXT_PRIMARY),
        ("CODING SHARE", focus_pct.as_str(), ACCENT),
    ];

    for (i, (label, value, val_color)) in cards.iter().enumerate() {
        let cx = x + i as f32 * (card_w + gap);
        canvas.draw_card(cx, card_y, card_w, card_h, BG_CARD, BORDER_SUBTLE);
        canvas.draw_text(label, cx + 16.0, card_y + 18.0, 8.0, 1.2, TEXT_MUTED);
        canvas.draw_text(value, cx + 16.0, card_y + 42.0, 14.5, 1.9, *val_color);
    }

    // Per-app ranked breakdown card.
    let list_y = card_y + card_h + 20.0;
    canvas.draw_text("TOP APPLICATIONS", x, list_y, 9.5, 1.35, TEXT_MUTED);

    let panel_y = list_y + 20.0;
    if data.entries.is_empty() {
        canvas.draw_card(x, panel_y, w, 120.0, BG_CARD, BORDER_SUBTLE);
        canvas.draw_text_centered(
            "NO USAGE RECORDED YET",
            x + w * 0.5,
            panel_y + 40.0,
            11.0,
            1.5,
            TEXT_PRIMARY,
        );
        canvas.draw_text_centered(
            "KEEP DEXLET RUNNING TO TRACK SCREEN TIME LOCALLY",
            x + w * 0.5,
            panel_y + 68.0,
            8.0,
            1.2,
            TEXT_MUTED,
        );
        return;
    }

    let max_rows = data.entries.len().min(7);
    let row_h = 46.0;
    let panel_h = max_rows as f32 * row_h + 20.0;
    canvas.draw_card(x, panel_y, w, panel_h, BG_CARD, BORDER_SUBTLE);

    for (i, entry) in data.entries.iter().take(max_rows).enumerate() {
        let ry = panel_y + 14.0 + i as f32 * row_h;
        let name = truncate_chars(&entry.app_display_name, 26);
        let dur = format_duration_hm(entry.total_secs);
        let pct = format_percentage(entry.total_secs, data.total_secs);
        let ratio = percentage_ratio(entry.total_secs, data.total_secs);

        canvas.draw_text(&name, x + 18.0, ry, 9.0, 1.3, TEXT_PRIMARY);
        let right_label = format!("{dur}  {pct}");
        canvas.draw_text_right(&right_label, x + w - 18.0, ry, 8.5, 1.25, TEXT_MUTED);
        canvas.draw_progress_bar(x + 18.0, ry + 18.0, w - 36.0, 7.0, ratio, BG_CANVAS, ACCENT);
    }
}

fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_owned()
    } else {
        let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
        out.push('.');
        out
    }
}
