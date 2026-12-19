//! Settings & pet customization view (`DashboardTab::Settings`).

use cpui::{IconName, Ui};
use dexlet_core::db::MAX_PET_NAME_LEN;
use dexlet_core::AppSettings;

use crate::views::{card_style, page_header};

/// Pomodoro duration presets `(focus_mins, short_break_mins, long_break_mins)`.
pub const POMODORO_PRESETS: [(u64, u64, u64, &str); 3] = [
    (25, 5, 15, "25/5/15"),
    (45, 10, 15, "45/10/15"),
    (50, 10, 20, "50/10/20"),
];

/// Actions emitted from the Settings view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsAction {
    SavePetName,
    ToggleFullscreen(bool),
    SetIdleThreshold(u64),
    SetPomodoroPreset(u8),
    SetBreakNudge(u64),
    ToggleAutostart(bool),
}

/// Render the Settings view.
#[allow(clippy::too_many_arguments)]
pub fn show_settings(
    ui: &mut Ui<'_>,
    pet_name_input: &mut String,
    settings: &AppSettings,
    break_nudge_mins: u64,
    autostart_enabled: bool,
    saved_flash: bool,
) -> Option<SettingsAction> {
    let mut action = None;

    ui.scroll().fill().p(24).gap(18).children(|ui| {
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .children(|ui| {
                page_header(
                    ui,
                    "Settings",
                    "Customize your companion identity, timers, and startup behavior",
                );
                if saved_flash {
                    ui.badge("Saved").primary();
                }
            });

        // 1. Pet Identity card.
        ui.container(card_style()).children(|ui| {
            ui.heading("Pet Identity");
            ui.text("Shown in the companion sidebar (max 24 characters, defaults to Dex).")
                .text_sm()
                .muted();
            ui.row().w_fill().gap(8).items_center().children(|ui| {
                if ui
                    .text_input(pet_name_input)
                    .placeholder("Dex")
                    .max_length(MAX_PET_NAME_LEN)
                    .w_fill()
                    .submitted()
                {
                    action = Some(SettingsAction::SavePetName);
                }
                if ui.button("Save").primary().icon(IconName::Save).clicked() {
                    action = Some(SettingsAction::SavePetName);
                }
            });
        });

        // 2. Behavior & Timers card.
        ui.container(card_style().gap(16)).children(|ui| {
            ui.heading("Behavior & Timers");

            // Hide in fullscreen toggle.
            let mut hide_fs = settings.hide_in_fullscreen;
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.column().gap(2).children(|ui| {
                        ui.text("Hide in fullscreen").font_medium();
                        ui.text("Pause overlay rendering during games and fullscreen video.")
                            .text_sm()
                            .muted();
                    });
                    if ui
                        .switch(&mut hide_fs, "")
                        .aria_label("Hide in fullscreen")
                        .changed()
                    {
                        action = Some(SettingsAction::ToggleFullscreen(hide_fs));
                    }
                });

            // Idle sleep threshold.
            let mut idle_secs = settings.idle_threshold_secs;
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .gap(12)
                .children(|ui| {
                    ui.column().gap(2).children(|ui| {
                        ui.text("Idle sleep threshold").font_medium();
                        ui.text("Pause screen-time tracking after inactivity.")
                            .text_sm()
                            .muted();
                    });
                    let changed = ui
                        .segmented(&mut idle_secs)
                        .small()
                        .aria_label("Idle sleep threshold")
                        .children(|group| {
                            group.item(120u64, "2m");
                            group.item(180u64, "3m");
                            group.item(300u64, "5m");
                            group.item(600u64, "10m");
                        });
                    if changed {
                        action = Some(SettingsAction::SetIdleThreshold(idle_secs));
                    }
                });

            // Pomodoro durations preset.
            let current_focus_mins = settings.pomodoro_focus_secs / 60;
            let mut preset_idx: u8 = POMODORO_PRESETS
                .iter()
                .position(|(f, _, _, _)| *f == current_focus_mins)
                .unwrap_or(0) as u8;
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .gap(12)
                .children(|ui| {
                    ui.column().gap(2).children(|ui| {
                        ui.text("Pomodoro durations").font_medium();
                        ui.text("Focus / Short Break / Long Break (minutes).")
                            .text_sm()
                            .muted();
                    });
                    let changed = ui
                        .segmented(&mut preset_idx)
                        .small()
                        .aria_label("Pomodoro durations")
                        .children(|group| {
                            for (idx, (_, _, _, label)) in POMODORO_PRESETS.iter().enumerate() {
                                group.item(idx as u8, *label);
                            }
                        });
                    if changed {
                        action = Some(SettingsAction::SetPomodoroPreset(preset_idx));
                    }
                });

            // Break / hydration nudge.
            let mut nudge = break_nudge_mins;
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .gap(12)
                .children(|ui| {
                    ui.column().gap(2).children(|ui| {
                        ui.text("Break / hydration nudge").font_medium();
                        ui.text("Remind yourself to stretch during long streaks.")
                            .text_sm()
                            .muted();
                    });
                    let changed = ui
                        .segmented(&mut nudge)
                        .small()
                        .aria_label("Break nudge")
                        .children(|group| {
                            group.item(0u64, "Off");
                            group.item(30u64, "30m");
                            group.item(45u64, "45m");
                            group.item(60u64, "60m");
                        });
                    if changed {
                        action = Some(SettingsAction::SetBreakNudge(nudge));
                    }
                });

            // Windows login autostart toggle.
            let mut auto = autostart_enabled;
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.column().gap(2).children(|ui| {
                        ui.text("Start at Windows login").font_medium();
                        ui.text("Launch Dexlet overlay automatically on sign-in.")
                            .text_sm()
                            .muted();
                    });
                    if ui
                        .switch(&mut auto, "")
                        .aria_label("Start at Windows login")
                        .changed()
                    {
                        action = Some(SettingsAction::ToggleAutostart(auto));
                    }
                });
        });
    });

    action
}
