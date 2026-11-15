use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn AccordionMultiple() -> impl IntoView {
    install_stylesheet("example-accordion-multiple", include_str!("multiple.css"));

    view! {
        Accordion(
            selection = AccordionSelection::Multiple,
            default_value = vec!["notifications".to_owned(), "privacy".to_owned()],
            class = "accordion-multiple"
        ) {
            AccordionItem(value = "notifications") {
                AccordionTrigger {"Notification settings"}
                AccordionContent {
                    text(class = "accordion-multiple__body") {
                        "Choose which events send you an email, a push notification or both. \
                         Digest emails go out every Monday at 9am."
                    }
                }
            }
            AccordionItem(value = "privacy") {
                AccordionTrigger {"Privacy and security"}
                AccordionContent {
                    text(class = "accordion-multiple__body") {
                        "Two-factor authentication is on. Sessions on other devices sign out \
                         automatically after 30 days of inactivity."
                    }
                }
            }
            AccordionItem(value = "billing") {
                AccordionTrigger {"Billing and subscription"}
                AccordionContent {
                    text(class = "accordion-multiple__body") {
                        "You are on the Pro plan, billed yearly. Your next invoice of $240.00 \
                         is due on March 1."
                    }
                }
            }
        }
    }
}
