use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn CollapsibleDisabled() -> impl IntoView {
    install_stylesheet("example-collapsible-disabled", include_str!("disabled.css"));

    view! {
        Collapsible(disabled = true, class = "collapsible-disabled") {
            CollapsibleTrigger(class = "collapsible-disabled__trigger") {
                row(class = "doc-row") {
                    Lucide(icon = lucide::LOCK)
                    "Audit log"
                }
                text(class = "collapsible-disabled__hint") {"Enterprise plan"}
            }
            CollapsibleContent {
                text(class = "collapsible-disabled__body") {"Every change, with who made it."}
            }
        }
    }
}
