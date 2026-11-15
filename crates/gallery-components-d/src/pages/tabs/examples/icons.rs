use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn TabsWithIcons() -> impl IntoView {
    install_stylesheet("example-tabs-icons", include_str!("icons.css"));

    view! {
        Tabs(default_value = "preview", label = "Component", class = "tabs-icons") {
            TabsList {
                TabsTrigger(value = "preview") {
                    Lucide(icon = lucide::APP_WINDOW)
                    "Preview"
                }
                TabsTrigger(value = "code") {
                    Lucide(icon = lucide::CODE)
                    "Code"
                }
                TabsTrigger(value = "issues") {
                    Lucide(icon = lucide::CIRCLE_ALERT)
                    "Issues"
                    Badge(variant = BadgeVariant::Outline) {"3"}
                }
            }
            TabsContent(value = "preview") {
                column(class = "tabs-icons__panel") { text {"The rendered component."} }
            }
            TabsContent(value = "code") {
                column(class = "tabs-icons__panel") { text {"The source it was built from."} }
            }
            TabsContent(value = "issues") {
                column(class = "tabs-icons__panel") { text {"3 open issues."} }
            }
        }
    }
}
