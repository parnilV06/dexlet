//! Quick scratchpad notes view (`DashboardTab::Notepad`) using `cpui::textarea`.

use cpui::{IconName, Style, Ui};
use dexlet_core::Note;

use crate::views::{card_style, page_header};

/// Actions emitted from the Notes view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteAction {
    New,
    Select(i64),
    Delete,
    Edited,
}

/// Render the Quick Notes view with real font shaping, selection, clipboard, and IME.
pub fn show_notes(
    ui: &mut Ui<'_>,
    notes: &[Note],
    active_note_id: i64,
    title: &mut String,
    body: &mut String,
    dirty: bool,
) -> Option<NoteAction> {
    let mut action = None;

    ui.column().fill().p(24).gap(14).children(|ui| {
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .children(|ui| {
                page_header(
                    ui,
                    "Quick Notes",
                    "Autosaves 500 ms after typing and flushes when closed",
                );
                let badge = ui.badge(if dirty { "Saving..." } else { "Saved" });
                if !dirty {
                    badge.primary();
                }
            });

        // Aligned note strip with + New and Delete.
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .gap(8)
            .children(|ui| {
                ui.flow().w_fill().gap(6).items_center().children(|ui| {
                    for note in notes {
                        let is_active = note.id == active_note_id;
                        let label = if note.title.chars().count() > 18 {
                            let mut s: String = note.title.chars().take(17).collect();
                            s.push('…');
                            s
                        } else {
                            note.title.clone()
                        };
                        ui.key(note.id, |ui| {
                            let btn = ui.button(label).small();
                            let btn = if is_active {
                                btn.primary()
                            } else {
                                btn.outline()
                            };
                            if btn.clicked() && !is_active {
                                action = Some(NoteAction::Select(note.id));
                            }
                        });
                    }
                });
                ui.row().gap(6).items_center().children(|ui| {
                    if ui
                        .button("New")
                        .primary()
                        .small()
                        .icon(IconName::Plus)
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
                            .tooltip("Delete current note")
                            .clicked()
                    {
                        action = Some(NoteAction::Delete);
                    }
                });
            });

        // Editor card with title input + full scrollable multiline textarea.
        ui.container(card_style().h_fill().gap(10)).children(|ui| {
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
                .placeholder("Write your quick notes here...")
                .h_fill()
                .w_fill()
                .changed()
            {
                action = Some(NoteAction::Edited);
            }
            ui.container(Style::row().w_fill().justify_between())
                .children(|ui| {
                    ui.text(format_args!("{} chars", body.chars().count()))
                        .text_sm()
                        .muted()
                        .tabular_nums(true);
                    ui.text("Supports copy, paste, selection & IME")
                        .text_sm()
                        .muted();
                });
        });
    });

    action
}
