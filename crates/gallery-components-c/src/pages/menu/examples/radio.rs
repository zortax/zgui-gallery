use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn MenuRadios() -> impl IntoView {
    let theme = RwSignal::new_local("system".to_owned());
    let density = RwSignal::new_local(String::from("comfortable"));

    view! {
        row(class = "doc-row") {
            DropdownMenu {
                DropdownMenuTrigger(
                    variant = ButtonVariant::Outline,
                    class = "menu-radio-trigger"
                ) {
                    "Appearance"
                }
                DropdownMenuContent {
                    MenuLabel {"Theme"}
                    // Controlled through a signal.
                    MenuRadioGroup(value = theme, label = "Theme") {
                        MenuRadioItem(value = "light") {"Light"}
                        MenuRadioItem(value = "dark") {"Dark"}
                        MenuRadioItem(value = "system") {"System"}
                    }
                    MenuSeparator()
                    MenuLabel {"Density"}
                    // Uncontrolled, reporting through on_change; choosing keeps the menu open.
                    MenuRadioGroup(
                        default_value = "comfortable",
                        on_change = UnsyncCallback::new(move |value: String| density.set(value)),
                        label = "Density"
                    ) {
                        MenuRadioItem(value = "compact", close_on_select = false) {"Compact"}
                        MenuRadioItem(value = "comfortable", close_on_select = false) {
                            "Comfortable"
                        }
                        MenuRadioItem(value = "spacious", disabled = true) {"Spacious (Pro)"}
                    }
                }
            }
            Badge(variant = BadgeVariant::Secondary) {{move || theme.get()}}
            Badge(variant = BadgeVariant::Secondary) {{move || density.get()}}
        }
    }
}
