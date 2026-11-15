use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("input.css");

#[component]
pub fn KbdInInput() -> impl IntoView {
    install_stylesheet("example-kbd-input", CSS);

    view! {
        InputGroup(class = "kbd-search") {
            InputGroupAddon {
                Lucide(icon = lucide::SEARCH)
            }
            InputGroupInput(placeholder = "Search…", a11y:label = "Search")
            InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                KbdGroup { Kbd {"Ctrl"} Kbd {"K"} }
            }
        }
    }
}
