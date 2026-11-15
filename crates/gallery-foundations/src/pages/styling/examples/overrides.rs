use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn OverrideButton() -> impl IntoView {
    install_stylesheet("example-styling-overrides", include_str!("overrides.css"));

    view! {
        row(class = "overrides") {
            // Loses: the fill comes from `.zs-…[data-variant="default"]`, two parts against one.
            Button(class = "weak") {"One class"}
            // Wins: three parts, whatever order the sheets were installed in.
            Button(class = "strong") {"Doubled + variant"}
            // Wins: the shape is in the plain `.zs-…` rule, and two classes outrank one.
            Button(class = "pill", variant = ButtonVariant::Outline) {"Doubled class"}
            // No fight at all: a token set on the element re-themes the button.
            Button(var:--zui-color-primary = "var(--zui-color-success)") {"Local token"}
        }
    }
}
