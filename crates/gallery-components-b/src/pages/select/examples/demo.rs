use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("demo.css");

#[component]
pub fn SelectDemo() -> impl IntoView {
    install_stylesheet("example-select-demo", CSS);
    let name = NodeRef::new();
    let status = RwSignal::new_local(String::from("progress"));

    view! {
        column(class = "select-demo") {
            Label(node_ref = name) {"Status"}
            Select(value = status) {
                SelectTrigger(
                    labelled_by = name,
                    class = "select-demo__trigger",
                    class = "shot-select-demo" // gallery:hide
                ) {
                    SelectValue(placeholder = "Set status")
                }
                SelectContent(class = "select-demo__list") {
                    SelectItem(value = "backlog") {
                        Lucide(icon = lucide::CIRCLE_DASHED)
                        "Backlog"
                    }
                    SelectItem(value = "todo") {
                        Lucide(icon = lucide::CIRCLE)
                        "Todo"
                    }
                    SelectItem(value = "progress") {
                        Lucide(icon = lucide::TIMER)
                        "In progress"
                    }
                    SelectItem(value = "done") {
                        Lucide(icon = lucide::CIRCLE_CHECK)
                        "Done"
                    }
                    SelectSeparator()
                    SelectItem(value = "cancelled") {
                        Lucide(icon = lucide::CIRCLE_X)
                        "Cancelled"
                    }
                }
            }
        }
    }
}
