use core::time::Duration;

use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn TooltipSharedDelay() -> impl IntoView {
    view! {
        // Every tooltip inside waits 600 ms. Moving to a neighbour while one is showing opens
        // the next one at once.
        TooltipProvider(
            delay = Duration::from_millis(600),
            close_delay = Duration::from_millis(100)
        ) {
            row(class = "doc-row") {
                Tooltip {
                    TooltipTrigger(class = "tooltip-delay-copy") {
                        Button(
                            variant = ButtonVariant::Outline,
                            size = ButtonSize::Icon,
                            a11y:label = "Copy"
                        ) {
                            Lucide(icon = lucide::COPY)
                        }
                    }
                    TooltipContent {"Copy, after 600 ms"}
                }
                Tooltip {
                    TooltipTrigger {
                        Button(
                            variant = ButtonVariant::Outline,
                            size = ButtonSize::Icon,
                            a11y:label = "Cut"
                        ) {
                            Lucide(icon = lucide::SCISSORS)
                        }
                    }
                    TooltipContent {"Cut, after 600 ms"}
                }
                // A tooltip's own delay wins over the provider's.
                Tooltip(delay = Duration::ZERO) {
                    TooltipTrigger(class = "tooltip-delay-paste") {
                        Button(
                            variant = ButtonVariant::Outline,
                            size = ButtonSize::Icon,
                            a11y:label = "Paste"
                        ) {
                            Lucide(icon = lucide::CLIPBOARD_PASTE)
                        }
                    }
                    TooltipContent {"Paste, at once"}
                }
            }
        }
    }
}
