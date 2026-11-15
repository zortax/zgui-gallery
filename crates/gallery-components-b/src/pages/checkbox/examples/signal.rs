use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("state.css");

#[component]
pub fn CheckboxSignal() -> impl IntoView {
    install_stylesheet("example-checkbox-state", CSS);
    // Two boxes bound to one signal move together; the buttons write it too.
    let sync = RwSignal::new_local(Checked::No);

    view! {
        column(class = "doc-stack") {
            row(class = "checkbox-state") {
                Checkbox(checked = sync, a11y:label = "Sync on Wi-Fi")
                text {"Sync on Wi-Fi"}
            }
            row(class = "checkbox-state") {
                Checkbox(checked = sync, a11y:label = "Sync on Wi-Fi (mirror)")
                text {"Same signal, second box"}
            }
            row(class = "checkbox-state") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Xs,
                    on:click = move |_| sync.set(Checked::Yes)
                ) {"Turn on"}
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Xs,
                    on:click = move |_| sync.set(Checked::Mixed)
                ) {"Set mixed"}
                text(class = "checkbox-state__value") {{move || format!("{:?}", sync.get())}}
            }
        }
    }
}
