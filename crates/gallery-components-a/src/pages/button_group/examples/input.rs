use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("input.css");

#[component]
pub fn ButtonGroupWithInput() -> impl IntoView {
    install_stylesheet("example-button-group-input", CSS);
    let url = RwSignal::new_local("acme.dev/launch".to_owned());

    view! {
        column(class = "bg-fields") {
            ButtonGroup(class = "bg-field") {
                ButtonGroupText {"https://"}
                Input(value = url, label = "Address", class = "bg-field__input")
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Icon,
                    a11y:label = "Copy link"
                ) {
                    Lucide(icon = lucide::COPY)
                }
            }
            ButtonGroup(class = "bg-field") {
                Input(placeholder = "Search the docs…", label = "Search", class = "bg-field__input")
                Button(variant = ButtonVariant::Outline) {
                    Lucide(icon = lucide::SEARCH)
                    "Search"
                }
            }
        }
    }
}
