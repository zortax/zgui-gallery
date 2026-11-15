use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("rich.css");

#[component]
pub fn ComboboxRich() -> impl IntoView {
    install_stylesheet("example-combobox-rich", CSS);

    view! {
        Combobox {
            ComboboxInput(placeholder = "Search templates…", label = "Template")
            ComboboxContent {
                // `text` is searched, so it can include words the option does not show.
                ComboboxItem(value = "blog", text = "Blog markdown posts rss") {
                    TemplateRow(icon = lucide::NEWSPAPER, name = "Blog", detail = "Posts and RSS")
                }
                ComboboxItem(value = "shop", text = "Shop products cart checkout") {
                    TemplateRow(icon = lucide::SHOPPING_CART, name = "Shop", detail = "Products")
                }
                ComboboxItem(value = "saas", text = "SaaS starter auth billing teams") {
                    TemplateRow(icon = lucide::ROCKET, name = "SaaS", detail = "Auth and billing")
                }
                ComboboxItem(value = "docs", text = "Docs site search versioning") {
                    TemplateRow(icon = lucide::BOOK_OPEN, name = "Docs", detail = "Versioned docs")
                }
                ComboboxEmpty {"No template matches."}
            }
        }
    }
}

/// An icon beside a name and a line of detail.
#[component]
fn TemplateRow(icon: &'static str, name: &'static str, detail: &'static str) -> impl IntoView {
    view! {
        row(class = "template-row") {
            Lucide(icon = icon)
            column(class = "template-row__text") {
                text(class = "template-row__name") {{name}}
                text(class = "template-row__detail") {{detail}}
            }
        }
    }
}
