use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// Installs the example's sheet once per window. The rules double the class so they outrank
/// the button's own scoped rules, whatever order the sheets load in.
const CSS: &str = include_str!("styled.css");

#[component]
pub fn ButtonStyled() -> impl IntoView {
    install_stylesheet("example-button-styled", CSS);

    view! {
        row(class = "doc-row") {
            Button(class = "button-gradient") {
                Lucide(icon = lucide::SPARKLES)
                "Upgrade to Pro"
            }
            Button(variant = ButtonVariant::Outline, class = "button-pill") {"Pill shaped"}
            Button(variant = ButtonVariant::Ghost, class = "button-underline") {"Underlined ghost"}
        }
    }
}
