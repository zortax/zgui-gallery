use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::FAQ;

/// The common questions, one open at a time.
#[component]
pub fn Faq() -> impl IntoView {
    view! {
        Accordion(default_value = vec!["trial".to_owned()], class = "pricing-faq") {
            {FAQ
                .iter()
                .map(|(id, question, answer)| {
                    view! {
                        AccordionItem(value = *id) {
                            AccordionTrigger {{*question}}
                            AccordionContent {
                                text(class = "pricing-faq__answer") {{*answer}}
                            }
                        }
                    }
                    .into_view()
                })
                .collect::<Vec<_>>()}
        }
    }
}
