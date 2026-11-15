use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::add_card::AddCardProps;
use super::board::Board;
use super::data::{Stage, Task};
use super::task_card::TaskCardProps;

/// One column: its heading and count, its cards, and the form that adds one.
#[component]
pub fn BoardColumn(board: Board, stage: Stage) -> impl IntoView {
    let node = NodeRef::new();
    board.register_column(stage, node);
    let cards = move || board.cards(stage);
    let count = move || cards().len();
    let over = move || {
        board
            .drag
            .with(|d| d.as_ref().is_some_and(|d| d.over == Some(stage)))
    };

    view! {
        column(
            node_ref = node,
            class = "kanban-column",
            attr:data-stage = stage.key(),
            attr:data-over = move || over().then(|| "true".to_owned()),
            a11y:role = {Role::Group},
            a11y:label = stage.title()
        ) {
            row(class = "kanban-column__header") {
                Lucide(icon = stage.icon(), size = IconSize::Sm, class = "kanban-column__icon")
                text(class = "kanban-column__title") {{stage.title()}}
                Badge(variant = BadgeVariant::Secondary, class = "kanban-column__count") {
                    {move || count().to_string()}
                }
                spacer()
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconXs,
                    a11y:label = format!("Add a card to {}", stage.title()),
                    on:click = move |_| board.adding.set(Some(stage))
                ) {
                    Lucide(icon = lucide::PLUS)
                }
            }
            ScrollArea(class = "kanban-column__scroll", label = stage.title()) {
                column(class = "kanban-column__cards") {
                    for task in move || cards(), key = |t: &Task| t.id {
                        TaskCard(board = board, task = task)
                    }
                    if move || count() == 0 {
                        text(class = "kanban-column__empty") {"No cards"}
                    } else {}
                    AddCard(board = board, stage = stage)
                }
            }
        }
    }
}
