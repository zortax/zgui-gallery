use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::state::{Mode, Runner};

/// What the search is searching, in front of the field: everything, a sum, the emoji or the
/// clipboard. All four chips share one cell, as wide as the widest, so the field never moves
/// when the mode changes.
#[component]
pub fn ScopeChip(runner: Runner) -> impl IntoView {
    #[derive(Copy, Clone, PartialEq, Eq)]
    enum Scope {
        All,
        Calculator,
        Emoji,
        Clipboard,
    }
    let scope = move || match runner.mode.get() {
        Mode::Emoji => Scope::Emoji,
        Mode::Clipboard => Scope::Clipboard,
        Mode::Root if runner.answer.with(Option::is_some) => Scope::Calculator,
        Mode::Root => Scope::All,
    };
    let chip = move |which: Scope| move || Some((scope() == which).to_string());

    view! {
        stack(class = "launcher-chips") {
            row(class = "launcher-chip launcher-chip--all", attr:data-shown = chip(Scope::All)) {
                Lucide(icon = lucide::SEARCH, size = IconSize::Sm)
                text {"Search"}
            }
            row(class = "launcher-chip", attr:data-shown = chip(Scope::Calculator)) {
                Lucide(icon = lucide::CALCULATOR, size = IconSize::Sm)
                text {"Calculator"}
            }
            row(class = "launcher-chip", attr:data-shown = chip(Scope::Emoji)) {
                Lucide(icon = lucide::SMILE, size = IconSize::Sm)
                text {"Emoji"}
            }
            row(class = "launcher-chip", attr:data-shown = chip(Scope::Clipboard)) {
                Lucide(icon = lucide::CLIPBOARD_LIST, size = IconSize::Sm)
                text {"Clipboard"}
            }
        }
    }
}
