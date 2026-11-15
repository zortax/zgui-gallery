use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::board::Board;
use super::data::Stage;

/// The actions of one card: move it to any column, step it left or right, or delete it.
#[component]
pub fn CardMenu(board: Board, id: u32, stage: Stage) -> impl IntoView {
    let shift = move |by: isize| UnsyncCallback::new(move |()| board.shift(id, by));
    let remove = UnsyncCallback::new(move |()| board.remove(id));
    let targets = move || {
        Stage::ALL
            .into_iter()
            .map(|target| {
                view! {
                    MenuItem(
                        disabled = target == stage,
                        on_select = UnsyncCallback::new(move |()| board.move_to(id, target))
                    ) {
                        Lucide(icon = target.icon())
                        text {{target.title()}}
                    }
                }
                .into_view()
            })
            .collect::<Vec<_>>()
    };

    view! {
        DropdownMenu {
            DropdownMenuTrigger(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconXs,
                class = "kanban-card__menu",
                a11y:label = "Card actions"
            ) {
                Lucide(icon = lucide::ELLIPSIS)
            }
            DropdownMenuContent(class = "kanban-menu") {
                MenuSub {
                    MenuSubTrigger {
                        Lucide(icon = lucide::ARROW_RIGHT_LEFT)
                        "Move to…"
                    }
                    MenuSubContent {{targets()}}
                }
                MenuItem(
                    shortcut = "Shift+←",
                    disabled = stage.step(-1).is_none(),
                    on_select = shift(-1)
                ) {"Move left"}
                MenuItem(
                    shortcut = "Shift+→",
                    disabled = stage.step(1).is_none(),
                    on_select = shift(1)
                ) {"Move right"}
                MenuSeparator()
                MenuItem(destructive = true, on_select = remove) {
                    Lucide(icon = lucide::TRASH_2)
                    "Delete card"
                }
            }
        }
    }
}
