use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("single.css");

#[component]
pub fn ToggleGroupSingle() -> impl IntoView {
    install_stylesheet("example-toggle-group-single", CSS);
    // Single selection: at most one value is on. Pressing it again leaves none.
    let align = RwSignal::new_local(vec!["start".to_owned()]);
    let shown = move || match align.with(|on| on.first().cloned()) {
        Some(value) => format!("align: {value}"),
        None => "align: none".to_owned(),
    };

    view! {
        column(class = "tg-single") {
            ToggleGroup(value = align, label = "Text alignment") {
                ToggleGroupItem(value = "start", label = "Align left") {
                    Lucide(icon = lucide::TEXT_ALIGN_START)
                }
                ToggleGroupItem(value = "center", label = "Align centre") {
                    Lucide(icon = lucide::TEXT_ALIGN_CENTER)
                }
                ToggleGroupItem(value = "end", label = "Align right") {
                    Lucide(icon = lucide::TEXT_ALIGN_END)
                }
                ToggleGroupItem(value = "justify", label = "Justify") {
                    Lucide(icon = lucide::TEXT_ALIGN_JUSTIFY)
                }
            }
            text(class = "tg-value") {{shown}}
        }
    }
}
