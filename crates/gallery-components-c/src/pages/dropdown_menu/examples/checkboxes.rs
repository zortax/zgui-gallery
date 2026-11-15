use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn DropdownMenuCheckboxes() -> impl IntoView {
    let status_bar = RwSignal::new_local(true);
    let activity_bar = RwSignal::new_local(false);
    let panel = RwSignal::new_local(false);

    view! {
        row(class = "doc-row") {
            DropdownMenu {
                DropdownMenuTrigger(
                    variant = ButtonVariant::Outline,
                    class = "dropdown-check-trigger"
                ) {
                    "View"
                }
                DropdownMenuContent {
                    MenuLabel {"Appearance"}
                    MenuSeparator()
                    // close_on_select = false: a setting is often toggled twice in a row.
                    MenuCheckboxItem(checked = status_bar, close_on_select = false) {"Status Bar"}
                    MenuCheckboxItem(checked = activity_bar, disabled = true) {"Activity Bar"}
                    MenuCheckboxItem(checked = panel, close_on_select = false) {"Panel"}
                }
            }
            Badge(variant = BadgeVariant::Secondary) {
                {move || format!("status bar: {}", status_bar.get())}
            }
            Badge(variant = BadgeVariant::Secondary) {
                {move || format!("panel: {}", panel.get())}
            }
        }
    }
}
