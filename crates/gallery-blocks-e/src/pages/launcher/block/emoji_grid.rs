use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::emoji_cell::EmojiCellProps;
use super::emoji_data::{CATEGORIES, EMOJIS};
use super::heading::HeadingProps;
use super::state::Runner;

/// Every emoji in fixed cells under its category's heading.
///
/// The cells are mounted once and placed with `translate`, so a search slides the ones that
/// match together and fades the rest where they were. The arrows move by cell and by line,
/// Tab by category.
#[component]
pub fn EmojiGrid(runner: Runner) -> impl IntoView {
    let height = move || Some(format!("{}px", runner.emoji_layout.with(|l| l.height)));
    let empty = move || runner.emoji_layout.with(|l| l.order.is_empty());

    view! {
        box(class = "launcher-list") {
            box(
                class = "launcher-list__scroll",
                node_ref = runner.emoji_scroll,
                a11y:role = {Role::Grid},
                a11y:label = "Emoji"
            ) {
                box(class = "launcher-grid", style:height = height) {
                    for category in move || (0..CATEGORIES.len()).collect::<Vec<_>>(), key = |c: &usize| *c {
                        Heading(
                            title = CATEGORIES[category].name,
                            place = Signal::derive_local(move || runner.emoji_layout.with(|l| l.heads[category]))
                        )
                    }
                    for index in move || (0..EMOJIS.len()).collect::<Vec<_>>(), key = |i: &usize| *i {
                        EmojiCell(runner = runner, index = index)
                    }
                }
            }
            column(class = "launcher-empty", attr:data-shown = move || Some(empty().to_string())) {
                Lucide(icon = lucide::SMILE_PLUS)
                text(class = "launcher-empty__title") {{move || format!("No emoji for “{}”", runner.query.get().trim())}}
                text(class = "launcher-empty__hint") {"Search by name, like party or heart."}
            }
        }
    }
}
