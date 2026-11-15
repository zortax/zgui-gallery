use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::board::{Board, Drag};

/// The card that follows the pointer during a drag. It is drawn by the board rather than
/// inside a column, so no column's scrolling clips it.
#[component]
pub fn DragGhost(board: Board) -> impl IntoView {
    let place = move |pick: fn(&Drag) -> f32| {
        board
            .drag
            .with(|drag| drag.as_ref().map(|d| format!("{}px", pick(d))))
    };

    view! {
        if move || board.drag.with(Option::is_some) {
            row(
                class = "kanban-ghost",
                style:left = move || place(|d| d.x - 24.0),
                style:top = move || place(|d| d.y - 18.0),
                a11y:hidden = true
            ) {
                Lucide(icon = lucide::GRIP_VERTICAL)
                text(class = "kanban-ghost__title") {
                    {move || board.drag.with(|d| d.as_ref().map(|d| d.title.clone()))}
                }
            }
        } else {}
    }
}
