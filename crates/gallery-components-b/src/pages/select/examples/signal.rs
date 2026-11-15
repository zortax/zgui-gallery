use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("signal.css");

#[component]
pub fn SelectSignal() -> impl IntoView {
    install_stylesheet("example-select-signal", CSS);
    // The select and the buttons share one signal.
    let density = RwSignal::new_local(String::from("comfortable"));

    view! {
        column(class = "density") {
            row(class = "density__bar") {
                Select(value = density) {
                    SelectTrigger(label = "Density", size = SelectTriggerSize::Sm) {
                        SelectValue()
                    }
                    SelectContent {
                        SelectItem(value = "compact") {"Compact"}
                        SelectItem(value = "comfortable") {"Comfortable"}
                        SelectItem(value = "spacious") {"Spacious"}
                    }
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Sm,
                    on:click = move |_| density.set("compact".to_owned())
                ) {"Reset to compact"}
            }
            column(class = "density__list", attr:data-density = move || Some(density.get())) {
                text(class = "density__row") {"Invoice #1042 · Paid"}
                text(class = "density__row") {"Invoice #1041 · Overdue"}
                text(class = "density__row") {"Invoice #1040 · Paid"}
            }
        }
    }
}
