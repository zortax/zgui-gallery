use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ToggleGroupSizes() -> impl IntoView {
    view! {
        column(class = "doc-stack") {
            Range(size = ToggleSize::Sm)
            Range(size = ToggleSize::Md)
            Range(size = ToggleSize::Lg)
        }
    }
}

/// A time range picker at one size. The group's size reaches every item.
#[component]
fn Range(size: ToggleSize) -> impl IntoView {
    view! {
        ToggleGroup(
            variant = ToggleVariant::Outline,
            size = size,
            default_value = vec!["7d".to_owned()],
            label = "Time range"
        ) {
            ToggleGroupItem(value = "24h") {"24 hours"}
            ToggleGroupItem(value = "7d") {"7 days"}
            ToggleGroupItem(value = "30d") {"30 days"}
            ToggleGroupItem(value = "90d") {"90 days"}
        }
    }
}
