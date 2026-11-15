use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("vertical.css");

#[component]
pub fn SeparatorVertical() -> impl IntoView {
    install_stylesheet("example-separator-vertical", CSS);

    view! {
        column(class = "doc-stack sep-vertical") {
            row(class = "sep-toolbar", a11y:role = {Role::Toolbar}, a11y:label = "Formatting") {
                Tool(icon = lucide::UNDO_2, label = "Undo")
                Tool(icon = lucide::REDO_2, label = "Redo")
                Separator(orientation = SeparatorOrientation::Vertical, class = "sep-rule")
                Tool(icon = lucide::BOLD, label = "Bold")
                Tool(icon = lucide::ITALIC, label = "Italic")
                Tool(icon = lucide::LINK_2, label = "Link")
                Separator(orientation = SeparatorOrientation::Vertical, class = "sep-rule")
                Button(variant = ButtonVariant::Ghost, size = ButtonSize::Sm) {
                    Lucide(icon = lucide::MESSAGE_SQUARE)
                    "Comment"
                }
            }
            row(class = "sep-meta") {
                text {"v2.4.0"}
                Separator(orientation = SeparatorOrientation::Vertical)
                text {"Apache-2.0"}
                Separator(orientation = SeparatorOrientation::Vertical)
                text {"12k downloads"}
                Separator(orientation = SeparatorOrientation::Vertical)
                text {"Updated 3 days ago"}
            }
        }
    }
}

/// An icon-only toolbar button, named for a reader.
#[component]
fn Tool(icon: &'static str, label: &'static str) -> impl IntoView {
    view! {
        Button(variant = ButtonVariant::Ghost, size = ButtonSize::IconSm, a11y:label = label) {
            Lucide(icon = icon)
        }
    }
}
