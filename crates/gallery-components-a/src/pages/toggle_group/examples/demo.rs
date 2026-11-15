use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ToggleGroupDemo() -> impl IntoView {
    view! {
        ToggleGroup(
            selection = ToggleSelection::Multiple,
            variant = ToggleVariant::Outline,
            default_value = vec!["bold".to_owned()],
            label = "Text formatting"
        ) {
            ToggleGroupItem(value = "bold", label = "Bold") { Lucide(icon = lucide::BOLD) }
            ToggleGroupItem(value = "italic", label = "Italic") { Lucide(icon = lucide::ITALIC) }
            ToggleGroupItem(value = "underline", label = "Underline") {
                Lucide(icon = lucide::UNDERLINE)
            }
            ToggleGroupItem(value = "strike", label = "Strikethrough") {
                Lucide(icon = lucide::STRIKETHROUGH)
            }
        }
    }
}
