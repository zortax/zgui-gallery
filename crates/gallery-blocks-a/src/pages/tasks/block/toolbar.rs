use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::data::{Label, Priority, Status, Task};
use super::facet_filter::FacetFilterProps;
use super::tasks::Board;

/// The row above the table: search, the two faceted filters, a reset and the column options.
#[component]
pub fn TaskToolbar() -> impl IntoView {
    let board = Board::current();
    let toasts = use_toaster();
    let model = board.model;
    let count_status = UnsyncCallback::new(move |status: Status| {
        board
            .tasks
            .with(|tasks| tasks.iter().filter(|task| task.status == status).count())
    });
    let count_priority = UnsyncCallback::new(move |priority: Priority| {
        board.tasks.with(|tasks| {
            tasks
                .iter()
                .filter(|task| task.priority == priority)
                .count()
        })
    });
    // The model owns the search text; the field reads it from there and writes it back.
    let search = Binding::controlled(
        Signal::derive_local(move || model.filter()),
        move |text: String| model.set_filter(text),
    );

    view! {
        row(class = "tasks-toolbar") {
            Input(
                value = search,
                placeholder = "Filter tasks…",
                label = "Filter tasks",
                class = "tasks-toolbar__search"
            )
            FacetFilter(
                title = "Status",
                options = &Status::ALL,
                selected = board.statuses,
                count = count_status
            )
            FacetFilter(
                title = "Priority",
                options = &Priority::ALL,
                selected = board.priorities,
                count = count_priority
            )
            // Always there, and only enabled while something is filtered, so it never pushes
            // the rest of the toolbar along.
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Sm,
                class = "tasks-toolbar__reset",
                disabled = Signal::derive_local(move || !board.filtered()),
                on:click = move |_| board.reset()
            ) {
                text {"Reset"}
                Lucide(icon = lucide::X, size = IconSize::Sm)
            }
            spacer()
            DropdownMenu {
                DropdownMenuTrigger(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    class = "tasks-toolbar__view"
                ) {
                    Lucide(icon = lucide::SETTINGS_2, size = IconSize::Sm)
                    text {"View"}
                }
                DropdownMenuContent(placement = Placement::new(Side::Bottom, Align::End)) {
                    MenuLabel {"Toggle columns"}
                    MenuSeparator()
                    MenuCheckboxItem(checked = board.show_status, close_on_select = false) {
                        "Status"
                    }
                    MenuCheckboxItem(checked = board.show_priority, close_on_select = false) {
                        "Priority"
                    }
                }
            }
            Button(
                size = ButtonSize::Sm,
                class = "tasks-toolbar__add",
                on:click = move |_| add_task(board, toasts)
            ) {
                Lucide(icon = lucide::PLUS, size = IconSize::Sm)
                text {"Add task"}
            }
        }
    }
}

/// A new task at the top of the list, so it shows on the first page.
fn add_task(board: Board, toasts: Option<ToastQueue>) {
    let next = board
        .tasks
        .with_untracked(|tasks| tasks.iter().map(|task| task.id).max());
    board.tasks.update(|tasks| {
        tasks.insert(
            0,
            Task {
                id: next.unwrap_or(1000) + 1,
                title: "Untitled task".to_owned(),
                status: Status::Todo,
                priority: Priority::Medium,
                label: Label::Feature,
            },
        );
    });
    board.model.go_to_page(0);
    if let Some(toasts) = toasts {
        toasts.push(Toast::new("Task created").kind(ToastKind::Success));
    }
}
