use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ComboboxBasic() -> impl IntoView {
    view! {
        Combobox {
            ComboboxInput(placeholder = "Select a framework…", label = "Framework")
            ComboboxContent {
                ComboboxItem(value = "zgui", text = "zgui") {"zgui"}
                ComboboxItem(value = "gpui", text = "GPUI") {"GPUI"}
                ComboboxItem(value = "iced", text = "iced") {"iced"}
                ComboboxItem(value = "egui", text = "egui") {"egui"}
                ComboboxItem(value = "slint", text = "Slint") {"Slint"}
                ComboboxEmpty {"No framework found."}
            }
        }
    }
}
