use zgui::prelude::*;
use zgui::{component, view};

use super::category_tabs::CategoryTabsProps;
use super::emoji_grid::EmojiGridProps;
use super::skin_tone_popover::SkinTonePopoverProps;
use super::state::Runner;

/// The emoji mode: a tab per category and the skin tone above a grid of fixed cells.
#[component]
pub fn EmojiPanel(runner: Runner) -> impl IntoView {
    view! {
        column(class = "launcher-emoji") {
            row(class = "launcher-strip") {
                CategoryTabs(runner = runner)
                SkinTonePopover(runner = runner)
            }
            EmojiGrid(runner = runner)
        }
    }
}
