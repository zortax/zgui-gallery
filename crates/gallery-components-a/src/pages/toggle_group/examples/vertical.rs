use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::Orientation;

#[component]
pub fn ToggleGroupVertical() -> impl IntoView {
    view! {
        row(class = "doc-row") {
            // Vertical: the up and down arrows move between items instead of left and right.
            ToggleGroup(
                orientation = Orientation::Vertical,
                variant = ToggleVariant::Outline,
                default_value = vec!["select".to_owned()],
                label = "Tools"
            ) {
                ToggleGroupItem(value = "select", label = "Select") {
                    Lucide(icon = lucide::MOUSE_POINTER_2)
                }
                ToggleGroupItem(value = "hand", label = "Pan") { Lucide(icon = lucide::HAND) }
                ToggleGroupItem(value = "pen", label = "Draw") { Lucide(icon = lucide::PEN_TOOL) }
                ToggleGroupItem(value = "text", label = "Text") { Lucide(icon = lucide::TYPE) }
                ToggleGroupItem(value = "shape", label = "Shape") { Lucide(icon = lucide::SQUARE) }
            }
        }
    }
}
