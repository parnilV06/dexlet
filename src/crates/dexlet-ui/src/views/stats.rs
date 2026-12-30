//! Stats view: compact daily snapshot with ring gauge and slim app bars.

use cpui::{IconName, Ui};
use dexlet_core::AppUsageSummary;

use crate::theme::{
    format_duration_hm, format_percentage, percentage_ratio, MINT, MUTED_SLATE, SLATE_TEXT,
};
use crate::views::{ring_gauge, section_label, slim_bar, CONTENT_HEIGHT};

/// Selected aggregation range in the Stats view.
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

/// Render the Stats view. Returns `true` if the user changed `range`.
pub fn show_stats(ui: &mut Ui<'_>, range: &mut StatsRange, data: &StatsData) -> bool {
    let mut range_changed = false;

    ui.column()
        .w_fill()
        .h(CONTENT_HEIGHT)
        .gap(10)
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    section_label(ui, "Overview");
                    range_changed = ui
                        .segmented(range)
                        .small()
                        .aria_label("Date range")
                        .children(|group| {
                            group.item(StatsRange::Today, "Today");
                            group.item(StatsRange::Last7Days, "7 days");
                        });
                });

            // Snapshot: coding share ring + two quiet numeric tiles.
            ui.row().w_fill().gap(14).items_center().children(|ui| {
                let share =
                    (percentage_ratio(data.coding_secs, data.total_secs) as f32).clamp(0.0, 1.0);
                let share_label = format_percentage(data.coding_secs, data.total_secs);
                ring_gauge(ui, 96.0, 7.5, share, &share_label, Some("Coding"));

                ui.column().w_fill().gap(10).children(|ui| {
                    stat_tile(
                        ui,
                        "Total active",
                        &format_duration_hm(data.total_secs),
                        MINT,
                    );
                    let top_app = data
                        .entries
                        .first()
                        .map_or("None yet", |e| e.app_display_name.as_str());
                    stat_tile(ui, "Top app", top_app, crate::theme::MIST);
                });
            });

            // Ranked app list with slim rounded percentage bars.
            if data.entries.is_empty() {
                ui.column()
                    .w_fill()
                    .fill()
                    .gap(6)
                    .items_center()
                    .justify_center()
                    .children(|ui| {
                        ui.icon(IconName::Clock).size(26).text_color(MUTED_SLATE);
                        ui.text("No activity recorded yet").muted();
                        ui.text("Dexlet tracks while you work, privately.")
                            .text_sm()
                            .muted();
                    });
            } else {
                section_label(ui, "Top apps");
                ui.scroll().w_fill().fill().gap(10).pr(4).children(|ui| {
                    for entry in &data.entries {
                        let ratio = percentage_ratio(entry.total_secs, data.total_secs) as f32;
                        let dur = format_duration_hm(entry.total_secs);
                        let pct = format_percentage(entry.total_secs, data.total_secs);

                        ui.key(&entry.app_exe, |ui| {
                            ui.column().w_fill().gap(5).children(|ui| {
                                ui.row()
                                    .w_fill()
                                    .items_center()
                                    .justify_between()
                                    .gap(10)
                                    .children(|ui| {
                                        ui.text(&entry.app_display_name)
                                            .font_medium()
                                            .truncate()
                                            .w_fill();
                                        ui.text(dur).text_sm().tabular_nums(true);
                                        ui.text(pct)
                                            .text_sm()
                                            .text_color(SLATE_TEXT)
                                            .tabular_nums(true);
                                    });
                                slim_bar(ui, ratio);
                            });
                        });
                    }
                });
            }
        });

    range_changed
}

fn stat_tile(ui: &mut Ui<'_>, label: &str, value: &str, value_color: cpui::Color) {
    ui.container(
        cpui::Style::column()
            .w_fill()
            .px(12)
            .py(9)
            .gap(3)
            .rounded(12)
            .bg(crate::theme::ROW_TINT),
    )
    .children(|ui| {
        ui.text(label).text_sm().text_color(SLATE_TEXT);
        ui.text(value)
            .text_size(15)
            .font_semibold()
            .truncate()
            .text_color(value_color)
            .tabular_nums(true);
    });
}
