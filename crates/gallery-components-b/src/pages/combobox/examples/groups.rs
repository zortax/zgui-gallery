use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ComboboxGroups() -> impl IntoView {
    view! {
        Combobox {
            ComboboxInput(placeholder = "Assign to…", label = "Assignee")
            ComboboxContent {
                ComboboxGroup(label = "People") {
                    ComboboxLabel {"People"}
                    ComboboxItem(value = "ada", text = "Ada Lovelace") {
                        Lucide(icon = lucide::USER)
                        "Ada Lovelace"
                    }
                    ComboboxItem(value = "grace", text = "Grace Hopper") {
                        Lucide(icon = lucide::USER)
                        "Grace Hopper"
                    }
                    ComboboxItem(value = "alan", text = "Alan Turing") {
                        Lucide(icon = lucide::USER)
                        "Alan Turing"
                    }
                }
                ComboboxSeparator()
                ComboboxGroup(label = "Teams") {
                    ComboboxLabel {"Teams"}
                    ComboboxItem(value = "design", text = "Design team") {
                        Lucide(icon = lucide::USERS)
                        "Design team"
                    }
                    ComboboxItem(value = "platform", text = "Platform team") {
                        Lucide(icon = lucide::USERS)
                        "Platform team"
                    }
                }
                ComboboxEmpty {"Nobody by that name."}
            }
        }
    }
}
