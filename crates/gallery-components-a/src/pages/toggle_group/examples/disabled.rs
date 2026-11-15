use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ToggleGroupDisabled() -> impl IntoView {
    view! {
        column(class = "doc-stack") {
            // One item out of action: the arrow keys skip it.
            ToggleGroup(
                variant = ToggleVariant::Outline,
                default_value = vec!["monthly".to_owned()],
                label = "Billing period"
            ) {
                ToggleGroupItem(value = "monthly") {"Monthly"}
                ToggleGroupItem(value = "yearly") {"Yearly"}
                ToggleGroupItem(value = "lifetime", disabled = true) {"Lifetime"}
            }
            // The whole group out of action.
            ToggleGroup(
                variant = ToggleVariant::Outline,
                disabled = true,
                default_value = vec!["monthly".to_owned()],
                label = "Billing period"
            ) {
                ToggleGroupItem(value = "monthly") {"Monthly"}
                ToggleGroupItem(value = "yearly") {"Yearly"}
                ToggleGroupItem(value = "lifetime") {"Lifetime"}
            }
        }
    }
}
