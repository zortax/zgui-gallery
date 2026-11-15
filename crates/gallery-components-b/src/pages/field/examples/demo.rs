use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("demo.css");

#[component]
pub fn FieldDemo() -> impl IntoView {
    install_stylesheet("example-field-demo", CSS);
    let same_address = RwSignal::new_local(Checked::Yes);

    view! {
        column(class = "field-demo") {
            FieldGroup {
                FieldSet {
                    FieldLegend {"Payment method"}
                    FieldDescription {"All transactions are secure and encrypted."}
                    FieldGroup {
                        Field {
                            FieldLabel {"Name on card"}
                            Input(label = "Name on card", placeholder = "Ada Lovelace")
                        }
                        row(class = "field-demo__pair") {
                            Field(class = "field-demo__grow") {
                                FieldLabel {"Card number"}
                                Input(label = "Card number", placeholder = "1234 5678 9012 3456")
                                FieldDescription {"Enter your 16-digit card number."}
                            }
                            Field(class = "field-demo__cvv") {
                                FieldLabel {"CVV"}
                                Input(label = "CVV", placeholder = "123")
                            }
                        }
                        row(class = "field-demo__pair") {
                            Field {
                                FieldLabel {"Month"}
                                NumberSelect(label = "Month", chosen = "08", from = 1, to = 12)
                            }
                            Field {
                                FieldLabel {"Year"}
                                NumberSelect(
                                    label = "Expiry year",
                                    chosen = "2028",
                                    from = 2026,
                                    to = 2032
                                )
                            }
                        }
                    }
                }
                FieldSeparator()
                FieldSet {
                    FieldLegend {"Billing address"}
                    FieldDescription {"The address your card statements are sent to."}
                    FieldGroup {
                        Field(orientation = FieldOrientation::Horizontal) {
                            Checkbox(checked = same_address, a11y:label = "Same as shipping")
                            FieldLabel {"Same as shipping address"}
                        }
                    }
                }
                FieldSet {
                    FieldGroup {
                        Field {
                            FieldLabel {"Comments"}
                            Textarea(
                                label = "Comments",
                                placeholder = "Add any additional comments"
                            )
                        }
                    }
                }
                Field(orientation = FieldOrientation::Horizontal) {
                    Button {"Submit"}
                    Button(variant = ButtonVariant::Outline) {"Cancel"}
                }
            }
        }
    }
}

/// A NativeSelect of zero-padded numbers, for the parts of an expiry date.
#[component]
fn NumberSelect(label: &'static str, chosen: &'static str, from: u32, to: u32) -> impl IntoView {
    view! {
        NativeSelect(default_value = chosen, a11y:label = label) {
            {(from..=to)
                .map(|n| {
                    let value = format!("{n:02}");
                    view! { NativeSelectOption(value = value.clone()) {{value}} }.into_view()
                })
                .collect::<Vec<_>>()}
        }
    }
}
