use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn CollapsibleFileTree() -> impl IntoView {
    install_stylesheet(
        "example-collapsible-file-tree",
        include_str!("file_tree.css"),
    );

    view! {
        column(class = "collapsible-tree", a11y:label = "Files") {
            Folder(name = "src", open = true) {
                Folder(name = "components", open = true) {
                    File(name = "button.rs")
                    File(name = "card.rs")
                    File(name = "dialog.rs")
                }
                Folder(name = "pages") {
                    File(name = "home.rs")
                    File(name = "settings.rs")
                }
                File(name = "main.rs")
            }
            Folder(name = "assets") {
                File(name = "logo.svg")
            }
            File(name = "Cargo.toml")
            File(name = "README.md")
        }
    }
}

/// A folder is a collapsible: its row is the trigger, its children the content.
#[component]
fn Folder(
    #[prop(into)] name: String,
    #[prop(default = false)] open: bool,
    children: Children,
) -> impl IntoView {
    let shown = RwSignal::new_local(open);
    let icon = Signal::derive_local(move || {
        if shown.get() {
            lucide::FOLDER_OPEN
        } else {
            lucide::FOLDER
        }
    });

    view! {
        Collapsible(open = shown) {
            CollapsibleTrigger(class = "collapsible-tree__folder") {
                Lucide(icon = lucide::CHEVRON_RIGHT, class = "collapsible-tree__chevron")
                Lucide(icon = icon, class = "collapsible-tree__icon")
                text {{name}}
            }
            CollapsibleContent {
                column(class = "collapsible-tree__children") {{children.into_view_once()}}
            }
        }
    }
}

#[component]
fn File(#[prop(into)] name: String) -> impl IntoView {
    view! {
        control(class = "collapsible-tree__file", tabindex = Focus::Sequential) {
            Lucide(icon = lucide::FILE, class = "collapsible-tree__icon")
            text {{name}}
        }
    }
}
