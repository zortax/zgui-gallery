use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const COMPONENTS: [(&str, &str); 6] = [
    (
        "Alert Dialog",
        "A modal dialog that interrupts the user with important content.",
    ),
    (
        "Hover Card",
        "For sighted users to preview content available behind a link.",
    ),
    (
        "Progress",
        "Displays an indicator showing the completion progress of a task.",
    ),
    ("Scroll Area", "Visually or semantically separates content."),
    (
        "Tabs",
        "Layered sections of content, displayed one at a time.",
    ),
    (
        "Tooltip",
        "Information shown when an element is focused or hovered.",
    ),
];

#[component]
pub fn NavigationMenuDemo() -> impl IntoView {
    install_stylesheet("example-navigation-menu-demo", include_str!("demo.css"));

    view! {
        row(class = "nav-demo") {
            NavigationMenu(label = "Main") {
                NavigationMenuList {
                    NavigationMenuItem(value = "getting-started") {
                        NavigationMenuTrigger {"Getting started"}
                        NavigationMenuContent { GettingStarted() }
                    }
                    NavigationMenuItem(value = "components") {
                        NavigationMenuTrigger {"Components"}
                        NavigationMenuContent { ComponentLinks() }
                    }
                    NavigationMenuItem(value = "status") {
                        NavigationMenuTrigger {"With icon"}
                        NavigationMenuContent { StatusLinks() }
                    }
                    NavigationMenuItem(value = "docs") {
                        NavigationMenuLink {"Docs"}
                    }
                }
            }
        }
    }
}

/// Panel content is rebuilt each time it opens, so each panel is a small component.
#[component]
fn GettingStarted() -> impl IntoView {
    view! {
        box(class = "nav-demo__intro") {
            NavigationMenuLink(class = "nav-demo__hero") {
                text(class = "nav-demo__brand") {"zgui-ui"}
                text(class = "nav-demo__text") {
                    "Accessible native components, styled with tokens."
                }
            }
            column {
                RichLink(title = "Introduction", text = "Built on zgui, styled by your theme.")
                RichLink(title = "Installation", text = "Add the crates and wrap a ThemeProvider.")
                RichLink(title = "Typography", text = "Headings, paragraphs, lists and more.")
            }
        }
    }
}

#[component]
fn ComponentLinks() -> impl IntoView {
    view! {
        box(class = "nav-demo__grid") {
            {COMPONENTS
                .iter()
                .map(|(title, text)| view! { RichLink(title = *title, text = *text) }.into_view())
                .collect::<Vec<_>>()}
        }
    }
}

#[component]
fn RichLink(#[prop(into)] title: String, #[prop(into)] text: String) -> impl IntoView {
    view! {
        NavigationMenuLink {
            text(class = "nav-demo__title") {{title}}
            text(class = "nav-demo__text") {{text}}
        }
    }
}

#[component]
fn StatusLinks() -> impl IntoView {
    view! {
        column(class = "nav-demo__list") {
            NavigationMenuLink(class = "nav-demo__icon-link") {
                Lucide(icon = lucide::CIRCLE_DASHED)
                "Backlog"
            }
            NavigationMenuLink(class = "nav-demo__icon-link") {
                Lucide(icon = lucide::CIRCLE)
                "To do"
            }
            NavigationMenuLink(class = "nav-demo__icon-link") {
                Lucide(icon = lucide::CIRCLE_CHECK)
                "Done"
            }
        }
    }
}
