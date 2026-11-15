use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn AccordionDisabled() -> impl IntoView {
    install_stylesheet("example-accordion-disabled", include_str!("disabled.css"));
    let locked = RwSignal::new_local(false);
    let (switch, caption) = (NodeRef::new(), NodeRef::new());

    view! {
        column(class = "accordion-disabled") {
            row(class = "accordion-disabled__switch") {
                Switch(checked = locked, node_ref = switch, labelled_by = caption)
                Label(control = switch, node_ref = caption) {"Lock the whole accordion"}
            }
            Accordion(disabled = locked, default_value = vec!["profile".to_owned()]) {
                AccordionItem(value = "profile") {
                    AccordionTrigger {"Profile"}
                    AccordionContent {
                        text(class = "accordion-disabled__body") {
                            "Public details shown on your profile page."
                        }
                    }
                }
                AccordionItem(value = "api", disabled = true) {
                    AccordionTrigger {"API access (requires the Pro plan)"}
                    AccordionContent {
                        text(class = "accordion-disabled__body") {"Tokens and webhooks."}
                    }
                }
                AccordionItem(value = "sessions") {
                    AccordionTrigger {"Active sessions"}
                    AccordionContent {
                        text(class = "accordion-disabled__body") {
                            "Signed in on 3 devices. The arrow keys skip the disabled heading."
                        }
                    }
                }
            }
        }
    }
}
