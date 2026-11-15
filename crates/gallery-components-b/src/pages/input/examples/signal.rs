use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("state.css");

#[component]
pub fn InputSignal() -> impl IntoView {
    install_stylesheet("example-input-state", CSS);
    // A writable signal binds both ways: typing writes it, and writing it changes the field.
    let handle = RwSignal::new_local(String::from("ada"));

    view! {
        column(class = "doc-stack") {
            Input(label = "Username", value = handle, placeholder = "username")
            row(class = "input-state") {
                text {"zgui.app/"}
                text(class = "input-state__value") {{move || handle.get()}}
            }
            row(class = "doc-row") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = move |_| handle.set("grace".to_owned())
                ) {"Suggest a name"}
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Sm,
                    on:click = move |_| handle.set(String::new())
                ) {"Clear"}
            }
        }
    }
}
