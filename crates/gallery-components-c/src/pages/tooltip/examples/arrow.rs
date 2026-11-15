use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn TooltipWithArrow() -> impl IntoView {
    view! {
        row(class = "doc-row") {
            Tooltip {
                TooltipTrigger(class = "tooltip-arrow-on") {
                    Button(variant = ButtonVariant::Outline) {"With arrow"}
                }
                TooltipContent {"The arrow points at the trigger"}
            }
            Tooltip {
                TooltipTrigger(class = "tooltip-arrow-off") {
                    Button(variant = ButtonVariant::Outline) {"Without arrow"}
                }
                TooltipContent(arrow = false, offset = 6.0) {"A plain label, 6 px away"}
            }
            Tooltip {
                TooltipTrigger(class = "tooltip-arrow-far") {
                    Button(variant = ButtonVariant::Outline) {"Further away"}
                }
                TooltipContent(offset = 16.0) {"offset = 16.0"}
            }
        }
    }
}
