use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// The rules double the class so they outrank the area's own, whatever order the sheets load in.
const CSS: &str = include_str!("styled.css");

#[component]
pub fn TextareaStyled() -> impl IntoView {
    install_stylesheet("example-textarea-styled", CSS);

    view! {
        column(class = "doc-stack") {
            Textarea(
                class = "textarea-tall",
                label = "Tall",
                placeholder = "A taller resting height for long answers."
            )
            Textarea(
                class = "textarea-code",
                label = "Code",
                default_value = "fn main() {\n    println!(\"hello, zgui\");\n}"
            )
            Textarea(
                class = "textarea-quiet",
                label = "Quiet",
                placeholder = "No border until focused — for notes inside a card."
            )
        }
    }
}
