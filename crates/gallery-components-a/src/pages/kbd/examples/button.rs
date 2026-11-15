use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("button.css");

#[component]
pub fn KbdInButton() -> impl IntoView {
    install_stylesheet("example-kbd-button", CSS);

    view! {
        row(class = "doc-row") {
            Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {
                "Accept"
                Kbd { Lucide(icon = lucide::CORNER_DOWN_LEFT, label = "Enter") }
            }
            Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {
                "Cancel"
                Kbd {"Esc"}
            }
            Button(variant = ButtonVariant::Outline, class = "palette-trigger") {
                Lucide(icon = lucide::SEARCH)
                text(class = "palette-trigger__hint") {"Search documentation…"}
                spacer()
                KbdGroup { Kbd {"Ctrl"} Kbd {"K"} }
            }
        }
    }
}
