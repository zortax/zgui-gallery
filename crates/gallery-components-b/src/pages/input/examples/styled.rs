use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// The rules double the class so they outrank the field's own, whatever order the sheets load in.
const CSS: &str = include_str!("styled.css");

#[component]
pub fn InputStyled() -> impl IntoView {
    install_stylesheet("example-input-styled", CSS);

    view! {
        column(class = "doc-stack") {
            Input(class = "input-sm", label = "Small", placeholder = "Small")
            Input(label = "Default", placeholder = "Default")
            Input(class = "input-lg", label = "Large", placeholder = "Large")
            Input(class = "input-pill", label = "Pill", placeholder = "Rounded pill")
            Input(class = "input-filled", label = "Filled", placeholder = "Filled, no border")
            Input(class = "input-underline", label = "Underline", placeholder = "Underline only")
        }
    }
}
