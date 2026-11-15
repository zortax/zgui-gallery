use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::files::Files;

/// The context menu of one entry: open, rename, duplicate and delete. The entry itself is
/// the trigger, so a secondary press anywhere on it opens the menu at the pointer.
#[component]
pub fn ItemMenu(files: Files, id: u32, children: Children) -> impl IntoView {
    let act = move |action: fn(Files, u32)| UnsyncCallback::new(move |()| action(files, id));

    view! {
        ContextMenu {
            ContextMenuTrigger(class = "explorer-item-trigger") {{children.into_view_once()}}
            ContextMenuContent {
                MenuItem(on_select = act(Files::activate), shortcut = "Enter") {
                    Lucide(icon = lucide::FOLDER_OPEN)
                    "Open"
                }
                MenuItem(on_select = act(|f, id| f.renaming.set(Some(id))), shortcut = "F2") {
                    Lucide(icon = lucide::PENCIL)
                    "Rename"
                }
                MenuItem(on_select = act(Files::duplicate)) {
                    Lucide(icon = lucide::COPY)
                    "Duplicate"
                }
                MenuSeparator()
                MenuItem(destructive = true, on_select = act(Files::delete), shortcut = "Del") {
                    Lucide(icon = lucide::TRASH_2)
                    "Delete"
                }
            }
        }
    }
}
