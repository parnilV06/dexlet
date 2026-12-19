//! `cpui` dashboard views for all 6 `DashboardTab` sections.

pub mod focus;
pub mod notes;
pub mod reminders;
pub mod settings;
pub mod stats;
pub mod tasks;

use cpui::{Style, Ui};

use crate::theme::{HAIRLINE, SURFACE_ELEVATED};

/// Consistent elevated Aurora card style.
pub fn card_style() -> Style {
    Style::column()
        .w_fill()
        .p(16)
        .gap(12)
        .bg(SURFACE_ELEVATED)
        .border(1, HAIRLINE)
        .rounded(12)
}

/// Consistent section heading with subtle subtitle.
pub fn page_header(ui: &mut Ui<'_>, title: &str, subtitle: &str) {
    ui.column().gap(2).children(|ui| {
        ui.title(title);
        ui.text(subtitle).text_sm().muted();
    });
}
