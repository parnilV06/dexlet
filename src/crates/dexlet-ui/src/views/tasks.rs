//! Quick To-Do list view (`DashboardTab::Todos`).

use cpui::{IconName, Style, Ui};
use dexlet_core::TodoItem;

use crate::theme::SLATE;
use crate::views::{card_style, page_header};

/// Filter mode for the To-Do task list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TaskFilter {
    #[default]
    All,
    Active,
    Done,
}

/// Actions emitted from the Tasks view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskAction {
    Add,
    Toggle(i64),
    MoveUp(i64),
    MoveDown(i64),
    Delete(i64),
}

/// Render the To-Do list view, returning any mutation requested this frame.
pub fn show_tasks(
    ui: &mut Ui<'_>,
    items: &[TodoItem],
    filter: &mut TaskFilter,
    input: &mut String,
) -> Option<TaskAction> {
    let mut action = None;

    ui.column().fill().p(24).gap(18).children(|ui| {
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .children(|ui| {
                page_header(
                    ui,
                    "Tasks",
                    "Checking off a task triggers Dexlet's celebration",
                );
                ui.segmented(filter)
                    .aria_label("Task filter")
                    .children(|group| {
                        group.item(TaskFilter::All, "All");
                        group.item(TaskFilter::Active, "Active");
                        group.item(TaskFilter::Done, "Done");
                    });
            });

        // Inline add bar with Enter-to-add.
        ui.row().w_fill().gap(8).items_center().children(|ui| {
            if ui
                .text_input(input)
                .placeholder("New task...")
                .max_length(120)
                .w_fill()
                .submitted()
            {
                action = Some(TaskAction::Add);
            }
            if ui
                .button("Add")
                .primary()
                .icon(IconName::Plus)
                .disabled(input.trim().is_empty())
                .clicked()
            {
                action = Some(TaskAction::Add);
            }
        });

        // Filtered task rows.
        let filtered: Vec<&TodoItem> = items
            .iter()
            .filter(|t| match *filter {
                TaskFilter::All => true,
                TaskFilter::Active => !t.completed,
                TaskFilter::Done => t.completed,
            })
            .collect();

        ui.container(card_style().h_fill()).children(|ui| {
            if filtered.is_empty() {
                ui.empty("No tasks here")
                    .icon(IconName::Checklist)
                    .description("Add a task above and press Enter to keep it on your radar.");
            } else {
                ui.scroll().fill().gap(8).pr(4).children(|ui| {
                    for item in filtered {
                        let id = item.id;
                        ui.key(id, |ui| {
                            let row_style = Style::row()
                                .w_fill()
                                .px(12)
                                .py(8)
                                .gap(10)
                                .items_center()
                                .justify_between()
                                .bg(SLATE)
                                .rounded(8);
                            ui.container(row_style).children(|ui| {
                                ui.row().w_fill().gap(10).items_center().children(|ui| {
                                    let mut checked = item.completed;
                                    if ui
                                        .checkbox(&mut checked, "")
                                        .aria_label(&item.title)
                                        .changed()
                                    {
                                        action = Some(TaskAction::Toggle(id));
                                    }
                                    if item.completed {
                                        ui.text(&item.title).truncate().muted();
                                        ui.badge("Done").primary();
                                    } else {
                                        ui.text(&item.title).truncate();
                                    }
                                });
                                ui.row().gap(2).items_center().children(|ui| {
                                    if ui
                                        .button("Move up")
                                        .ghost()
                                        .small()
                                        .icon(IconName::ArrowUp)
                                        .icon_only()
                                        .tooltip("Move up")
                                        .clicked()
                                    {
                                        action = Some(TaskAction::MoveUp(id));
                                    }
                                    if ui
                                        .button("Move down")
                                        .ghost()
                                        .small()
                                        .icon(IconName::ArrowDown)
                                        .icon_only()
                                        .tooltip("Move down")
                                        .clicked()
                                    {
                                        action = Some(TaskAction::MoveDown(id));
                                    }
                                    if ui
                                        .button("Delete task")
                                        .ghost()
                                        .small()
                                        .icon(IconName::Trash)
                                        .icon_only()
                                        .tooltip("Delete")
                                        .clicked()
                                    {
                                        action = Some(TaskAction::Delete(id));
                                    }
                                });
                            });
                        });
                    }
                });
            }
        });
    });

    action
}
