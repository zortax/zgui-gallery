use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("empty.css");

#[component]
pub fn EmptyOutline() -> impl IntoView {
    install_stylesheet("example-empty", CSS);

    view! {
        Empty(class = "empty-outline") {
            EmptyHeader {
                EmptyMedia(variant = EmptyMediaVariant::Icon) {
                    Lucide(icon = lucide::CLOUD_UPLOAD)
                }
                EmptyTitle {"Cloud storage is empty"}
                EmptyDescription {"Upload files to your cloud storage to reach them anywhere."}
            }
            EmptyContent {
                Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {
                    Lucide(icon = lucide::UPLOAD)
                    "Upload files"
                }
            }
        }
    }
}
