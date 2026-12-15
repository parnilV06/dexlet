//! Settings & pet customization view (`DashboardTab::Settings`).

use dexlet_core::AppSettings;

use crate::render::{UiAction, UiCanvas};
use crate::theme::{ACCENT, BG_CANVAS, BG_CARD, BORDER_SUBTLE, TEXT_MUTED, TEXT_PRIMARY};

/// Pomodoro duration presets `(focus_mins, short_break_mins, long_break_mins)`.
pub const POMODORO_PRESETS: [(u64, u64, u64, &str); 3] = [
    (25, 5, 15, "25/5/15"),
    (45, 10, 15, "45/10/15"),
    (50, 10, 20, "50/10/20"),
];

/// Snapshot rendered by [`draw_settings`].
pub struct SettingsViewData<'a> {
    pub pet_name_input: &'a str,
    pub pet_name_focused: bool,
    pub settings: &'a AppSettings,
    pub break_nudge_mins: u64,
    pub autostart_enabled: bool,
    pub saved_flash: bool,
}

/// Render the Settings view inside `(x, y, w, h)`.
pub fn draw_settings(
    canvas: &mut UiCanvas<'_>,
    data: &SettingsViewData<'_>,
    x: f32,
    y: f32,
    w: f32,
    _h: f32,
) {
    canvas.draw_text("SETTINGS", x, y + 4.0, 16.0, 2.0, TEXT_PRIMARY);

    if data.saved_flash {
        canvas.draw_text_right("SAVED", x + w, y + 8.0, 8.5, 1.25, ACCENT);
    }

    // 1. Pet Identity card.
    let id_y = y + 38.0;
    canvas.draw_card(x, id_y, w, 84.0, BG_CARD, BORDER_SUBTLE);
    canvas.draw_text(
        "PET NAME (MAX 24)",
        x + 16.0,
        id_y + 14.0,
        8.0,
        1.2,
        TEXT_MUTED,
    );
    canvas.draw_input_box(
        UiAction::SettingsFocusPetName,
        data.pet_name_input,
        "DEX",
        data.pet_name_focused,
        x + 16.0,
        id_y + 34.0,
        w - 132.0,
        34.0,
        BG_CANVAS,
        TEXT_PRIMARY,
        TEXT_MUTED,
        BORDER_SUBTLE,
        ACCENT,
    );
    canvas.draw_button(
        UiAction::SettingsSavePetName,
        "SAVE",
        x + w - 104.0,
        id_y + 34.0,
        88.0,
        34.0,
        ACCENT,
        BG_CANVAS,
        ACCENT,
    );

    // 2. Behavior & Timers card.
    let cfg_y = id_y + 100.0;
    canvas.draw_card(x, cfg_y, w, 286.0, BG_CARD, BORDER_SUBTLE);

    // Row 1: Hide in fullscreen.
    draw_toggle_row(
        canvas,
        "HIDE IN FULLSCREEN",
        UiAction::SettingsToggleFullscreen,
        data.settings.hide_in_fullscreen,
        x,
        cfg_y + 18.0,
        w,
    );

    // Row 2: Idle sleep threshold.
    let r2_y = cfg_y + 72.0;
    canvas.draw_text(
        "IDLE THRESHOLD",
        x + 16.0,
        r2_y + 8.0,
        9.0,
        1.25,
        TEXT_PRIMARY,
    );
    let mut ix = x + w - (4.0 * 56.0 + 3.0 * 6.0 + 16.0);
    for (secs, label) in [(120u64, "2M"), (180, "3M"), (300, "5M"), (600, "10M")] {
        let active = data.settings.idle_threshold_secs == secs;
        canvas.draw_button(
            UiAction::SettingsIdleThreshold(secs),
            label,
            ix,
            r2_y,
            56.0,
            28.0,
            if active { ACCENT } else { BG_CANVAS },
            if active { BG_CANVAS } else { TEXT_PRIMARY },
            if active { ACCENT } else { BORDER_SUBTLE },
        );
        ix += 62.0;
    }

    // Row 3: Pomodoro durations.
    let r3_y = cfg_y + 126.0;
    canvas.draw_text(
        "POMODORO PRESET",
        x + 16.0,
        r3_y + 8.0,
        9.0,
        1.25,
        TEXT_PRIMARY,
    );
    let mut px = x + w - (3.0 * 88.0 + 2.0 * 6.0 + 16.0);
    let current_focus_mins = data.settings.pomodoro_focus_secs / 60;
    for (idx, (focus_m, _, _, label)) in POMODORO_PRESETS.iter().enumerate() {
        let active = current_focus_mins == *focus_m;
        canvas.draw_button(
            UiAction::SettingsPomodoroPreset(idx as u8),
            label,
            px,
            r3_y,
            88.0,
            28.0,
            if active { ACCENT } else { BG_CANVAS },
            if active { BG_CANVAS } else { TEXT_PRIMARY },
            if active { ACCENT } else { BORDER_SUBTLE },
        );
        px += 94.0;
    }

    // Row 4: Break / hydration nudge.
    let r4_y = cfg_y + 180.0;
    canvas.draw_text("BREAK NUDGE", x + 16.0, r4_y + 8.0, 9.0, 1.25, TEXT_PRIMARY);
    let mut bx = x + w - (4.0 * 56.0 + 3.0 * 6.0 + 16.0);
    for (mins, label) in [(0u64, "OFF"), (30, "30M"), (45, "45M"), (60, "60M")] {
        let active = data.break_nudge_mins == mins;
        canvas.draw_button(
            UiAction::SettingsBreakNudge(mins),
            label,
            bx,
            r4_y,
            56.0,
            28.0,
            if active { ACCENT } else { BG_CANVAS },
            if active { BG_CANVAS } else { TEXT_PRIMARY },
            if active { ACCENT } else { BORDER_SUBTLE },
        );
        bx += 62.0;
    }

    // Row 5: Start at Windows login.
    draw_toggle_row(
        canvas,
        "START AT WINDOWS LOGIN",
        UiAction::SettingsToggleAutostart,
        data.autostart_enabled,
        x,
        cfg_y + 234.0,
        w,
    );
}

fn draw_toggle_row(
    canvas: &mut UiCanvas<'_>,
    label: &str,
    action: UiAction,
    enabled: bool,
    x: f32,
    y: f32,
    w: f32,
) {
    canvas.draw_text(label, x + 16.0, y + 8.0, 9.0, 1.25, TEXT_PRIMARY);
    canvas.draw_button(
        action,
        if enabled { "ON" } else { "OFF" },
        x + w - 84.0,
        y,
        68.0,
        28.0,
        if enabled { ACCENT } else { BG_CANVAS },
        if enabled { BG_CANVAS } else { TEXT_MUTED },
        if enabled { ACCENT } else { BORDER_SUBTLE },
    );
}
