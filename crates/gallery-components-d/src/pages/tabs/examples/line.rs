use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn TabsLine() -> impl IntoView {
    install_stylesheet("example-tabs-line", include_str!("line.css"));

    view! {
        Tabs(default_value = "overview", label = "Report", class = "tabs-line") {
            TabsList(variant = TabsListVariant::Line) {
                TabsTrigger(value = "overview") {"Overview"}
                TabsTrigger(value = "analytics") {"Analytics"}
                TabsTrigger(value = "reports") {"Reports"}
                TabsTrigger(value = "settings") {"Settings"}
            }
            TabsContent(value = "overview") {
                Panel(title = "Overview", text = "Revenue is up 12% on last month in every region.")
            }
            TabsContent(value = "analytics") {
                Panel(title = "Analytics", text = "2,350 new visitors this week, 64% from search.")
            }
            TabsContent(value = "reports") {
                Panel(title = "Reports", text = "Three scheduled reports go out every Monday.")
            }
            TabsContent(value = "settings") {
                Panel(title = "Settings", text = "Choose the currency and fiscal year start.")
            }
        }
    }
}

#[component]
fn Panel(#[prop(into)] title: String, #[prop(into)] text: String) -> impl IntoView {
    view! {
        column(class = "tabs-line__panel") {
            text(class = "tabs-line__title") {{title}}
            text(class = "tabs-line__text") {{text}}
        }
    }
}
