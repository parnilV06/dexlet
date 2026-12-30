//! Settings view: clean, grouped, scrollable preference rows with zero clipping.

use cpui::{IconName, Ui};
use dexlet_core::db::MAX_PET_NAME_LEN;
use dexlet_core::{AppSettings, PetPersonality, PreviewKind, ToggleHotkey, ROAM_INTERVAL_PRESETS};

use crate::spring::MotionStyle;
use crate::theme::{DANGER, MINT, SLATE_TEXT};
use crate::views::{section_label, CONTENT_HEIGHT};

/// Pomodoro duration presets `(focus_mins, short_break_mins, long_break_mins)`.
pub const POMODORO_PRESETS: [(u64, u64, u64, &str); 3] = [
    (25, 5, 15, "25/5/15"),
    (45, 10, 15, "45/10/15"),
    (50, 10, 20, "50/10/20"),
];

/// Volume presets for procedural micro-sounds.
pub const SOUND_VOLUME_PRESETS: [u8; 4] = [25, 50, 75, 100];

/// Actions emitted from the Settings view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsAction {
    SavePetName,
    SetPersonality(PetPersonality),
    ToggleSound(bool),
    SetSoundVolume(u8),
    TestSound,
    ToggleFullscreen(bool),
    SetIdleThreshold(u64),
    SetPomodoroPreset(u8),
    SetBreakNudge(u64),
    SetMotionStyle(MotionStyle),
    ToggleAutostart(bool),
    SetToggleHotkey(ToggleHotkey),
    ToggleIdleRoam(bool),
    SetRoamInterval(u32),
    TriggerPreview(PreviewKind),
}

/// Render the grouped, scrollable Settings view.
#[allow(clippy::too_many_arguments)]
pub fn show_settings(
    ui: &mut Ui<'_>,
    pet_name_input: &mut String,
    settings: &AppSettings,
    break_nudge_mins: u64,
    motion_style: MotionStyle,
    autostart_enabled: bool,
    toggle_hotkey: ToggleHotkey,
    hotkey_registered: Option<bool>,
    saved_flash: bool,
) -> Option<SettingsAction> {
    let mut action = None;
    let calm = motion_style == MotionStyle::Calm;

    ui.scroll()
        .w_fill()
        .h(CONTENT_HEIGHT)
        .gap(12)
        .pr(4)
        .children(|ui| {
            // ── Companion ──────────────────────────────────────────────────
            ui.column().w_fill().gap(8).children(|ui| {
                section_label(ui, "Companion");

                ui.row().w_fill().gap(6).items_center().children(|ui| {
                    if ui
                        .text_input(pet_name_input)
                        .placeholder("Dex")
                        .max_length(MAX_PET_NAME_LEN)
                        .aria_label("Pet name")
                        .w_fill()
                        .submitted()
                    {
                        action = Some(SettingsAction::SavePetName);
                    }
                    let saved_button = ui
                        .button(if saved_flash {
                            "Name saved"
                        } else {
                            "Save name"
                        })
                        .primary()
                        .icon_only()
                        .icon(if saved_flash {
                            IconName::Check
                        } else {
                            IconName::Save
                        })
                        .tooltip(if saved_flash { "Saved" } else { "Save name" });
                    if saved_button.clicked() {
                        action = Some(SettingsAction::SavePetName);
                    }
                });

                let mut personality = settings.pet_personality;
                ui.column().w_fill().gap(3).children(|ui| {
                    ui.text("Personality").font_medium();
                    let changed = ui
                        .segmented(&mut personality)
                        .small()
                        .w_fill()
                        .aria_label("Personality")
                        .children(|group| {
                            for p in PetPersonality::ALL {
                                group.item(p, p.label());
                            }
                        });
                    if changed {
                        action = Some(SettingsAction::SetPersonality(personality));
                    }
                    ui.text(settings.pet_personality.summary())
                        .text_sm()
                        .text_color(SLATE_TEXT);
                });
            });

            // ── Sound ──────────────────────────────────────────────────────
            ui.column().w_fill().gap(8).children(|ui| {
                section_label(ui, "Sound");

                let mut sound_on = settings.sound_enabled;
                switch_row(
                    ui,
                    "Micro-sounds",
                    Some("Subtle chimes for tasks, notes, and reminders"),
                    |ui| {
                        if ui
                            .switch(&mut sound_on, "")
                            .aria_label("Micro-sounds")
                            .changed()
                        {
                            action = Some(SettingsAction::ToggleSound(sound_on));
                        }
                    },
                );

                let mut vol = nearest_volume_preset(settings.sound_volume);
                if settings.sound_enabled {
                    ui.row().w_fill().gap(6).items_center().children(|ui| {
                        ui.column().w_fill().gap(2).children(|ui| {
                            let changed = ui
                                .segmented(&mut vol)
                                .small()
                                .w_fill()
                                .aria_label("Sound volume")
                                .children(|group| {
                                    for p in SOUND_VOLUME_PRESETS {
                                        group.item(p, format!("{p}%"));
                                    }
                                });
                            if changed {
                                action = Some(SettingsAction::SetSoundVolume(vol));
                            }
                        });
                        if ui
                            .button("Test sound")
                            .ghost()
                            .small()
                            .icon_only()
                            .icon(IconName::Bell)
                            .tooltip("Play chime")
                            .clicked()
                        {
                            action = Some(SettingsAction::TestSound);
                        }
                    });
                } else {
                    ui.text("Muted — turn on Micro-sounds to adjust volume")
                        .text_sm()
                        .text_color(SLATE_TEXT);
                }
            });

            // ── Motion & Tricks ────────────────────────────────────────────
            ui.column().w_fill().gap(8).children(|ui| {
                section_label(ui, "Motion & Tricks");

                let mut motion = motion_style;
                ui.column().w_fill().gap(3).children(|ui| {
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

                let mut roam = settings.idle_roam_enabled && !calm;
                switch_row(
                    ui,
                    "Idle roaming",
                    Some(if calm {
                        "Paused in Calm mode"
                    } else {
                        "Occasional Glide, Peek-a-Boo, and Sky Loop"
                    }),
                    |ui| {
                        if ui
                            .switch(&mut roam, "")
                            .aria_label("Idle roaming")
                            .disabled(calm)
                            .changed()
                        {
                            action = Some(SettingsAction::ToggleIdleRoam(roam));
                        }
                    },
                );

                let cadence_disabled = calm || !settings.idle_roam_enabled;
                let mut cadence = settings.roam_interval_mins;
                ui.column().w_fill().gap(3).children(|ui| {
                    ui.text("Glide / trick cadence").font_medium();
                    if cadence_disabled {
                        ui.text(if calm {
                            "Paused in Calm mode"
                        } else {
                            "Turn on Idle roaming to adjust cadence"
                        })
                        .text_sm()
                        .text_color(SLATE_TEXT);
                    } else {
                        let changed = ui
                            .segmented(&mut cadence)
                            .small()
                            .w_fill()
                            .aria_label("Glide / trick cadence")
                            .children(|group| {
                                for m in ROAM_INTERVAL_PRESETS {
                                    group.item(m, format!("{m}m"));
                                }
                            });
                        if changed {
                            action = Some(SettingsAction::SetRoamInterval(cadence));
                        }
                    }
                });
            });

            // ── Behavior & Timers ──────────────────────────────────────────
            ui.column().w_fill().gap(8).children(|ui| {
                section_label(ui, "Behavior & Timers");

                let mut hide_fs = settings.hide_in_fullscreen;
                switch_row(
                    ui,
                    "Hide in fullscreen",
                    Some("Step aside for games and videos"),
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

                let mut idle_secs = settings.idle_threshold_secs;
                ui.column().w_fill().gap(3).children(|ui| {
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

                let current_focus_mins = settings.pomodoro_focus_secs / 60;
                let mut preset_idx: u8 = POMODORO_PRESETS
                    .iter()
                    .position(|(f, _, _, _)| *f == current_focus_mins)
                    .unwrap_or(0) as u8;
                ui.column().w_fill().gap(3).children(|ui| {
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

                let mut nudge = break_nudge_mins;
                ui.column().w_fill().gap(3).children(|ui| {
                    ui.text("Stretch break nudge").font_medium();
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
                    ui.text("Paused automatically when a Break reminder is on")
                        .text_sm()
                        .text_color(SLATE_TEXT);
                });

                ui.column().w_fill().gap(3).children(|ui| {
                    ui.text("Show / hide shortcut").font_medium();
                    ui.flow().w_fill().gap(6).items_center().children(|ui| {
                        for preset in ToggleHotkey::ALL {
                            let active = preset == toggle_hotkey;
                            let button = ui.button(preset.label()).small();
                            let button = if active {
                                button.outline()
                            } else {
                                button.ghost()
                            };
                            if button.clicked() && !active {
                                action = Some(SettingsAction::SetToggleHotkey(preset));
                            }
                        }
                    });
                    if !toggle_hotkey.is_off() && hotkey_registered == Some(false) {
                        ui.text(format!(
                            "{} is already used by another app.",
                            toggle_hotkey.label()
                        ))
                        .text_sm()
                        .text_color(DANGER);
                    }
                });

                let is_msix = crate::autostart::is_packaged_msix();
                let mut auto = autostart_enabled;
                switch_row(
                    ui,
                    "Start with Windows",
                    is_msix.then_some("Managed in Windows Settings › Apps › Startup"),
                    |ui| {
                        if !is_msix
                            && ui
                                .switch(&mut auto, "")
                                .aria_label("Start with Windows")
                                .changed()
                        {
                            action = Some(SettingsAction::ToggleAutostart(auto));
                        }
                    },
                );
            });

            // ── Preview ────────────────────────────────────────────────────
            ui.column().w_fill().gap(6).children(|ui| {
                section_label(ui, "Preview");
                ui.flow().w_fill().gap(6).items_center().children(|ui| {
                    for (label, preview, tip) in [
                        ("Water", PreviewKind::Water, "Preview water reminder"),
                        ("Break", PreviewKind::Break, "Preview break reminder"),
                        ("Glide", PreviewKind::Glide, "Preview desktop glide"),
                        ("Peek", PreviewKind::Peek, "Preview peek-a-boo dip"),
                        ("Loop", PreviewKind::Loop, "Preview sky loop"),
                    ] {
                        if ui.button(label).ghost().small().tooltip(tip).clicked() {
                            action = Some(SettingsAction::TriggerPreview(preview));
                        }
                    }
                });
            });

            if saved_flash {
                ui.row().w_fill().gap(4).items_center().children(|ui| {
                    ui.icon(IconName::Check).size(12).text_color(MINT);
                    ui.text("Saved").text_sm().text_color(MINT);
                });
            }
        });

    action
}

fn nearest_volume_preset(volume: u8) -> u8 {
    SOUND_VOLUME_PRESETS
        .iter()
        .copied()
        .min_by_key(|p| i32::from(*p).abs_diff(i32::from(volume)))
        .unwrap_or(50)
}

fn switch_row(
    ui: &mut Ui<'_>,
    title: &str,
    subtitle: Option<&str>,
    switch: impl FnOnce(&mut Ui<'_>),
) {
    ui.row()
        .w_fill()
        .items_center()
        .justify_between()
        .gap(10)
        .children(|ui| {
            ui.column().w_fill().gap(1).children(|ui| {
                ui.text(title).font_medium();
                if let Some(sub) = subtitle {
                    ui.text(sub).text_sm().text_color(SLATE_TEXT);
                }
            });
            switch(ui);
        });
}
