use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("pairs.css");

#[component]
pub fn RadioGroupUncontrolled() -> impl IntoView {
    install_stylesheet("example-radio-group-pairs", CSS);
    let last = RwSignal::new_local(String::from("—"));

    view! {
        column(class = "doc-stack") {
            // The group owns its value from default_value; on_change observes it.
            RadioGroup(
                default_value = "card",
                label = "Payment method",
                on_change = UnsyncCallback::new(move |value: String| last.set(value))
            ) {
                row(class = "radio-pair") {
                    RadioGroupItem(value = "card", label = "Card")
                    text {"Card"}
                }
                row(class = "radio-pair") {
                    RadioGroupItem(value = "paypal", label = "PayPal")
                    text {"PayPal"}
                }
                row(class = "radio-pair") {
                    RadioGroupItem(value = "invoice", label = "Invoice")
                    text {"Invoice (business accounts)"}
                }
            }
            row(class = "radio-state") {
                text {"on_change"}
                text(class = "radio-state__value") {{move || last.get()}}
            }
        }
    }
}
