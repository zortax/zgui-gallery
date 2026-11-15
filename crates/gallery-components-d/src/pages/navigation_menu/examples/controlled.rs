use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn NavigationMenuControlled() -> impl IntoView {
    install_stylesheet(
        "example-navigation-menu-controlled",
        include_str!("controlled.css"),
    );
    // The open section's value; an empty string means every panel is closed.
    let open = RwSignal::new_local(String::new());

    view! {
        column(class = "nav-controlled") {
            row(class = "doc-row") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = move |_| open.set("resources".to_owned())
                ) {"Open Resources"}
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = move |_| open.set(String::new())
                ) {"Close"}
                text(class = "nav-controlled__state") {{move || format!("value: {:?}", open.get())}}
            }
            NavigationMenu(value = open, label = "Main") {
                NavigationMenuList {
                    NavigationMenuItem(value = "solutions") {
                        NavigationMenuTrigger {"Solutions"}
                        NavigationMenuContent {
                            NavigationMenuLink {"Analytics"}
                            NavigationMenuLink {"Automation"}
                        }
                    }
                    NavigationMenuItem(value = "resources") {
                        NavigationMenuTrigger {"Resources"}
                        NavigationMenuContent {
                            NavigationMenuLink {"Guides"}
                            NavigationMenuLink {"API reference"}
                            NavigationMenuLink {"Changelog"}
                        }
                    }
                }
            }
        }
    }
}
