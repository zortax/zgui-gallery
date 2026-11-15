use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("fieldset.css");

#[component]
pub fn FieldFieldSet() -> impl IntoView {
    install_stylesheet("example-field-fieldset", CSS);

    view! {
        FieldSet {
            FieldLegend {"Shipping address"}
            FieldDescription {"Where should we deliver your order?"}
            FieldGroup {
                Field {
                    FieldLabel {"Street address"}
                    Input(label = "Street address", placeholder = "12 Analytical Row")
                }
                row(class = "fieldset-pair") {
                    Field {
                        FieldLabel {"City"}
                        Input(label = "City", placeholder = "London")
                    }
                    Field {
                        FieldLabel {"Postcode"}
                        Input(label = "Postcode", placeholder = "N1 9GU")
                    }
                }
            }
        }
    }
}
