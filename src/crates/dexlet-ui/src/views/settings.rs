//! Settings view: compact, scrollable, zero-clip preference rows.

use cpui::{IconName, Ui};
use dexlet_core::db::MAX_PET_NAME_LEN;
use dexlet_core::AppSettings;

use crate::spring::MotionStyle;
use crate::theme::SLATE_TEXT;
use crate::views::{section_label, CONTENT_HEIGHT};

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
    SetMotionStyle(MotionStyle),
    ToggleAutostart(bool),
}

/// Render the Settings view.
#[allow(clippy::too_many_arguments)]
pub fn show_settings(
    ui: &mut Ui<'_>,
    pet_name_input: &mut String,
    settings: &AppSettings,
    break_nudge_mins: u64,
    motion_style: MotionStyle,
    autostart_enabled: bool,
    saved_flash: bool,
) -> Option<SettingsAction> {
    let mut action = None;

    ui.scroll()
        .w_fill()
        .h(CONTENT_HEIGHT)
        .gap(12)
        .pr(4)
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    section_label(ui, "Companion");
                    if saved_flash {
                        ui.row().gap(4).items_center().children(|ui| {
                            ui.icon(IconName::Check)
                                .size(12)
                                .text_color(crate::theme::MINT);
                            ui.text("Saved").text_sm().text_color(crate::theme::MINT);
                        });
                    }
                });

            // Pet name.
            ui.row().w_fill().gap(6).items_center().children(|ui| {
                if ui
                    .text_input(pet_name_input)
                    .placeholder("Dex")
                    .max_length(MAX_PET_NAME_LEN)
                    .w_fill()
                    .submitted()
                {
                    action = Some(SettingsAction::SavePetName);
                }
                if ui
                    .button("Save name")
                    .primary()
                    .icon_only()
                    .icon(IconName::Save)
                    .tooltip("Save name")
                    .clicked()
                {
                    action = Some(SettingsAction::SavePetName);
                }
            });

            // Hide in fullscreen.
            let mut hide_fs = settings.hide_in_fullscreen;
            switch_row(
                ui,
                "Hide in fullscreen",
                "Step aside for games and videos",
                |ui| {
                    if ui
                        .switch(&mut hide_fs, "")
                        .aria_label("Hide in fullscreen")
                        .changed()
                    {
                        action = Some(SettingsAction::ToggleFullscreen(hide_fs));
                    }
                },
            );

            // Idle threshold.
            let mut idle_secs = settings.idle_threshold_secs;
            ui.column().w_fill().gap(4).children(|ui| {
                ui.text("Go quiet after").font_medium();
                let changed = ui
                    .segmented(&mut idle_secs)
                    .small()
                    .w_fill()
                    .aria_label("Idle threshold")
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

            // Pomodoro durations.
            let current_focus_mins = settings.pomodoro_focus_secs / 60;
            let mut preset_idx: u8 = POMODORO_PRESETS
                .iter()
                .position(|(f, _, _, _)| *f == current_focus_mins)
                .unwrap_or(0) as u8;
            ui.column().w_fill().gap(4).children(|ui| {
                ui.text("Focus rhythm").font_medium();
                let changed = ui
                    .segmented(&mut preset_idx)
                    .small()
                    .w_fill()
                    .aria_label("Focus rhythm")
                    .children(|group| {
                        for (idx, (_, _, _, label)) in POMODORO_PRESETS.iter().enumerate() {
                            group.item(idx as u8, *label);
                        }
                    });
                if changed {
                    action = Some(SettingsAction::SetPomodoroPreset(preset_idx));
                }
            });

            // Break nudge.
            let mut nudge = break_nudge_mins;
            ui.column().w_fill().gap(4).children(|ui| {
                ui.text("Stretch break").font_medium();
                let changed = ui
                    .segmented(&mut nudge)
                    .small()
                    .w_fill()
                    .aria_label("Stretch break")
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

            // Motion style.
            let mut motion = motion_style;
            ui.column().w_fill().gap(4).children(|ui| {
                ui.text("Motion").font_medium();
                let changed = ui
                    .segmented(&mut motion)
                    .small()
                    .w_fill()
                    .aria_label("Motion style")
                    .children(|group| {
                        group.item(MotionStyle::Spring, "Spring");
                        group.item(MotionStyle::Calm, "Calm");
                    });
                if changed {
                    action = Some(SettingsAction::SetMotionStyle(motion));
                }
            });

            // Autostart.
            let mut auto = autostart_enabled;
            switch_row(ui, "Start with Windows", "Open quietly at sign-in", |ui| {
                if ui
                    .switch(&mut auto, "")
                    .aria_label("Start with Windows")
                    .changed()
                {
                    action = Some(SettingsAction::ToggleAutostart(auto));
                }
            });
        });

    action
}

fn switch_row(ui: &mut Ui<'_>, title: &str, subtitle: &str, switch: impl FnOnce(&mut Ui<'_>)) {
    ui.row()
        .w_fill()
        .items_center()
        .justify_between()
        .gap(10)
        .children(|ui| {
            ui.column().w_fill().gap(1).children(|ui| {
                ui.text(title).font_medium();
                ui.text(subtitle).text_sm().text_color(SLATE_TEXT);
            });
            switch(ui);
        });
}
