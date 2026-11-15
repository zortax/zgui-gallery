use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::keymap::Keymap;
use super::model::Source;

/// The context menu of the active row. Items that do not apply to it are disabled rather than
/// left out, so the menu has the same shape for every row.
#[component]
pub fn RowMenu(keymap: Keymap) -> impl IntoView {
    let row = move || keymap.cursor.get().and_then(|id| keymap.row(id));
    let act = move |action: fn(Keymap, u32)| {
        UnsyncCallback::new(move |()| {
            if let Some(id) = keymap.cursor.get_untracked() {
                action(keymap, id);
            }
        })
    };
    let unbound = Signal::derive_local(move || row().is_none_or(|r| r.chord.is_none()));
    let default = Signal::derive_local(move || row().is_none_or(|r| r.source == Source::Default));
    let none = Signal::derive_local(move || row().is_none());

    view! {
        MenuItem(on_select = act(Keymap::begin_edit), disabled = none, shortcut = "Enter") {
            Lucide(icon = lucide::PENCIL)
            "Change Keybinding"
        }
        MenuItem(on_select = act(Keymap::show_same), disabled = unbound) {
            Lucide(icon = lucide::LIST_FILTER)
            "Show Same Keybindings"
        }
        MenuItem(on_select = act(Keymap::copy_id), disabled = none, shortcut = "Ctrl+C") {
            Lucide(icon = lucide::COPY)
            "Copy Command ID"
        }
        MenuSeparator()
        MenuItem(on_select = act(Keymap::reset), disabled = default) {
            Lucide(icon = lucide::ROTATE_CCW)
            "Reset Keybinding"
        }
        MenuItem(destructive = true, on_select = act(Keymap::remove), disabled = unbound, shortcut = "Del") {
            Lucide(icon = lucide::TRASH_2)
            "Remove Keybinding"
        }
    }
}
