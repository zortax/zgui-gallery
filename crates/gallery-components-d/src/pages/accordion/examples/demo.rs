use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn AccordionDemo() -> impl IntoView {
    install_stylesheet("example-accordion-demo", include_str!("demo.css"));

    view! {
        Accordion(default_value = vec!["product".to_owned()], class = "accordion-demo") {
            AccordionItem(value = "product") {
                AccordionTrigger {"Product information"}
                AccordionContent {
                    column(class = "accordion-demo__body") {
                        text {
                            "Our flagship product combines cutting-edge technology with sleek \
                             design. Built with premium materials, it offers unparalleled \
                             performance and reliability."
                        }
                        text {
                            "Key features include advanced processing capabilities and an \
                             intuitive interface designed for both beginners and experts."
                        }
                    }
                }
            }
            AccordionItem(value = "shipping") {
                AccordionTrigger {"Shipping details"}
                AccordionContent {
                    column(class = "accordion-demo__body") {
                        text {
                            "We offer worldwide shipping through trusted courier partners. \
                             Standard delivery takes 3-5 business days, while express shipping \
                             ensures delivery within 1-2 business days."
                        }
                        text {"All orders are carefully packaged and fully insured."}
                    }
                }
            }
            AccordionItem(value = "returns") {
                AccordionTrigger {"Return policy"}
                AccordionContent {
                    column(class = "accordion-demo__body") {
                        text {
                            "We stand behind our products with a comprehensive 30-day return \
                             policy. If you're not completely satisfied, simply return the item \
                             in its original condition."
                        }
                        text {"Refunds are processed within 48 hours of receiving the return."}
                    }
                }
            }
        }
    }
}
