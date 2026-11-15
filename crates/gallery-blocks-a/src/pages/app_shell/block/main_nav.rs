use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{NavLink, PRODUCTS, RESOURCES, SOLUTIONS};

/// The site navigation: three sections that open mega-menu panels, and a plain link.
#[component]
pub fn MainNav() -> impl IntoView {
    view! {
        NavigationMenu(label = "Main", class = "appshell-nav") {
            NavigationMenuList {
                NavigationMenuItem(value = "products") {
                    NavigationMenuTrigger {"Products"}
                    NavigationMenuContent(class = "appshell-mega appshell-mega--products") {
                        box(class = "appshell-mega__grid") {
                            NavigationMenuLink(class = "appshell-mega__feature") {
                                Lucide(
                                    icon = lucide::SPARKLES,
                                    class = "appshell-mega__feature-icon"
                                )
                                text(class = "appshell-mega__feature-title") {"Acme Platform"}
                                text(class = "appshell-mega__feature-text") {
                                    "Everything your team needs to build, ship and observe."
                                }
                            }
                            column(class = "appshell-mega__links") {
                                {links(PRODUCTS)}
                            }
                        }
                    }
                }
                NavigationMenuItem(value = "solutions") {
                    NavigationMenuTrigger {"Solutions"}
                    NavigationMenuContent(class = "appshell-mega appshell-mega--solutions") {
                        box(class = "appshell-mega__two") {{links(SOLUTIONS)}}
                    }
                }
                NavigationMenuItem(value = "resources") {
                    NavigationMenuTrigger {"Resources"}
                    NavigationMenuContent(class = "appshell-mega appshell-mega--resources") {
                        column(class = "appshell-mega__links") {{links(RESOURCES)}}
                    }
                }
                NavigationMenuItem(value = "pricing") {
                    NavigationMenuLink {"Pricing"}
                }
            }
        }
    }
}

/// One rich link per entry: an icon, a title and a line of description.
fn links(entries: &'static [NavLink]) -> Vec<AnyView> {
    entries
        .iter()
        .map(|entry| {
            AnyView::new(view! {
                NavigationMenuLink(class = "appshell-mega__link") {
                    row(class = "appshell-mega__link-row") {
                        box(class = "appshell-mega__icon") {
                            Lucide(icon = entry.icon, size = IconSize::Sm)
                        }
                        column(class = "appshell-mega__text") {
                            text(class = "appshell-mega__title") {{entry.title}}
                            text(class = "appshell-mega__description") {{entry.description}}
                        }
                    }
                }
            })
        })
        .collect()
}
