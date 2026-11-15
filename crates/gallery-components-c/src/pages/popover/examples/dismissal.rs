use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn PopoverDismissal() -> impl IntoView {
    install_stylesheet("example-popover", include_str!("popover.css"));
    view! {
        row(class = "doc-row") {
            Popover {
                PopoverTrigger(variant = ButtonVariant::Outline, class = "popover-pinned-trigger") {
                    Lucide(icon = lucide::MAP_PIN)
                    "Pinned"
                }
                // Stays open while the user works elsewhere on the page. Escape still closes it.
                PopoverContent(dismiss_on_outside_press = false, class = "popover-stack") {
                    PopoverHeader {
                        PopoverTitle {"Pinned note"}
                        PopoverDescription {
                            "Presses outside do not close this panel. Use the button or Escape."
                        }
                    }
                    PopoverClose(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {
                        "Unpin"
                    }
                }
            }
            Popover {
                PopoverTrigger(variant = ButtonVariant::Outline) {
                    Lucide(icon = lucide::LOCK)
                    "Escape disabled"
                }
                PopoverContent(dismiss_on_escape = false, class = "popover-stack") {
                    PopoverHeader {
                        PopoverTitle {"Escape is ignored"}
                        PopoverDescription {"A press outside, or the trigger again, closes it."}
                    }
                }
            }
        }
    }
}
