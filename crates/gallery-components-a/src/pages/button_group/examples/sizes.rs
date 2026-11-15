use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// The group has no size of its own: it takes the size of the buttons in it.
#[component]
pub fn ButtonGroupSizes() -> impl IntoView {
    view! {
        column(class = "doc-stack") {
            Strip(size = ButtonSize::Sm, icon = ButtonSize::IconSm)
            Strip(size = ButtonSize::Md, icon = ButtonSize::Icon)
            Strip(size = ButtonSize::Lg, icon = ButtonSize::IconLg)
        }
    }
}

/// Three labelled buttons and an icon button, all at one size.
#[component]
fn Strip(size: ButtonSize, icon: ButtonSize) -> impl IntoView {
    view! {
        ButtonGroup {
            Button(variant = ButtonVariant::Outline, size = size) {"Day"}
            Button(variant = ButtonVariant::Outline, size = size) {"Week"}
            Button(variant = ButtonVariant::Outline, size = size) {"Month"}
            Button(variant = ButtonVariant::Outline, size = icon, a11y:label = "Pick a date") {
                Lucide(icon = lucide::CALENDAR)
            }
        }
    }
}
