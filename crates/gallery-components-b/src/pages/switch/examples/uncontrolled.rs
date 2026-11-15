use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("state.css");

#[component]
pub fn SwitchUncontrolled() -> impl IntoView {
    install_stylesheet("example-switch-state", CSS);
    let flips = RwSignal::new_local(0_u32);
    let last = RwSignal::new_local(true);

    view! {
        column(class = "doc-stack") {
            row(class = "switch-state") {
                // The switch owns its state from default_checked; on_change observes it.
                Switch(
                    default_checked = true,
                    a11y:label = "Autosave",
                    on_change = UnsyncCallback::new(move |on: bool| {
                        last.set(on);
                        flips.update(|n| *n += 1);
                    })
                )
                text {"Autosave"}
            }
            row(class = "switch-state") {
                text {"on_change"}
                text(class = "switch-state__value") {{move || last.get().to_string()}}
                text {{move || format!("· {} flips", flips.get())}}
            }
        }
    }
}
