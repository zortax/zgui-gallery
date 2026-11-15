use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ToggleGroupSpacing() -> impl IntoView {
    view! {
        column(class = "doc-stack") {
            // `spacing` is in spacing steps. Zero joins the items into one strip.
            ToggleGroup(
                selection = ToggleSelection::Multiple,
                variant = ToggleVariant::Outline,
                spacing = 2.0,
                default_value = vec!["star".to_owned()],
                label = "Reactions"
            ) {
                ToggleGroupItem(value = "star") { Lucide(icon = lucide::STAR) "Star" }
                ToggleGroupItem(value = "heart") { Lucide(icon = lucide::HEART) "Like" }
                ToggleGroupItem(value = "bookmark") { Lucide(icon = lucide::BOOKMARK) "Save" }
            }
            ToggleGroup(
                selection = ToggleSelection::Multiple,
                spacing = 1.0,
                size = ToggleSize::Sm,
                default_value = vec!["typescript".to_owned(), "rust".to_owned()],
                label = "Languages"
            ) {
                ToggleGroupItem(value = "rust") {"Rust"}
                ToggleGroupItem(value = "typescript") {"TypeScript"}
                ToggleGroupItem(value = "go") {"Go"}
                ToggleGroupItem(value = "python") {"Python"}
                ToggleGroupItem(value = "swift") {"Swift"}
            }
        }
    }
}
