use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn AccordionAlwaysOpen() -> impl IntoView {
    install_stylesheet(
        "example-accordion-always-open",
        include_str!("always_open.css"),
    );

    view! {
        // `collapsible = false`: pressing the open heading does not close it, so exactly one
        // section is always showing.
        Accordion(
            default_value = vec!["starter".to_owned()],
            collapsible = false,
            class = "accordion-always-open"
        ) {
            AccordionItem(value = "starter") {
                AccordionTrigger {"Starter — free"}
                AccordionContent {
                    text(class = "accordion-always-open__body") {
                        "One project, 3 collaborators and community support."
                    }
                }
            }
            AccordionItem(value = "pro") {
                AccordionTrigger {"Pro — $20 per month"}
                AccordionContent {
                    text(class = "accordion-always-open__body") {
                        "Unlimited projects, 20 collaborators, version history and email support."
                    }
                }
            }
            AccordionItem(value = "enterprise") {
                AccordionTrigger {"Enterprise — talk to us"}
                AccordionContent {
                    text(class = "accordion-always-open__body") {
                        "Single sign-on, audit logs, a dedicated success manager and an SLA."
                    }
                }
            }
        }
    }
}
