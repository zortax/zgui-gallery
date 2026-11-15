use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn TabsDisabled() -> impl IntoView {
    view! {
        Tabs(default_value = "home", label = "Workspace") {
            TabsList {
                TabsTrigger(value = "home") {"Home"}
                TabsTrigger(value = "members") {"Members"}
                TabsTrigger(value = "audit", disabled = true) {"Audit log"}
                TabsTrigger(value = "settings") {"Settings"}
            }
            TabsContent(value = "home") { text {"Welcome back."} }
            TabsContent(value = "members") { text {"12 members."} }
            TabsContent(value = "audit") { text {"Enterprise only."} }
            TabsContent(value = "settings") { text {"Workspace settings."} }
        }
    }
}
