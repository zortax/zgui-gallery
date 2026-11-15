use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn CollapsibleDemo() -> impl IntoView {
    install_stylesheet("example-collapsible-demo", include_str!("demo.css"));

    view! {
        Collapsible(class = "collapsible-demo") {
            row(class = "collapsible-demo__header") {
                text(class = "collapsible-demo__title") {"@peduarte starred 3 repositories"}
                CollapsibleTrigger(class = "collapsible-demo__toggle", a11y:label = "Toggle") {
                    Lucide(icon = lucide::CHEVRONS_UP_DOWN)
                }
            }
            text(class = "collapsible-demo__repo") {"@radix-ui/primitives"}
            CollapsibleContent {
                column(class = "collapsible-demo__more") {
                    text(class = "collapsible-demo__repo") {"@radix-ui/colors"}
                    text(class = "collapsible-demo__repo") {"@stitches/react"}
                }
            }
        }
    }
}
