use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn TooltipDisabled() -> impl IntoView {
    view! {
        // The trigger is a wrapper, so a disabled button inside it still gets its tooltip:
        // the pointer lands on the wrapper.
        Tooltip {
            TooltipTrigger(class = "tooltip-disabled") {
                Button(disabled = true) {"Publish"}
            }
            TooltipContent {"Add a title before publishing"}
        }
    }
}
