//! Notes view: a clean List <-> Editor workflow over all saved SQLite notes.
//!
//! The old single-row pill strip lived inside a `both_axes()` scroll area with
//! no fixed height, so `cpui` collapsed the pills to zero height and only the
//! trailing `+` button stayed visible. The list uses a plain vertical scroll
//! and explicit List/Editor modes instead.

use chrono::{DateTime, Datelike, Local, NaiveDateTime, TimeZone};
use cpui::{CursorIcon, IconName, Style, Ui};
use dexlet_core::Note;

use crate::theme::{count_words, MINT, MIST, ROW_TINT, ROW_TINT_HOVER, SLATE_TEXT};
use crate::views::CONTENT_HEIGHT;

/// Which Notes screen is showing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NotesMode {
    #[default]
    List,
    Editor,
}

/// Actions emitted from the Notes view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteAction {
    Open(i64),
    BackToList,
    New,
    Delete(i64),
    Edited,
}

/// Parse a note `updated_at` value (RFC-3339, or legacy local `YYYY-MM-DDTHH:MM`).
pub fn parse_note_timestamp(raw: &str) -> Option<DateTime<Local>> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
        return Some(dt.with_timezone(&Local));
    }
    let naive = NaiveDateTime::parse_from_str(raw, "%Y-%m-%dT%H:%M").ok()?;
    Local.from_local_datetime(&naive).single()
}

/// Compact relative timestamp for note rows: `Just now`, `Today`,
/// `Yesterday`, `2d ago`, or a short date for older notes.
pub fn relative_updated_label(updated_at: &str, now: DateTime<Local>) -> String {
    let Some(dt) = parse_note_timestamp(updated_at) else {
        return String::new();
    };
    let diff_secs = now.signed_duration_since(dt).num_seconds();
    if (-60..60).contains(&diff_secs) {
        return "Just now".to_owned();
    }
    let day = dt.date_naive();
    let today = now.date_naive();
    if day == today {
        return "Today".to_owned();
    }
    if today.pred_opt() == Some(day) {
        return "Yesterday".to_owned();
    }
    if day < today {
        let days = today.signed_duration_since(day).num_days();
        if (2..7).contains(&days) {
            return format!("{days}d ago");
        }
    }
    if day.year() == today.year() {
        dt.format("%b %-d").to_string()
    } else {
        dt.format("%b %-d, %Y").to_string()
    }
}

/// First non-empty line of a note body, trimmed and capped to `max_chars`.
pub fn body_snippet(content: &str, max_chars: usize) -> String {
    let line = content
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("");
    if line.chars().count() > max_chars {
        let mut out: String = line.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    } else {
        line.to_owned()
    }
}

/// Display title for a note row (`Untitled` when the title is blank).
pub fn display_title(title: &str) -> &str {
    let trimmed = title.trim();
    if trimmed.is_empty() {
        "Untitled"
    } else {
        trimmed
    }
}

/// Render the Notes tab in either List or Editor mode.
#[allow(clippy::too_many_arguments)]
pub fn show_notes(
    ui: &mut Ui<'_>,
    notes: &[Note],
    active_note_id: i64,
    mode: NotesMode,
    title: &mut String,
    body: &mut String,
    dirty: bool,
    now: DateTime<Local>,
) -> Option<NoteAction> {
    match mode {
        NotesMode::List => show_notes_list(ui, notes, active_note_id, now),
        NotesMode::Editor => show_notes_editor(ui, notes.len(), active_note_id, title, body, dirty),
    }
}

fn show_notes_list(
    ui: &mut Ui<'_>,
    notes: &[Note],
    active_note_id: i64,
    now: DateTime<Local>,
) -> Option<NoteAction> {
    let mut action = None;

    ui.column()
        .w_fill()
        .h(CONTENT_HEIGHT)
        .gap(8)
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .gap(8)
                .children(|ui| {
                    ui.row().gap(6).items_center().children(|ui| {
                        ui.text("Notes")
                            .text_size(15)
                            .font_semibold()
                            .text_color(MIST);
                        let count_label = if notes.len() == 1 {
                            "1 note".to_owned()
                        } else {
                            format!("{} notes", notes.len())
                        };
                        ui.text(count_label)
                            .text_sm()
                            .text_color(SLATE_TEXT)
                            .tabular_nums(true);
                    });
                    if ui
                        .button("New note")
                        .primary()
                        .small()
                        .icon(IconName::Plus)
                        .tooltip("New note")
                        .clicked()
                    {
                        action = Some(NoteAction::New);
                    }
                });

            if notes.is_empty() {
                ui.column()
                    .w_fill()
                    .fill()
                    .gap(6)
                    .items_center()
                    .justify_center()
                    .children(|ui| {
                        ui.icon(IconName::FileText).size(26).text_color(SLATE_TEXT);
                        ui.text("No notes yet").muted();
                        ui.text("Tap New note to write your first one.")
                            .text_sm()
                            .muted();
                    });
            } else {
                ui.scroll().w_fill().fill().gap(6).pr(2).children(|ui| {
                    for note in notes {
                        let id = note.id;
                        let is_active = id == active_note_id;
                        ui.key(id, |ui| {
                            let style = Style::row()
                                .w_fill()
                                .px(10)
                                .py(8)
                                .gap(8)
                                .items_center()
                                .rounded(11)
                                .bg(ROW_TINT);
                            let style = if is_active {
                                style.border(1, MINT.alpha(0.35))
                            } else {
                                style
                            };
                            let (_, row) = ui
                                .container(style)
                                .hover(|s| s.bg(ROW_TINT_HOVER))
                                .children_with_response(|ui| {
                                    ui.column().w_fill().gap(3).children(|ui| {
                                        ui.row().w_fill().items_center().gap(6).children(|ui| {
                                            ui.text(display_title(&note.title))
                                                .font_medium()
                                                .truncate()
                                                .w_fill();
                                            let updated =
                                                relative_updated_label(&note.updated_at, now);
                                            if !updated.is_empty() {
                                                ui.text(updated)
                                                    .text_sm()
                                                    .text_color(SLATE_TEXT)
                                                    .tabular_nums(true);
                                            }
                                        });
                                        let snippet = body_snippet(&note.content, 46);
                                        if snippet.is_empty() {
                                            ui.text("No text yet").text_sm().text_color(SLATE_TEXT);
                                        } else {
                                            ui.text(snippet)
                                                .text_sm()
                                                .text_color(SLATE_TEXT)
                                                .truncate();
                                        }
                                    });
                                    if ui
                                        .button("Delete note")
                                        .ghost()
                                        .small()
                                        .icon_only()
                                        .icon(IconName::Trash)
                                        .tooltip("Delete note")
                                        .clicked()
                                    {
                                        action = Some(NoteAction::Delete(id));
                                    }
                                });
                            if row.hovered() {
                                ui.set_cursor(CursorIcon::Pointer);
                            }
                            if row.clicked() {
                                action = Some(NoteAction::Open(id));
                            }
                        });
                    }
                });
            }
        });

    action
}

fn show_notes_editor(
    ui: &mut Ui<'_>,
    note_count: usize,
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
            // Top bar: `‹ Notes (N)` on the left, `+ New` and delete on the right.
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .gap(6)
                .children(|ui| {
                    if ui
                        .button(format!("Notes ({note_count})"))
                        .ghost()
                        .small()
                        .icon(IconName::ChevronLeft)
                        .tooltip("Back to all notes")
                        .clicked()
                    {
                        action = Some(NoteAction::BackToList);
                    }
                    ui.row().gap(4).items_center().children(|ui| {
                        if ui
                            .button("New")
                            .ghost()
                            .small()
                            .icon(IconName::Plus)
                            .tooltip("New note")
                            .clicked()
                        {
                            action = Some(NoteAction::New);
                        }
                        if active_note_id > 0
                            && ui
                                .button("Delete note")
                                .ghost()
                                .small()
                                .icon_only()
                                .icon(IconName::Trash)
                                .tooltip("Delete note")
                                .clicked()
                        {
                            action = Some(NoteAction::Delete(active_note_id));
                        }
                    });
                });

            // Editor surface: one quiet tonal pane, crisp title + multiline body.
            ui.container(
                Style::column()
                    .w_fill()
                    .fill()
                    .p(10)
                    .gap(6)
                    .rounded(12)
                    .bg(ROW_TINT),
            )
            .children(|ui| {
                if ui
                    .text_input(&mut *title)
                    .placeholder("Note title")
                    .max_length(48)
                    .w_fill()
                    .changed()
                {
                    action = Some(NoteAction::Edited);
                }
                if ui
                    .textarea(&mut *body)
                    .placeholder("Write something...")
                    .h_fill()
                    .w_fill()
                    .changed()
                {
                    action = Some(NoteAction::Edited);
                }
            });

            // Bottom bar: word count + Saved / Saving... indicator.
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

#[cfg(test)]
mod tests {
    use super::*;

    trait LocalDateTimeExt {
        fn with_day_time(self, hour: u32) -> DateTime<Local>;
    }

    impl LocalDateTimeExt for DateTime<Local> {
        fn with_day_time(self, hour: u32) -> DateTime<Local> {
            let Some(naive) = self.date_naive().and_hms_opt(hour, 0, 0) else {
                return self;
            };
            Local.from_local_datetime(&naive).earliest().unwrap_or(self)
        }
    }

    fn local_now() -> DateTime<Local> {
        match Local.with_ymd_and_hms(2026, 12, 30, 10, 0, 0).single() {
            Some(now) => now,
            None => panic!("fixed local time must exist"),
        }
    }

    #[test]
    fn relative_timestamps_cover_now_today_days_and_dates() {
        let now = local_now();
        let thirty_secs_ago = (now - chrono::Duration::seconds(30)).to_rfc3339();
        assert_eq!(relative_updated_label(&thirty_secs_ago, now), "Just now");

        assert_eq!(
            relative_updated_label(&now.with_day_time(8).to_rfc3339(), now),
            "Today"
        );

        let yesterday = (now - chrono::Duration::days(1)).to_rfc3339();
        assert_eq!(relative_updated_label(&yesterday, now), "Yesterday");

        let two_days = (now - chrono::Duration::days(2)).to_rfc3339();
        assert_eq!(relative_updated_label(&two_days, now), "2d ago");

        assert_eq!(relative_updated_label("2026-12-20T09:00", now), "Dec 20");
        assert_eq!(
            relative_updated_label("2025-12-20T09:00", now),
            "Dec 20, 2025"
        );
        assert_eq!(relative_updated_label("not a date", now), "");
    }

    #[test]
    fn snippets_and_titles_stay_compact() {
        assert_eq!(
            body_snippet("  first line  \nsecond line", 40),
            "first line"
        );
        assert_eq!(body_snippet("\n\n  hello\nworld", 40), "hello");
        assert_eq!(body_snippet("", 40), "");
        let long = "abcdefghijklmnopqrstuvwxyz";
        let snippet = body_snippet(long, 10);
        assert_eq!(snippet.chars().count(), 10);
        assert!(snippet.ends_with('…'));

        assert_eq!(display_title("  Ideas "), "Ideas");
        assert_eq!(display_title("   "), "Untitled");
    }
}
