use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("kbd.css");

#[component]
pub fn KbdInTooltip() -> impl IntoView {
    install_stylesheet("example-kbd", CSS);

    view! {
        ButtonGroup(a11y:label = "History") {
            Tooltip {
                TooltipTrigger {
                    Button(
                        variant = ButtonVariant::Outline,
                        size = ButtonSize::Icon,
                        a11y:label = "Undo"
                    ) {
                        Lucide(icon = lucide::UNDO_2)
                    }
                }
                TooltipContent {
                    row(class = "kbd-tip") {
                        text {"Undo"}
                        KbdGroup { Kbd {"Ctrl"} Kbd {"Z"} }
                    }
                }
            }
            Tooltip {
                TooltipTrigger {
                    Button(
                        variant = ButtonVariant::Outline,
                        size = ButtonSize::Icon,
                        a11y:label = "Redo"
                    ) {
                        Lucide(icon = lucide::REDO_2)
                    }
                }
                TooltipContent {
                    row(class = "kbd-tip") {
                        text {"Redo"}
                        KbdGroup { Kbd {"Ctrl"} Kbd {"Shift"} Kbd {"Z"} }
                    }
                }
            }
        }
    }
}
