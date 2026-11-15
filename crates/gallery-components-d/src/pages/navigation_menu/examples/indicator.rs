use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn NavigationMenuWithIndicator() -> impl IntoView {
    view! {
        NavigationMenu(label = "Company") {
            NavigationMenuList {
                NavigationMenuItem(value = "company") {
                    NavigationMenuTrigger {"Company"}
                    // An arrow from the trigger to its open panel.
                    NavigationMenuIndicator()
                    NavigationMenuContent {
                        NavigationMenuLink {"About"}
                        NavigationMenuLink {"Careers"}
                        NavigationMenuLink {"Press"}
                    }
                }
                NavigationMenuItem(value = "legal") {
                    NavigationMenuTrigger {"Legal"}
                    NavigationMenuIndicator()
                    NavigationMenuContent {
                        NavigationMenuLink {"Privacy"}
                        NavigationMenuLink {"Terms"}
                    }
                }
            }
        }
    }
}
