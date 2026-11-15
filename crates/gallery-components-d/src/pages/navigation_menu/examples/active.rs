use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

type Current = RwSignal<&'static str, LocalStorage>;

#[component]
pub fn NavigationMenuActive() -> impl IntoView {
    install_stylesheet("example-navigation-menu-active", include_str!("active.css"));
    let current: Current = RwSignal::new_local("Pricing");

    view! {
        column(class = "nav-active") {
            row(class = "nav-active__bar") {
                row(class = "nav-active__logo") {
                    Lucide(icon = lucide::COMMAND)
                    "Acme"
                }
                NavigationMenu(label = "Site") {
                    NavigationMenuList {
                        NavigationMenuItem(value = "product") {
                            NavigationMenuTrigger {"Product"}
                            NavigationMenuContent { ProductLinks(current = current) }
                        }
                        TopLink(name = "Pricing", current = current)
                        TopLink(name = "Customers", current = current)
                        TopLink(name = "Blog", current = current)
                    }
                }
                Button(size = ButtonSize::Sm) {"Sign in"}
            }
            text(class = "nav-active__page") {{move || format!("Current page: {}", current.get())}}
        }
    }
}

/// A top-level link: a NavigationMenuItem holding a NavigationMenuLink and no trigger.
#[component]
fn TopLink(name: &'static str, current: Current) -> impl IntoView {
    view! {
        NavigationMenuItem(value = name) {
            NavigationMenuLink(
                active = Signal::derive_local(move || current.get() == name),
                on:click = move |_| current.set(name)
            ) {{name}}
        }
    }
}

#[component]
fn ProductLinks(current: Current) -> impl IntoView {
    ["Editor", "Runtime", "Renderer"]
        .into_iter()
        .map(|name| {
            view! {
                NavigationMenuLink(
                    active = Signal::derive_local(move || current.get() == name),
                    on:click = move |_| current.set(name)
                ) {{name}}
            }
            .into_view()
        })
        .collect::<Vec<_>>()
}
