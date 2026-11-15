use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn NativeSelectSizes() -> impl IntoView {
    view! {
        row(class = "doc-row") {
            NativeSelect(size = NativeSelectSize::Sm, a11y:label = "Status (small)") {
                NativeSelectOption(value = "open") {"Open"}
                NativeSelectOption(value = "closed") {"Closed"}
            }
            NativeSelect(a11y:label = "Status") {
                NativeSelectOption(value = "open") {"Open"}
                NativeSelectOption(value = "closed") {"Closed"}
            }
        }
    }
}
