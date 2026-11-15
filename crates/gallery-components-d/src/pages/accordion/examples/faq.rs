use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn AccordionFaq() -> impl IntoView {
    install_stylesheet("example-accordion-faq", include_str!("faq.css"));

    view! {
        column(class = "accordion-faq") {
            column(class = "accordion-faq__heading") {
                text(class = "accordion-faq__title") {"Frequently asked questions"}
                text(class = "accordion-faq__lead") {
                    "Can't find what you're looking for? Reach out to our support team."
                }
            }
            Accordion(default_value = vec!["delivery".to_owned()], class = "accordion-faq__list") {
                AccordionItem(value = "delivery") {
                    AccordionTrigger(level = 2) {
                        row(class = "accordion-faq__question") {
                            Lucide(icon = lucide::TRUCK, class = "accordion-faq__icon")
                            "When will my order arrive?"
                        }
                    }
                    AccordionContent {
                        column(class = "accordion-faq__answer") {
                            text {
                                "Orders placed before 2pm ship the same day. You'll get a \
                                 tracking link by email as soon as the parcel leaves us."
                            }
                            row(class = "doc-row") {
                                Button(size = ButtonSize::Sm) {"Track an order"}
                                Button(variant = ButtonVariant::Ghost, size = ButtonSize::Sm) {
                                    "Shipping rates"
                                }
                            }
                        }
                    }
                }
                AccordionItem(value = "returns") {
                    AccordionTrigger(level = 2) {
                        row(class = "accordion-faq__question") {
                            Lucide(icon = lucide::ROTATE_CCW, class = "accordion-faq__icon")
                            "How do I return an item?"
                        }
                    }
                    AccordionContent {
                        column(class = "accordion-faq__answer") {
                            text {
                                "Start a return from your order history within 30 days. \
                                 Print the prepaid label and drop the parcel at any post office."
                            }
                        }
                    }
                }
                AccordionItem(value = "payment") {
                    AccordionTrigger(level = 2) {
                        row(class = "accordion-faq__question") {
                            Lucide(icon = lucide::CREDIT_CARD, class = "accordion-faq__icon")
                            "Which payment methods do you accept?"
                        }
                    }
                    AccordionContent {
                        column(class = "accordion-faq__answer") {
                            text {
                                "All major credit cards, Apple Pay, Google Pay and bank \
                                 transfer for business accounts."
                            }
                        }
                    }
                }
                AccordionItem(value = "warranty") {
                    AccordionTrigger(level = 2) {
                        row(class = "accordion-faq__question") {
                            Lucide(icon = lucide::SHIELD_CHECK, class = "accordion-faq__icon")
                            "Is there a warranty?"
                        }
                    }
                    AccordionContent {
                        column(class = "accordion-faq__answer") {
                            text {
                                "Every product carries a two-year warranty covering defects in \
                                 materials and workmanship."
                            }
                        }
                    }
                }
            }
        }
    }
}
