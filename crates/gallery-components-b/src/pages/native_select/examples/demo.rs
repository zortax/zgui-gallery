use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("demo.css");

#[component]
pub fn NativeSelectDemo() -> impl IntoView {
    install_stylesheet("example-native-select-demo", CSS);
    let name = NodeRef::new();
    let zone = RwSignal::new_local(String::from("europe/london"));

    view! {
        column(class = "ns-demo") {
            Label(node_ref = name) {"Time zone"}
            // Named by the label through a11y:labelled_by.
            NativeSelect(
                value = zone,
                a11y:labelled_by = name,
                class = "ns-demo-trigger" // gallery:hide
            ) {
                NativeSelectOption(value = "utc") {"Coordinated Universal Time (UTC)"}
                NativeSelectOptGroup(label = "Europe") {
                    NativeSelectOption(value = "europe/london") {"London (GMT+1)"}
                    NativeSelectOption(value = "europe/berlin") {"Berlin (GMT+2)"}
                    NativeSelectOption(value = "europe/helsinki") {"Helsinki (GMT+3)"}
                }
                NativeSelectOptGroup(label = "Americas") {
                    NativeSelectOption(value = "america/new_york") {"New York (GMT−4)"}
                    NativeSelectOption(value = "america/chicago") {"Chicago (GMT−5)"}
                    NativeSelectOption(value = "america/los_angeles") {"Los Angeles (GMT−7)"}
                }
                NativeSelectOptGroup(label = "Asia and Pacific") {
                    NativeSelectOption(value = "asia/tokyo") {"Tokyo (GMT+9)"}
                    NativeSelectOption(value = "australia/sydney") {"Sydney (GMT+11)"}
                }
            }
            text(class = "ns-demo__hint") {{move || format!("Stored as {}", zone.get())}}
        }
    }
}
