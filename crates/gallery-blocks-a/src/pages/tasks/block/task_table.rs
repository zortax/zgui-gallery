use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::Task;
use super::row_actions::RowActionsProps;
use super::tasks::Board;

/// The table itself: a header that sorts and selects, and one row per task on the page.
///
/// It is drawn from `Table` parts rather than `DataTable`, because its cells hold badges, icons
/// and a menu; the `DataModel` behind it still does the sorting, filtering, selection and
/// paging.
#[component]
pub fn TaskTable() -> impl IntoView {
    let board = Board::current();
    let model = board.model;
    let tracks = Signal::derive_local(move || {
        let mut tracks = vec!["40px", "100px", "minmax(0, 1fr)"];
        if board.show_status.get() {
            tracks.push("140px");
        }
        if board.show_priority.get() {
            tracks.push("110px");
        }
        tracks.push("52px");
        tracks.join(" ")
    });
    let page = move || {
        let first = model.page().index * model.page().size;
        model
            .page_rows()
            .into_iter()
            .enumerate()
            .map(|(offset, task)| (first + offset, task.id))
            .collect::<Vec<_>>()
    };
    let select_all = Binding::controlled(
        Signal::derive_local(move || model.all_selected()),
        move |state: Checked| model.set_all_selected(state == Checked::Yes),
    );

    view! {
        Table(
            columns = tracks,
            interactive = true,
            sticky_header = true,
            label = "Tasks",
            class = "tasks-table"
        ) {
            TableHeader {
                TableRow {
                    TableHead(align = CellAlign::Center) {
                        Checkbox(checked = select_all, a11y:label = "Select all tasks")
                    }
                    TableHead { SortHeader(key = "task", label = "Task") }
                    TableHead { SortHeader(key = "title", label = "Title") }
                    if move || board.show_status.get() {
                        TableHead { SortHeader(key = "status", label = "Status") }
                    } else {}
                    if move || board.show_priority.get() {
                        TableHead { SortHeader(key = "priority", label = "Priority") }
                    } else {}
                    TableHead {""}
                }
            }
            TableBody {
                for entry in move || page(), key = |entry: &(usize, u32)| entry.1 {
                    TaskRow(index = entry.0, id = entry.1)
                }
                if move || model.total() == 0 {
                    box(class = "tasks-table__empty") {"No tasks match these filters."}
                } else {}
            }
        }
    }
}

/// A column heading that sorts by its column, with an arrow for the direction.
#[component]
fn SortHeader(key: &'static str, label: &'static str) -> impl IntoView {
    let model = Board::current().model;
    let icon = Signal::derive_local(move || match model.sort().of(key) {
        ColumnSort::Ascending => lucide::ARROW_UP,
        ColumnSort::Descending => lucide::ARROW_DOWN,
        ColumnSort::None => lucide::CHEVRONS_UP_DOWN,
    });

    view! {
        Button(
            variant = ButtonVariant::Ghost,
            size = ButtonSize::Sm,
            class = "tasks-sort",
            attr:data-sorted = move || {
                (model.sort().of(key) != ColumnSort::None).then(|| "true".to_owned())
            },
            on:click = move |_| model.press_header(key)
        ) {
            text {{label}}
            Lucide(icon = icon, size = IconSize::Sm)
        }
    }
}

/// One task. Keyed by id; it reads its own task from the board, so an edit made through the
/// row menu updates the cells in place.
#[component]
fn TaskRow(index: usize, id: u32) -> impl IntoView {
    let board = Board::current();
    let model = board.model;
    let task = Memo::new(move |_| board.task(id));
    let read = move |field: fn(&Task) -> String| {
        move || task.with(|task| task.as_ref().map(field).unwrap_or_default())
    };
    let selected = Signal::derive_local(move || {
        task.with(|task| task.as_ref().is_some_and(|task| model.is_selected(task)))
    });
    let checked = Binding::controlled(
        Signal::derive_local(move || {
            if selected.get() {
                Checked::Yes
            } else {
                Checked::No
            }
        }),
        move |_: Checked| {
            if let Some(task) = task.get_untracked() {
                model.toggle_selected(&task);
            }
        },
    );
    let status = Signal::derive_local(move || task.with(|task| task.as_ref().map(|t| t.status)));
    let priority =
        Signal::derive_local(move || task.with(|task| task.as_ref().map(|t| t.priority)));

    view! {
        TableRow(index = index, selected = selected) {
            TableCell(align = CellAlign::Center) {
                Checkbox(checked = checked, a11y:label = "Select task")
            }
            TableCell(class = "tasks-table__code") {{read(Task::code)}}
            TableCell {
                row(class = "tasks-table__title") {
                    Badge(variant = BadgeVariant::Outline, class = "tasks-table__label") {
                        {read(|task| task.label.name().to_owned())}
                    }
                    text(class = "tasks-table__text") {{read(|task| task.title.clone())}}
                }
            }
            if move || board.show_status.get() {
                TableCell {
                    row(class = "tasks-table__facet") {
                        Lucide(
                            icon = Signal::derive_local(move || {
                                status.get().map_or(lucide::CIRCLE, |status| status.facet().icon)
                            }),
                            size = IconSize::Sm,
                            class = "tasks-table__facet-icon"
                        )
                        text {{move || status.get().map(|status| status.facet().label)}}
                    }
                }
            } else {}
            if move || board.show_priority.get() {
                TableCell {
                    row(class = "tasks-table__facet") {
                        Lucide(
                            icon = Signal::derive_local(move || {
                                priority.get().map_or(lucide::ARROW_RIGHT, |p| p.facet().icon)
                            }),
                            size = IconSize::Sm,
                            class = "tasks-table__facet-icon"
                        )
                        text {{move || priority.get().map(|priority| priority.facet().label)}}
                    }
                }
            } else {}
            TableCell(align = CellAlign::End) {
                RowActions(id = id)
            }
        }
    }
}
