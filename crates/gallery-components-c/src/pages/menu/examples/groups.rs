use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn MenuGroups() -> impl IntoView {
    view! {
        DropdownMenu {
            DropdownMenuTrigger(variant = ButtonVariant::Outline, class = "menu-groups-trigger") {
                Avatar(size = AvatarSize::Sm, label = "Olivia Martin") {"OM"}
                "Olivia Martin"
            }
            DropdownMenuContent {
                MenuLabel {"olivia@acme.dev"}
                MenuSeparator()
                // The group's label names it for a reader; MenuLabel is what shows.
                MenuGroup(label = "Workspaces") {
                    MenuLabel(inset = true) {"Workspaces"}
                    MenuItem(inset = true) {"Acme Inc."}
                    MenuItem(inset = true) {"Side project"}
                    MenuItem {
                        Lucide(icon = lucide::PLUS)
                        "Create workspace"
                    }
                }
                MenuSeparator()
                MenuGroup(label = "Account") {
                    MenuItem {
                        Lucide(icon = lucide::SETTINGS)
                        "Settings"
                    }
                    MenuItem {
                        Lucide(icon = lucide::LOG_OUT)
                        "Sign out"
                    }
                }
            }
        }
    }
}
