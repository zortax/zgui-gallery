use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const FIELDS: &[(&str, &str)] = &[
    ("Width", "100%"),
    ("Max. width", "300px"),
    ("Height", "25px"),
    ("Max. height", "none"),
];

#[component]
pub fn PopoverDemo() -> impl IntoView {
    install_stylesheet("example-popover-demo", include_str!("demo.css"));

    view! {
        Popover {
            PopoverTrigger(variant = ButtonVariant::Outline, class = "popover-demo-trigger") {
                "Open popover"
            }
            PopoverContent(class = "popover-dimensions") {
                PopoverHeader {
                    PopoverTitle {"Dimensions"}
                    PopoverDescription {"Set the dimensions for the layer."}
                }
                DimensionFields()
            }
        }
    }
}

/// Built inside the content, so it is rebuilt each time the popover opens.
#[component]
fn DimensionFields() -> impl IntoView {
    let rows = FIELDS
        .iter()
        .map(|(label, value)| {
            view! {
                row(class = "popover-dimensions__row") {
                    Label(class = "popover-dimensions__label") {{*label}}
                    Input(
                        default_value = *value,
                        label = *label,
                        class = "popover-dimensions__input"
                    )
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    view! { column(class = "popover-dimensions__grid") {{rows}} }
}
