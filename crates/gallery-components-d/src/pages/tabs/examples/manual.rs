use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn TabsManual() -> impl IntoView {
    install_stylesheet("example-tabs-manual", include_str!("manual.css"));
    let loads = RwSignal::new_local(0_u32);

    view! {
        column(class = "doc-stack tabs-manual") {
            // Arrow keys only move focus; Enter or Space shows the focused tab's panel.
            Tabs(
                default_value = "today",
                activation = TabsActivation::Manual,
                label = "Reports",
                on_change = UnsyncCallback::new(move |_: String| loads.update(|n| *n += 1))
            ) {
                TabsList {
                    TabsTrigger(value = "today") {"Today"}
                    TabsTrigger(value = "week") {"This week"}
                    TabsTrigger(value = "quarter") {"This quarter"}
                    TabsTrigger(value = "year") {"This year"}
                }
                TabsContent(value = "today") {
                    column(class = "tabs-manual__panel") { text {"128 orders, $9,412 revenue."} }
                }
                TabsContent(value = "week") {
                    column(class = "tabs-manual__panel") { text {"804 orders, $61,250 revenue."} }
                }
                TabsContent(value = "quarter") {
                    column(class = "tabs-manual__panel") { text {"9,930 orders, $742k revenue."} }
                }
                TabsContent(value = "year") {
                    column(class = "tabs-manual__panel") { text {"38,412 orders, $2.9M revenue."} }
                }
            }
            text(class = "tabs-manual__count") {{move || format!("Loaded {} times", loads.get())}}
        }
    }
}
