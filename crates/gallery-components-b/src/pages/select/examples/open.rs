use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("state.css");

#[component]
pub fn SelectOpen() -> impl IntoView {
    install_stylesheet("example-select-state", CSS);
    // `open` binds like `value`: the select writes it, and so can anything else.
    let open = RwSignal::new_local(false);
    let language = RwSignal::new_local(String::from("en"));

    view! {
        column(class = "doc-stack") {
            row(class = "select-state") {
                Select(value = language, open = open) {
                    SelectTrigger(label = "Language") {
                        SelectValue()
                    }
                    SelectContent {
                        SelectItem(value = "en") {"English"}
                        SelectItem(value = "de") {"Deutsch"}
                        SelectItem(value = "fr") {"Français"}
                        SelectItem(value = "ja") {"日本語"}
                    }
                }
                Button(variant = ButtonVariant::Outline, on:click = move |_| open.set(true)) {
                    "Change language"
                }
            }
            row(class = "select-state") {
                text {"open"}
                text(class = "select-state__value") {{move || open.get().to_string()}}
            }
        }
    }
}
