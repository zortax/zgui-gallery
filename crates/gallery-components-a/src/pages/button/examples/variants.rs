use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ButtonVariants() -> impl IntoView {
    view! {
        row(class = "doc-row") {
            Button {"Default"}
            Button(variant = ButtonVariant::Secondary) {"Secondary"}
            Button(variant = ButtonVariant::Destructive) {"Destructive"}
            Button(variant = ButtonVariant::Outline) {"Outline"}
            Button(variant = ButtonVariant::Ghost) {"Ghost"}
            Button(variant = ButtonVariant::Link) {"Link"}
        }
    }
}
