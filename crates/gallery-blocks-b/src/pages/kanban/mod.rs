//! The Kanban block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::kanban::KanbanProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/kanban.rs",
    "block/board.rs",
    "block/board_header.rs",
    "block/board_column.rs",
    "block/task_card.rs",
    "block/card_menu.rs",
    "block/add_card.rs",
    "block/add_card_form.rs",
    "block/drag_ghost.rs",
    "block/priority_mark.rs",
    "block/person_avatar.rs",
    "block/data.rs",
    "block/block.css",
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["Tab"],
        action: "Moves between cards, their menus and the add buttons.",
    },
    KeyDoc {
        keys: &["Shift+←", "Shift+→"],
        action: "Moves the focused card one column left or right.",
    },
    KeyDoc {
        keys: &["Enter"],
        action: "In the add-card field, adds the card and keeps the form open.",
    },
    KeyDoc {
        keys: &["Escape"],
        action: "Closes the add-card form.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Kanban Board",
            lead = "Columns of cards with labels, assignees, due dates and priorities. Cards move \
                by menu, keyboard or drag.",
            trail = vec!["Blocks", "Application"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "720px") {
                Kanban()
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "dropdown-menu") {"Dropdown Menu"}
                    PageLink(to = "menu") {"Menu"}
                    PageLink(to = "badge") {"Badge"}
                    PageLink(to = "avatar") {"Avatar"}
                    PageLink(to = "input-group") {"Input Group"}
                    PageLink(to = "scroll-area") {"Scroll Area"}
                }
                Prose(text = "While dragging, the card captures the pointer and the board draws a \
                    ghost above the columns, so no `ScrollArea` clips it.")
            }
        }
    }
}
