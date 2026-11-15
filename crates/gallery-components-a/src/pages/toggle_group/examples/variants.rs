use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn ToggleGroupVariants() -> impl IntoView {
    view! {
        column(class = "doc-stack") {
            ToggleGroup(default_value = vec!["grid".to_owned()], label = "Layout") {
                ToggleGroupItem(value = "list", label = "List") { Lucide(icon = lucide::LIST) }
                ToggleGroupItem(value = "grid", label = "Grid") {
                    Lucide(icon = lucide::LAYOUT_GRID)
                }
                ToggleGroupItem(value = "board", label = "Board") { Lucide(icon = lucide::KANBAN) }
            }
            ToggleGroup(
                variant = ToggleVariant::Outline,
                default_value = vec!["grid".to_owned()],
                label = "Layout"
            ) {
                ToggleGroupItem(value = "list", label = "List") { Lucide(icon = lucide::LIST) }
                ToggleGroupItem(value = "grid", label = "Grid") {
                    Lucide(icon = lucide::LAYOUT_GRID)
                }
                ToggleGroupItem(value = "board", label = "Board") { Lucide(icon = lucide::KANBAN) }
            }
        }
    }
}
