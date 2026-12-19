//! Screen Time analytics view (`DashboardTab::ScreenTime`).

use cpui::{IconName, Style, Ui};
use dexlet_core::AppUsageSummary;

use crate::theme::{
    format_duration_hm, format_percentage, percentage_ratio, HAIRLINE, MINT, SURFACE_ELEVATED,
};
use crate::views::card_style;

/// Selected aggregation range in the Screen Time view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StatsRange {
    #[default]
    Today,
    Last7Days,
}

/// Aggregated screen-time snapshot rendered by [`show_stats`].
#[derive(Debug, Clone, Default)]
pub struct StatsData {
    pub range: StatsRange,
    pub total_secs: u64,
    pub coding_secs: u64,
    pub entries: Vec<AppUsageSummary>,
}

/// Render the Screen Time view. Returns `true` if the user changed `range`.
pub fn show_stats(ui: &mut Ui<'_>, range: &mut StatsRange, data: &StatsData) -> bool {
    let mut range_changed = false;

    ui.column().fill().p(24).gap(18).children(|ui| {
        // Header with Today / 7 Days segmented toggle.
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .children(|ui| {
                ui.column().gap(2).children(|ui| {
                    ui.title("Screen Time");
                    ui.text("Local-first activity breakdown (Dexlet windows excluded)")
                        .text_sm()
                        .muted();
                });
                range_changed = ui
                    .segmented(range)
                    .aria_label("Date range")
                    .children(|group| {
                        group.item(StatsRange::Today, "Today");
                        group.item(StatsRange::Last7Days, "7 Days");
                    });
            });

        // 3 balanced KPI cards.
        let top_app = data
            .entries
            .first()
            .map_or("None", |e| e.app_display_name.as_str());
        let total_str = format_duration_hm(data.total_secs);
        let focus_pct = format_percentage(data.coding_secs, data.total_secs);

        ui.row().w_fill().gap(12).children(|ui| {
            kpi_card(ui, "Total Active", &total_str, true);
            kpi_card(ui, "Top App", top_app, false);
            kpi_card(ui, "Coding Share", &focus_pct, true);
        });

        // Scrollable per-app breakdown.
        if data.entries.is_empty() {
            ui.container(card_style().h_fill()).children(|ui| {
                ui.empty("No usage recorded yet")
                    .icon(IconName::Clock)
                    .description(
                        "Keep Dexlet running while you work to track active screen time locally.",
                    );
            });
        } else {
            ui.container(card_style().h_fill()).children(|ui| {
                ui.row()
                    .w_fill()
                    .items_center()
                    .justify_between()
                    .children(|ui| {
                        ui.heading("Top Applications");
                        ui.text(format_args!("{} apps", data.entries.len()))
                            .text_sm()
                            .muted();
                    });

                ui.scroll().fill().gap(14).pr(4).children(|ui| {
                    for entry in &data.entries {
                        let ratio = percentage_ratio(entry.total_secs, data.total_secs);
                        let dur = format_duration_hm(entry.total_secs);
                        let pct = format_percentage(entry.total_secs, data.total_secs);

                        ui.key(&entry.app_exe, |ui| {
                            ui.column().w_fill().gap(6).children(|ui| {
                                ui.row()
                                    .w_fill()
                                    .items_center()
                                    .justify_between()
                                    .gap(12)
                                    .children(|ui| {
                                        ui.text(&entry.app_display_name).font_medium().truncate();
                                        ui.row().gap(10).items_center().children(|ui| {
                                            ui.text(dur).text_sm().tabular_nums(true);
                                            ui.text(pct).text_sm().muted().tabular_nums(true);
                                        });
                                    });
                                ui.progress(ratio);
                            });
                        });
                    }
                });
            });
        }
    });

    range_changed
}

fn kpi_card(ui: &mut Ui<'_>, label: &str, value: &str, accent: bool) {
    let style = Style::column()
        .w_fill()
        .p(16)
        .gap(6)
        .bg(SURFACE_ELEVATED)
        .border(1, HAIRLINE)
        .rounded(12);
    ui.container(style).children(|ui| {
        ui.text(label).text_sm().muted();
        let text = ui
            .text(value)
            .text_size(22)
            .font_bold()
            .truncate()
            .tabular_nums(true);
        if accent {
            text.text_color(MINT);
        }
    });
}
