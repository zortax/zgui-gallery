use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("state.css");

#[component]
pub fn NativeSelectControlled() -> impl IntoView {
    install_stylesheet("example-native-select-state", CSS);
    let plan = RwSignal::new_local(String::from("pro"));
    let refused = RwSignal::new_local(false);
    // The parent decides: Enterprise needs a sales call, so that choice is refused.
    let binding = Binding::controlled(plan, move |next: String| {
        refused.set(next == "enterprise");
        if next != "enterprise" {
            plan.set(next);
        }
    });

    view! {
        column(class = "doc-stack") {
            NativeSelect(value = binding, a11y:label = "Plan") {
                NativeSelectOption(value = "free") {"Free"}
                NativeSelectOption(value = "pro") {"Pro — $12/month"}
                NativeSelectOption(value = "team") {"Team — $40/month"}
                NativeSelectOption(value = "enterprise") {"Enterprise"}
            }
            row(class = "ns-state") {
                text {"plan"}
                text(class = "ns-state__value") {{move || format!("{:?}", plan.get())}}
                if move || refused.get() {
                    text {"Enterprise plans are set up by our sales team."}
                } else {}
            }
        }
    }
}
