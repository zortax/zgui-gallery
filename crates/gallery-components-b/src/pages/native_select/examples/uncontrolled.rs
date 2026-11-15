use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("state.css");

#[component]
pub fn NativeSelectUncontrolled() -> impl IntoView {
    install_stylesheet("example-native-select-state", CSS);
    let last = RwSignal::new_local(None::<String>);

    view! {
        column(class = "doc-stack") {
            // The select owns its value, starting from default_value.
            NativeSelect(
                default_value = "weekly",
                a11y:label = "Digest frequency",
                on_change = UnsyncCallback::new(move |value: String| last.set(Some(value)))
            ) {
                NativeSelectOption(value = "daily") {"Every day"}
                NativeSelectOption(value = "weekly") {"Every week"}
                NativeSelectOption(value = "monthly") {"Every month"}
                NativeSelectOption(value = "never") {"Never"}
            }
            row(class = "ns-state") {
                text {"on_change"}
                text(class = "ns-state__value") {
                    {move || last.get().map_or("not called yet".to_owned(), |v| format!("{v:?}"))}
                }
            }
        }
    }
}
