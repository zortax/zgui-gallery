use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::Entry;
use super::files::Files;

/// One folder of the tree and, folded under it, the folders it holds. The component renders
/// itself for each subfolder, so it returns an `AnyView` to give the recursion a named type.
#[component]
pub fn FolderNode(files: Files, id: u32, depth: usize) -> AnyView {
    // A folder unfolds whenever the open folder is somewhere inside it.
    let open = RwSignal::new_local(false);
    let reveal = RenderEffect::new(move |_| {
        let current = files.current.get();
        if current != id && files.path(current).iter().any(|e| e.id == id) {
            open.set(true);
        }
    });
    on_cleanup_local(move || drop(reveal));

    let subfolders = move || files.subfolders(id);
    let has_children = move || !subfolders().is_empty();
    let current = move || files.current.get() == id;
    let icon = Signal::derive_local(move || {
        if open.get() && has_children() {
            lucide::FOLDER_OPEN
        } else {
            lucide::FOLDER
        }
    });
    let name = move || files.entry(id).map(|e| e.name).unwrap_or_default();
    let indent = format!("calc({depth} * var(--zui-space-lg))");

    AnyView::new(view! {
        Collapsible(open = open, class = "explorer-node") {
            row(
                class = "explorer-node__row",
                attr:data-current = move || current().then(|| "true".to_owned()),
                style:padding-left = Some(indent)
            ) {
                if move || has_children() {
                    CollapsibleTrigger(
                        class = "explorer-node__toggle",
                        a11y:label = "Show subfolders"
                    ) {
                        Lucide(icon = lucide::CHEVRON_RIGHT, size = IconSize::Sm)
                    }
                } else {
                    box(class = "explorer-node__spacer")
                }
                control(
                    class = "explorer-node__label",
                    tabindex = Focus::Sequential,
                    a11y:role = {Role::TreeItem},
                    a11y:selected = move || current(),
                    on:click = move |_| files.open(id)
                ) {
                    Lucide(icon = icon, size = IconSize::Sm, class = "explorer-node__icon")
                    text(class = "explorer-node__name") {{move || name()}}
                }
            }
            CollapsibleContent {
                for child in move || subfolders(), key = |e: &Entry| e.id {
                    FolderNode(files = files, id = child.id, depth = depth + 1)
                }
            }
        }
    })
}
