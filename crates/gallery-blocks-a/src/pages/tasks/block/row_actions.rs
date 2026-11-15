use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::data::Label;
use super::tasks::Board;

/// The menu at the end of a row: copy, favourite, relabel and delete one task.
#[component]
pub fn RowActions(id: u32) -> impl IntoView {
    let board = Board::current();
    let toasts = use_toaster();
    let favourite = RwSignal::new_local(false);
    // The label radio group writes straight into the task.
    let label = Binding::controlled(
        Signal::derive_local(move || {
            board
                .task(id)
                .map(|task| task.label.key().to_owned())
                .unwrap_or_default()
        }),
        move |key: String| {
            if let Some(label) = Label::from_key(&key) {
                board.update(id, |task| task.label = label);
            }
        },
    );
    let copy = UnsyncCallback::new(move |()| {
        let next = board
            .tasks
            .with_untracked(|tasks| tasks.iter().map(|task| task.id).max());
        if let (Some(mut task), Some(next)) = (board.task(id), next) {
            task.id = next + 1;
            task.title = format!("{} (copy)", task.title);
            board.tasks.update(|tasks| tasks.insert(0, task));
        }
    });
    let delete = UnsyncCallback::new(move |()| {
        let Some(removed) = board.task(id) else {
            return;
        };
        let at = board
            .tasks
            .with_untracked(|tasks| tasks.iter().position(|task| task.id == id));
        board
            .tasks
            .update(|tasks| tasks.retain(|task| task.id != id));
        if let Some(toasts) = toasts {
            toasts.push(
                Toast::new(format!("Deleted {}", removed.code()))
                    .description(removed.title.clone())
                    .action("Undo", move || {
                        let task = removed.clone();
                        board.tasks.update(|tasks| {
                            let at = at.unwrap_or(0).min(tasks.len());
                            tasks.insert(at, task);
                        });
                    }),
            );
        }
    });

    view! {
        DropdownMenu {
            DropdownMenuTrigger(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconSm,
                class = "tasks-actions",
                a11y:label = "Open task menu"
            ) {
                Lucide(icon = lucide::ELLIPSIS, size = IconSize::Sm)
            }
            DropdownMenuContent(placement = Placement::new(Side::Bottom, Align::End)) {
                MenuItem {"Edit"}
                MenuItem(on_select = copy) {"Make a copy"}
                MenuCheckboxItem(checked = favourite) {"Favorite"}
                MenuSeparator()
                MenuSub {
                    MenuSubTrigger {"Labels"}
                    MenuSubContent {
                        MenuRadioGroup(value = label) {
                            MenuRadioItem(value = "bug") {"Bug"}
                            MenuRadioItem(value = "feature") {"Feature"}
                            MenuRadioItem(value = "documentation") {"Documentation"}
                        }
                    }
                }
                MenuSeparator()
                MenuItem(destructive = true, shortcut = "Ctrl+Del", on_select = delete) {"Delete"}
            }
        }
    }
}
