//! Tasks view: inline quick-add, sliding filter, borderless-feel list rows.

use cpui::{IconName, Ui};
use dexlet_core::TodoItem;

use crate::views::{row_style, CONTENT_HEIGHT};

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

/// Render the Tasks view, returning any mutation requested this frame.
pub fn show_tasks(
    ui: &mut Ui<'_>,
    items: &[TodoItem],
    filter: &mut TaskFilter,
    input: &mut String,
) -> Option<TaskAction> {
    let mut action = None;

    ui.column()
        .w_fill()
        .h(CONTENT_HEIGHT)
        .gap(10)
        .children(|ui| {
            ui.row().w_fill().gap(6).items_center().children(|ui| {
                if ui
                    .text_input(input)
                    .placeholder("Add a task...")
                    .max_length(120)
                    .w_fill()
                    .submitted()
                {
                    action = Some(TaskAction::Add);
                }
                // Disabled "+": stay neutral slate instead of dim mint.
                let can_add = !input.trim().is_empty();
                let add = ui
                    .button("Add task")
                    .icon_only()
                    .icon(IconName::Plus)
                    .tooltip("Add task");
                let add = if can_add { add.primary() } else { add };
                if add.disabled(!can_add).clicked() {
                    action = Some(TaskAction::Add);
                }
            });

            ui.segmented(filter)
                .small()
                .aria_label("Task filter")
                .children(|group| {
                    group.item(TaskFilter::All, "All");
                    group.item(TaskFilter::Active, "Active");
                    group.item(TaskFilter::Done, "Done");
                });

            let filtered: Vec<&TodoItem> = items
                .iter()
                .filter(|t| match *filter {
                    TaskFilter::All => true,
                    TaskFilter::Active => !t.completed,
                    TaskFilter::Done => t.completed,
                })
                .collect();

            if filtered.is_empty() {
                ui.column()
                    .w_fill()
                    .fill()
                    .gap(6)
                    .items_center()
                    .justify_center()
                    .children(|ui| {
                        ui.icon(IconName::Checklist)
                            .size(26)
                            .text_color(crate::theme::MUTED_SLATE);
                        ui.text(match *filter {
                            TaskFilter::All => "Nothing on your list yet",
                            TaskFilter::Active => "All caught up",
                            TaskFilter::Done => "No finished tasks yet",
                        })
                        .muted();
                    });
            } else {
                ui.scroll().w_fill().fill().gap(6).pr(2).children(|ui| {
                    for item in filtered {
                        let id = item.id;
                        ui.key(id, |ui| {
                            ui.container(row_style()).children(|ui| {
                                let mut checked = item.completed;
                                if ui
                                    .checkbox(&mut checked, "")
                                    .aria_label(&item.title)
                                    .changed()
                                {
                                    action = Some(TaskAction::Toggle(id));
                                }
                                if item.completed {
                                    ui.text(&item.title).truncate().w_fill().muted();
                                } else {
                                    ui.text(&item.title).truncate().w_fill();
                                }
                                ui.row().gap(0).items_center().children(|ui| {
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

    action
}
