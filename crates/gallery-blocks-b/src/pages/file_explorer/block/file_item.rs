use zgui::prelude::*;
use zgui::{component, view};

use super::data::{Entry, format_size};
use super::file_icon::FileIconProps;
use super::file_name::FileNameProps;
use super::files::{Files, Layout};
use super::item_menu::ItemMenuProps;

/// One entry of the open folder, as a tile or a row. A press selects it, a double press opens
/// it, and a secondary press opens its context menu.
#[component]
pub fn FileItem(files: Files, entry: Entry) -> impl IntoView {
    let id = entry.id;
    let selected = move || files.selected.get() == Some(id);
    let size = if entry.is_folder() {
        let count = files
            .entries
            .with_untracked(|all| all.iter().filter(|e| e.parent == Some(id)).count());
        if count == 1 {
            "1 item".to_owned()
        } else {
            format!("{count} items")
        }
    } else {
        format_size(entry.size)
    };
    let size = StoredValue::new_local(size);

    view! {
        ItemMenu(files = files, id = id) {
            control(
                class = "explorer-item",
                attr:data-kind = entry.kind.key(),
                attr:data-selected = move || selected().then(|| "true".to_owned()),
                a11y:role = {Role::ListItem},
                a11y:label = entry.name.clone(),
                a11y:selected = move || selected(),
                on:click:stop = move |_| files.selected.set(Some(id)),
                on:double_click = move |_| files.activate(id),
                on:pointer_down = move |ev| {
                    // A secondary press selects too, so the menu acts on what it points at.
                    if ev.button == Some(PointerButton::Secondary) {
                        files.selected.set(Some(id));
                    }
                }
            ) {
                FileIcon(kind = entry.kind)
                FileName(files = files, id = id, name = entry.name.clone())
                if move || files.layout.get() == Layout::List {
                    text(class = "explorer-item__kind") {{entry.kind.describe()}}
                    text(class = "explorer-item__size") {{size.get_value()}}
                    text(class = "explorer-item__date") {{entry.modified}}
                } else {
                    text(class = "explorer-item__size") {{size.get_value()}}
                }
            }
        }
    }
}
