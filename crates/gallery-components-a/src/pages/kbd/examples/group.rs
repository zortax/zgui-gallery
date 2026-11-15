use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("kbd.css");

#[component]
pub fn KbdGroups() -> impl IntoView {
    install_stylesheet("example-kbd", CSS);

    view! {
        column(class = "kbd-demo") {
            row(class = "kbd-sentence") {
                text {"Pressed together:"}
                KbdGroup {
                    Kbd {"Ctrl"}
                    text(class = "kbd-plus") {"+"}
                    Kbd {"Shift"}
                    text(class = "kbd-plus") {"+"}
                    Kbd {"P"}
                }
            }
            row(class = "kbd-sentence") {
                text {"Pressed in turn:"}
                KbdGroup {
                    Kbd {"G"}
                    text(class = "kbd-plus") {"then"}
                    Kbd {"I"}
                }
            }
            row(class = "kbd-sentence") {
                text {"Either key:"}
                KbdGroup {
                    Kbd {"↑"}
                    text(class = "kbd-plus") {"or"}
                    Kbd {"↓"}
                }
            }
        }
    }
}
