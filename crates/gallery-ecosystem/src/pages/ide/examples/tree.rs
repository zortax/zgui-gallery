//! The project tree: folders are collapsibles, files open a tab.

use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::state::Ide;
use super::workspace::{Entry, TREE, icon_for};

/// The explorer at the left.
#[component]
pub fn FileTree(ide: Ide) -> impl IntoView {
    view! {
        column(class = "ide-tree", a11y:role = Role::Tree, a11y:label = "Files") {
            row(class = "ide-tree__header") {
                text {"Explorer"}
                spacer()
                Lucide(icon = lucide::LIST_TREE, size = IconSize::Sm)
            }
            ScrollArea(class = "ide-tree__scroll", label = "Files") {
                column(class = "ide-tree__list") {
                    Collapsible(default_open = true) {
                        CollapsibleTrigger(class = "ide-tree__row ide-tree__root") {
                            Lucide(
                                icon = lucide::CHEVRON_RIGHT,
                                size = IconSize::Sm,
                                class = "ide-tree__chevron"
                            )
                            text {"calc"}
                        }
                        CollapsibleContent {
                            TreeLevel(ide = ide, entries = TREE, depth = 1)
                        }
                    }
                }
            }
        }
    }
}

/// One level of the tree, indented by `depth`.
#[component]
fn TreeLevel(ide: Ide, entries: &'static [Entry], depth: usize) -> impl IntoView {
    let indent = format!("{}px", 8 + depth * 12);
    entries
        .iter()
        .map(|entry| match entry {
            Entry::Folder(name, children) => {
                let indent = indent.clone();
                let open = depth < 2 && *name != ".github";
                AnyView::new(view! {
                    Collapsible(default_open = open) {
                        CollapsibleTrigger(
                            class = "ide-tree__row",
                            style:padding-left = Some(indent)
                        ) {
                            Lucide(
                                icon = lucide::CHEVRON_RIGHT,
                                size = IconSize::Sm,
                                class = "ide-tree__chevron"
                            )
                            Lucide(
                                icon = lucide::FOLDER,
                                size = IconSize::Sm,
                                class = "ide-tree__folder"
                            )
                            text {{*name}}
                        }
                        CollapsibleContent {
                            TreeLevel(ide = ide, entries = children, depth = depth + 1)
                        }
                    }
                })
            }
            Entry::File(path) => {
                let path: &'static str = path;
                let name = path.rsplit('/').next().unwrap_or(path);
                // Files line up with folder names, past the chevron.
                let indent = format!("{}px", 8 + depth * 12 + 18);
                AnyView::new(view! {
                    control(
                        class = "ide-tree__row ide-tree__file",
                        style:padding-left = Some(indent),
                        tabindex = Focus::Sequential,
                        a11y:role = Role::TreeItem,
                        a11y:label = name,
                        attr:data-active = move || {
                            (ide.active.get() == Some(path)).then(|| "true".to_owned())
                        },
                        attr:data-kind = path.rsplit('.').next().map(str::to_owned),
                        on:click = move |_| ide.open_file(path)
                    ) {
                        Lucide(icon = icon_for(path), size = IconSize::Sm, class = "ide-file-icon")
                        text(class = "ide-tree__name") {{name}}
                        // Always there and faded in, so an edit never narrows the name.
                        box(
                            class = "ide-dot ide-tree__dot",
                            attr:data-dirty = move || ide.is_dirty(path).then(|| "true".to_owned())
                        ) {}
                    }
                })
            }
        })
        .collect::<Vec<_>>()
}
