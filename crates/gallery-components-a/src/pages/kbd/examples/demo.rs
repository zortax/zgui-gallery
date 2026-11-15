use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("kbd.css");

#[component]
pub fn KbdDemo() -> impl IntoView {
    install_stylesheet("example-kbd", CSS);

    view! {
        column(class = "kbd-demo") {
            KbdGroup {
                Kbd { Lucide(icon = lucide::COMMAND, label = "Command") }
                Kbd { Lucide(icon = lucide::ARROW_BIG_UP, label = "Shift") }
                Kbd { Lucide(icon = lucide::OPTION, label = "Option") }
                Kbd {"⌃"}
            }
            KbdGroup {
                Kbd {"Ctrl"}
                text(class = "kbd-plus") {"+"}
                Kbd {"B"}
            }
            row(class = "kbd-sentence") {
                text {"Press"}
                KbdGroup { Kbd {"Ctrl"} Kbd {"K"} }
                text {"to open the command palette."}
            }
        }
    }
}
