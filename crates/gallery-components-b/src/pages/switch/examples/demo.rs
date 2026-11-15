use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("demo.css");

#[component]
pub fn SwitchDemo() -> impl IntoView {
    install_stylesheet("example-switch-demo", CSS);
    let airplane = RwSignal::new_local(false);
    let name = NodeRef::new();
    let control = NodeRef::new();

    view! {
        row(class = "switch-demo") {
            Switch(
                node_ref = control,
                checked = airplane,
                labelled_by = name,
                class = "shot-switch-demo" // gallery:hide
            )
            Label(node_ref = name, control = control) {"Airplane mode"}
            text(class = "switch-demo__state") {{move || if airplane.get() { "On" } else { "Off" }}}
        }
    }
}
