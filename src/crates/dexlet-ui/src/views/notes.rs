//! Notes view: quiet note pill strip, title, multiline editor, save state.

use cpui::{IconName, Style, Ui};
use dexlet_core::Note;

use crate::theme::{count_words, MINT};
use crate::views::CONTENT_HEIGHT;

/// Actions emitted from the Notes view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteAction {
    New,
    Select(i64),
    Delete,
    Edited,
}

/// Render the Notes view with real selection, clipboard, caret, and IME.
pub fn show_notes(
    ui: &mut Ui<'_>,
    notes: &[Note],
    active_note_id: i64,
    title: &mut String,
    body: &mut String,
    dirty: bool,
) -> Option<NoteAction> {
    let mut action = None;

    ui.column()
        .w_fill()
        .h(CONTENT_HEIGHT)
        .gap(8)
        .children(|ui| {
            // Note pills (calm: active is an elevated outline pill, never a second
            // solid mint button next to "+ New").
            ui.row().w_fill().gap(6).items_center().children(|ui| {
                ui.scroll()
                    .both_axes()
                    .w_fill()
                    .gap(6)
                    .items_center()
                    .scrollbar(cpui::Scrollbar::Never)
                    .children(|ui| {
                        for note in notes {
                            let is_active = note.id == active_note_id;
                            let label = truncate_label(&note.title, 16);
                            ui.key(note.id, |ui| {
                                let button = ui.button(label).small().ghost();
                                let button = if is_active { button.outline() } else { button };
                                if button.clicked() && !is_active {
                                    action = Some(NoteAction::Select(note.id));
                                }
                            });
                        }
                    });
                if ui
                    .button("New note")
                    .ghost()
                    .small()
                    .icon(IconName::Plus)
                    .icon_only()
                    .tooltip("New note")
                    .clicked()
                {
                    action = Some(NoteAction::New);
                }
                if notes.len() > 1
                    && ui
                        .button("Delete note")
                        .ghost()
                        .small()
                        .icon(IconName::Trash)
                        .icon_only()
                        .tooltip("Delete note")
                        .clicked()
                {
                    action = Some(NoteAction::Delete);
                }
            });

            // Editor surface: one quiet tonal pane, no stacked borders.
            ui.container(
                Style::column()
                    .w_fill()
                    .fill()
                    .p(10)
                    .gap(6)
                    .rounded(12)
                    .bg(crate::theme::ROW_TINT),
            )
            .children(|ui| {
                if ui
                    .text_input(title)
                    .placeholder("Note title")
                    .max_length(48)
                    .w_fill()
                    .changed()
                {
                    action = Some(NoteAction::Edited);
                }
                if ui
                    .textarea(body)
                    .placeholder("Write something...")
                    .h_fill()
                    .w_fill()
                    .changed()
                {
                    action = Some(NoteAction::Edited);
                }
            });

            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    let words = count_words(body);
                    let label = if words == 1 {
                        "1 word".to_owned()
                    } else {
                        format!("{words} words")
                    };
                    ui.text(label).text_sm().muted().tabular_nums(true);
                    ui.row().gap(5).items_center().children(|ui| {
                        if dirty {
                            ui.text("Saving...").text_sm().muted();
                        } else {
                            ui.icon(IconName::Check).size(12).text_color(MINT);
                            ui.text("Saved").text_sm().text_color(MINT);
                        }
                    });
                });
        });

    action
}

fn truncate_label(text: &str, max_chars: usize) -> String {
    if text.chars().count() > max_chars {
        let mut out: String = text.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    } else {
        text.to_owned()
    }
}
