use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("empty.css");

#[component]
pub fn EmptyBackground() -> impl IntoView {
    install_stylesheet("example-empty", CSS);

    view! {
        Empty(class = "empty-muted") {
            EmptyHeader {
                EmptyMedia(variant = EmptyMediaVariant::Icon) {
                    Lucide(icon = lucide::BELL)
                }
                EmptyTitle {"No notifications"}
                EmptyDescription {"You're all caught up. New notifications will appear here."}
            }
            EmptyContent {
                Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {
                    Lucide(icon = lucide::REFRESH_CW)
                    "Refresh"
                }
            }
        }
    }
}
