//! Auto-saving scratchpad notes view (`DashboardTab::Notepad`).

use dexlet_core::Note;

use crate::render::{HitRect, UiAction, UiCanvas};
use crate::theme::{ACCENT, BG_CANVAS, BG_CARD, BORDER_SUBTLE, TEXT_MUTED, TEXT_PRIMARY};

/// Snapshot rendered by [`draw_notes`].
pub struct NotesViewData<'a> {
    pub notes: &'a [Note],
    pub active_note_id: i64,
    pub title_text: &'a str,
    pub title_focused: bool,
    pub body_text: &'a str,
    pub body_focused: bool,
    pub dirty: bool,
}

/// Render the Quick Scratchpad Notes view inside `(x, y, w, h)`.
pub fn draw_notes(
    canvas: &mut UiCanvas<'_>,
    data: &NotesViewData<'_>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
) {
    canvas.draw_text("NOTES", x, y + 4.0, 16.0, 2.0, TEXT_PRIMARY);

    let status_label = if data.dirty { "SAVING..." } else { "SAVED" };
    canvas.draw_text_right(
        status_label,
        x + w,
        y + 8.0,
        8.0,
        1.2,
        if data.dirty { TEXT_MUTED } else { ACCENT },
    );

    // Note selector tabs row.
    let tabs_y = y + 38.0;
    let mut tx = x;
    canvas.draw_button(
        UiAction::NoteNew,
        "+ NEW",
        tx,
        tabs_y,
        74.0,
        28.0,
        ACCENT,
        BG_CANVAS,
        ACCENT,
    );
    tx += 82.0;

    let max_tabs_x = x + w - 74.0;
    for note in data.notes {
        let short: String = note.title.chars().take(10).collect();
        let tw = (short.chars().count() as f32 * 7.8 + 24.0).clamp(64.0, 128.0);
        if tx + tw > max_tabs_x {
            break;
        }
        let active = note.id == data.active_note_id;
        canvas.draw_button(
            UiAction::NoteSelect(note.id),
            &short,
            tx,
            tabs_y,
            tw,
            28.0,
            if active { ACCENT } else { BG_CARD },
            if active { BG_CANVAS } else { TEXT_PRIMARY },
            if active { ACCENT } else { BORDER_SUBTLE },
        );
        tx += tw + 6.0;
    }

    if data.notes.len() > 1 {
        canvas.draw_button(
            UiAction::NoteDelete,
            "DEL",
            x + w - 58.0,
            tabs_y,
            58.0,
            28.0,
            BG_CARD,
            TEXT_MUTED,
            BORDER_SUBTLE,
        );
    }

    // Editable title input.
    let title_y = tabs_y + 40.0;
    canvas.draw_input_box(
        UiAction::NoteFocusTitle,
        data.title_text,
        "NOTE TITLE",
        data.title_focused,
        x,
        title_y,
        w,
        34.0,
        BG_CARD,
        TEXT_PRIMARY,
        TEXT_MUTED,
        BORDER_SUBTLE,
        ACCENT,
    );

    // Multi-line body editor card.
    let body_y = title_y + 46.0;
    let body_h = (h - (body_y - y)).max(160.0);
    let border = if data.body_focused {
        ACCENT
    } else {
        BORDER_SUBTLE
    };
    canvas.draw_card(x, body_y, w, body_h, BG_CARD, border);

    let cap_h = 9.0;
    let line_h = 16.0;
    let max_chars = ((w - 36.0) / (cap_h * 0.84)).floor().max(16.0) as usize;
    let max_lines = ((body_h - 32.0) / line_h).floor().max(4.0) as usize;

    if data.body_text.is_empty() {
        canvas.draw_text(
            "CLICK HERE AND START TYPING...",
            x + 18.0,
            body_y + 18.0,
            cap_h,
            1.25,
            TEXT_MUTED,
        );
    } else {
        let mut content = data.body_text.to_owned();
        if data.body_focused {
            content.push('_');
        }
        canvas.draw_wrapped_text(
            &content,
            x + 18.0,
            body_y + 18.0,
            cap_h,
            line_h,
            1.25,
            max_chars,
            max_lines,
            TEXT_PRIMARY,
        );
    }

    canvas.hits.push(HitRect {
        action: UiAction::NoteFocusBody,
        x,
        y: body_y,
        w,
        h: body_h,
    });
}
