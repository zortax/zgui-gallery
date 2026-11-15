use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::add_card_form::AddCardFormProps;
use super::board::Board;
use super::data::Stage;

/// The foot of a column: an "Add card" button that unfolds into the form.
///
/// Both are always there, each in a row of a grid whose rows trade heights with a transition:
/// opening folds the button away and unfolds the form, so the column grows smoothly instead of
/// jumping.
#[component]
pub fn AddCard(board: Board, stage: Stage) -> impl IntoView {
    let open = move || (board.adding.get() == Some(stage)).then(|| "true".to_owned());

    view! {
        box(class = "kanban-add-slot", attr:data-open = open) {
            box(class = "kanban-add-slot__fold kanban-add-slot__button") {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Sm,
                    class = "kanban-add__open",
                    on:click = move |_| board.adding.set(Some(stage))
                ) {
                    Lucide(icon = lucide::PLUS)
                    "Add card"
                }
            }
            box(class = "kanban-add-slot__fold kanban-add-slot__form") {
                AddCardForm(board = board, stage = stage)
            }
        }
    }
}
