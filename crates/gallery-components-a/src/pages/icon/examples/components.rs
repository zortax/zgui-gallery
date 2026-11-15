use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_icons::prelude::*;
use zgui_ui_icons::set::{arrow, mark, status, ui};

#[component]
pub fn IconInComponents() -> impl IntoView {
    view! {
        column(class = "doc-stack") {
            row(class = "doc-row") {
                // Beside a word the icon is decoration: it stays hidden from readers.
                Button {
                    Icon(icon = mark::PLUS)
                    "New issue"
                }
                Button(variant = ButtonVariant::Outline) {
                    text {"Next"}
                    Icon(icon = arrow::ARROW_RIGHT)
                }
                // Alone, the button needs a name of its own.
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Icon,
                    a11y:label = "Search"
                ) {
                    Icon(icon = ui::SEARCH)
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Icon,
                    a11y:label = "More"
                ) {
                    Icon(icon = ui::ELLIPSIS)
                }
            }
            row(class = "doc-row") {
                Badge(variant = BadgeVariant::Success) {
                    Icon(icon = status::CHECK_CIRCLE)
                    "Passing"
                }
                Badge(variant = BadgeVariant::Outline) {
                    Icon(icon = mark::DOT)
                    "Draft"
                }
                // A standalone status mark carries meaning, so it is a named image.
                Icon(icon = status::ALERT_TRIANGLE, label = "Needs attention")
            }
        }
    }
}
