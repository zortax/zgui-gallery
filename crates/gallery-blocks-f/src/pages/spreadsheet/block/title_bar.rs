use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// The document's name, where it lives, and that it is saved.
#[component]
pub fn TitleBar() -> impl IntoView {
    view! {
        row(class = "sheet-title") {
            box(class = "sheet-title__icon") {
                Lucide(icon = lucide::FILE_SPREADSHEET, size = IconSize::Md)
            }
            column(class = "sheet-title__text") {
                text(class = "sheet-title__name") {"FY2026 Budget"}
                text(class = "sheet-title__path") {"Finance › Planning · shared with 6 people"}
            }
            spacer()
            row(class = "sheet-title__saved") {
                Lucide(icon = lucide::CLOUD_CHECK, size = IconSize::Sm)
                text {"Saved"}
            }
            Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {
                Lucide(icon = lucide::SHARE_2, size = IconSize::Sm)
                "Share"
            }
        }
    }
}
