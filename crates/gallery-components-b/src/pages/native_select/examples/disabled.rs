use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn NativeSelectDisabled() -> impl IntoView {
    view! {
        row(class = "doc-row") {
            // A disabled option stays in the list but cannot be chosen.
            NativeSelect(default_value = "m", a11y:label = "Size") {
                NativeSelectOption(value = "xs", disabled = true) {"XS — sold out"}
                NativeSelectOption(value = "s") {"S"}
                NativeSelectOption(value = "m") {"M"}
                NativeSelectOption(value = "l") {"L"}
                NativeSelectOption(value = "xl", disabled = true) {"XL — sold out"}
            }
            // A disabled select cannot be opened or focused.
            NativeSelect(disabled = true, a11y:label = "Region") {
                NativeSelectOption(value = "eu") {"Europe (Frankfurt)"}
            }
        }
    }
}
