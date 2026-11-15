use gallery_kit::icons::{IconSize, LucideProps};
use zgui::prelude::*;
use zgui::{component, view};

use super::emoji_data::{CATEGORIES, EMOJIS};
use super::state::Runner;

/// A tab per category. The one the selected emoji is in is lit; pressing one jumps to its
/// first emoji. They keep the caret in the field, as the rows do.
#[component]
pub fn CategoryTabs(runner: Runner) -> impl IntoView {
    let current = move || runner.emoji_pick.get().map(|i| EMOJIS[i].category);
    let present = move |c: usize| runner.emoji_layout.with(|l| l.heads[c].is_some());

    view! {
        row(class = "launcher-tabs", a11y:role = {Role::Toolbar}, a11y:label = "Categories") {
            for category in move || (0..CATEGORIES.len()).collect::<Vec<_>>(), key = |c: &usize| *c {
                control(
                    class = "launcher-tab",
                    tabindex = Focus::Programmatic,
                    attr:data-current = move || Some((current() == Some(category)).to_string()),
                    state:disabled = move || !present(category),
                    a11y:role = {Role::Button},
                    a11y:label = CATEGORIES[category].name,
                    a11y:toggled_on = move || current() == Some(category),
                    on:pointer_down = |ev| ev.prevent_default(),
                    on:click = move |_| runner.show_category(category)
                ) {
                    Lucide(icon = CATEGORIES[category].icon, size = IconSize::Sm)
                }
            }
        }
    }
}
