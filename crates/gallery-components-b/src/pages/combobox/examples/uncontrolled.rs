use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("state.css");

#[component]
pub fn ComboboxUncontrolled() -> impl IntoView {
    install_stylesheet("example-combobox-state", CSS);
    let chosen = RwSignal::new_local(String::from("rust"));
    let open = RwSignal::new_local(false);

    view! {
        column(class = "doc-stack") {
            // The combobox owns its value; the callbacks observe it.
            Combobox(
                default_value = "rust",
                on_change = UnsyncCallback::new(move |value: String| chosen.set(value)),
                on_open_change = UnsyncCallback::new(move |is_open: bool| open.set(is_open))
            ) {
                ComboboxInput(placeholder = "Language…", label = "Language")
                ComboboxContent {
                    ComboboxItem(value = "rust", text = "Rust") {"Rust"}
                    ComboboxItem(value = "go", text = "Go") {"Go"}
                    ComboboxItem(value = "zig", text = "Zig") {"Zig"}
                    ComboboxItem(value = "swift", text = "Swift") {"Swift"}
                    ComboboxItem(value = "kotlin", text = "Kotlin") {"Kotlin"}
                    ComboboxEmpty {"No language found."}
                }
            }
            row(class = "combobox-state") {
                text {"on_change"}
                text(class = "combobox-state__value") {{move || chosen.get()}}
                text {"on_open_change"}
                text(class = "combobox-state__value") {{move || open.get().to_string()}}
            }
        }
    }
}
