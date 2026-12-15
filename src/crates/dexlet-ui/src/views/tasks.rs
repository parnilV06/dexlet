//! Quick To-Do list view (`DashboardTab::Todos`).

use dexlet_core::TodoItem;

use crate::render::{UiAction, UiCanvas};
use crate::theme::{ACCENT, BG_CANVAS, BG_CARD, BORDER_SUBTLE, TEXT_MUTED, TEXT_PRIMARY};

/// Filter mode for the To-Do task list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TaskFilter {
    #[default]
    All,
    Active,
    Done,
}

impl TaskFilter {
    pub fn as_id(self) -> u8 {
        match self {
            Self::All => 0,
            Self::Active => 1,
            Self::Done => 2,
        }
    }

    pub fn from_id(id: u8) -> Self {
        match id {
            1 => Self::Active,
            2 => Self::Done,
            _ => Self::All,
        }
    }
}

/// Snapshot rendered by [`draw_tasks`].
pub struct TasksViewData<'a> {
    pub items: &'a [TodoItem],
    pub filter: TaskFilter,
    pub input_text: &'a str,
    pub input_focused: bool,
}

/// Render the To-Do list view inside `(x, y, w, h)`.
pub fn draw_tasks(
    canvas: &mut UiCanvas<'_>,
    data: &TasksViewData<'_>,
    x: f32,
    y: f32,
    w: f32,
    _h: f32,
) {
    canvas.draw_text("TASKS", x, y + 4.0, 16.0, 2.0, TEXT_PRIMARY);

    // Filter pills top-right.
    let filters = [
        (TaskFilter::All, "ALL", 56.0),
        (TaskFilter::Active, "ACTIVE", 72.0),
        (TaskFilter::Done, "DONE", 62.0),
    ];
    let mut fx = x + w - (56.0 + 72.0 + 62.0 + 12.0);
    for (f, label, fw) in filters {
        let active = data.filter == f;
        canvas.draw_button(
            UiAction::TaskFilter(f.as_id()),
            label,
            fx,
            y,
            fw,
            28.0,
            if active { ACCENT } else { BG_CARD },
            if active { BG_CANVAS } else { TEXT_PRIMARY },
            if active { ACCENT } else { BORDER_SUBTLE },
        );
        fx += fw + 6.0;
    }

    // Inline new-task input + ADD button.
    let input_y = y + 42.0;
    canvas.draw_input_box(
        UiAction::TaskFocusInput,
        data.input_text,
        "NEW TASK...",
        data.input_focused,
        x,
        input_y,
        w - 86.0,
        34.0,
        BG_CARD,
        TEXT_PRIMARY,
        TEXT_MUTED,
        BORDER_SUBTLE,
        ACCENT,
    );
    canvas.draw_button(
        UiAction::TaskAdd,
        "ADD",
        x + w - 76.0,
        input_y,
        76.0,
        34.0,
        ACCENT,
        BG_CANVAS,
        ACCENT,
    );

    // Filtered task rows.
    let filtered: Vec<&TodoItem> = data
        .items
        .iter()
        .filter(|t| match data.filter {
            TaskFilter::All => true,
            TaskFilter::Active => !t.completed,
            TaskFilter::Done => t.completed,
        })
        .collect();

    let list_y = input_y + 48.0;
    if filtered.is_empty() {
        canvas.draw_card(x, list_y, w, 96.0, BG_CARD, BORDER_SUBTLE);
        canvas.draw_text_centered(
            "NO TASKS IN THIS VIEW",
            x + w * 0.5,
            list_y + 42.0,
            9.5,
            1.35,
            TEXT_MUTED,
        );
        return;
    }

    let max_rows = filtered.len().min(7);
    let row_h = 46.0;
    for (i, item) in filtered.iter().take(max_rows).enumerate() {
        let ry = list_y + i as f32 * (row_h + 6.0);
        canvas.draw_card(x, ry, w, row_h, BG_CARD, BORDER_SUBTLE);

        // Checkbox button.
        let check_bg = if item.completed { ACCENT } else { BG_CANVAS };
        let check_fg = if item.completed {
            BG_CANVAS
        } else {
            TEXT_MUTED
        };
        let check_label = if item.completed { "X" } else { " " };
        canvas.draw_button(
            UiAction::TaskToggle(item.id),
            check_label,
            x + 12.0,
            ry + 10.0,
            26.0,
            26.0,
            check_bg,
            check_fg,
            if item.completed {
                ACCENT
            } else {
                BORDER_SUBTLE
            },
        );

        let title_color = if item.completed {
            TEXT_MUTED
        } else {
            TEXT_PRIMARY
        };
        let title_w = (w - 220.0).max(120.0);
        let max_chars = (title_w / (8.5 * 0.84)).floor().max(12.0) as usize;
        canvas.draw_wrapped_text(
            &item.title,
            x + 48.0,
            ry + 17.0,
            8.5,
            12.0,
            1.25,
            max_chars,
            1,
            title_color,
        );

        // Reorder & Delete buttons.
        canvas.draw_button(
            UiAction::TaskMoveUp(item.id),
            "UP",
            x + w - 152.0,
            ry + 10.0,
            40.0,
            26.0,
            BG_CANVAS,
            TEXT_PRIMARY,
            BORDER_SUBTLE,
        );
        canvas.draw_button(
            UiAction::TaskMoveDown(item.id),
            "DN",
            x + w - 106.0,
            ry + 10.0,
            40.0,
            26.0,
            BG_CANVAS,
            TEXT_PRIMARY,
            BORDER_SUBTLE,
        );
        canvas.draw_button(
            UiAction::TaskDelete(item.id),
            "DEL",
            x + w - 60.0,
            ry + 10.0,
            48.0,
            26.0,
            BG_CANVAS,
            TEXT_MUTED,
            BORDER_SUBTLE,
        );
    }
}
