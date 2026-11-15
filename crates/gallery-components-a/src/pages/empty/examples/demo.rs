use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("empty.css");

#[component]
pub fn EmptyDemo() -> impl IntoView {
    install_stylesheet("example-empty", CSS);

    view! {
        Empty {
            EmptyHeader {
                EmptyMedia(variant = EmptyMediaVariant::Icon) {
                    Lucide(icon = lucide::FOLDER_CODE)
                }
                EmptyTitle {"No projects yet"}
                EmptyDescription {
                    "You haven't created any projects yet. Get started by creating your first \
                     project."
                }
            }
            EmptyContent {
                row(class = "empty-actions") {
                    Button {"Create project"}
                    Button(variant = ButtonVariant::Outline) {"Import project"}
                }
            }
            Button(
                variant = ButtonVariant::Link,
                size = ButtonSize::Sm,
                class = "empty-muted-link"
            ) {
                text {"Learn more"}
                Lucide(icon = lucide::ARROW_UP_RIGHT)
            }
        }
    }
}
