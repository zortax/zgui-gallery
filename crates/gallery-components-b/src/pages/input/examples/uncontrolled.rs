use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("state.css");

#[component]
pub fn InputUncontrolled() -> impl IntoView {
    install_stylesheet("example-input-state", CSS);
    let changes = RwSignal::new_local(0_u32);
    let last = RwSignal::new_local(String::from("Grace Hopper"));

    view! {
        column(class = "doc-stack") {
            // The field owns its text. `on_change` only observes it.
            Input(
                label = "Display name",
                default_value = "Grace Hopper",
                on_change = UnsyncCallback::new(move |text: String| {
                    changes.update(|n| *n += 1);
                    last.set(text);
                })
            )
            row(class = "input-state") {
                text {"on_change"}
                text(class = "input-state__value") {{move || format!("{:?}", last.get())}}
                text {{move || format!("· {} calls", changes.get())}}
            }
        }
    }
}
