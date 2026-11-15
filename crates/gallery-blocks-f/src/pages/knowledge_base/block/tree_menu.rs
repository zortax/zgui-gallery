use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::kb::{Entry, Kb};

/// The context menu of a tree row. The row is the trigger, so a secondary press anywhere on it
/// opens the menu at the pointer.
#[component]
pub fn TreeMenu(
    kb: Kb,
    entry: Entry,
    #[prop(into, optional)] class: Classes,
    #[prop(attrs)] attrs: Attrs,
    children: Children,
) -> impl IntoView {
    let act = move |action: fn(Kb, Entry)| UnsyncCallback::new(move |()| action(kb, entry));
    let is_note = matches!(entry, Entry::Note(_));

    view! {
        ContextMenu {
            ContextMenuTrigger(class = class, {..attrs}) {{children.into_view_once()}}
            ContextMenuContent {
                if move || is_note {
                    MenuItem(on_select = act(|kb, e| kb.activate(e, false)), shortcut = "Enter") {
                        Lucide(icon = lucide::FILE_TEXT)
                        "Open"
                    }
                    MenuItem(on_select = act(|kb, e| kb.activate(e, true)), shortcut = "Ctrl+Enter") {
                        Lucide(icon = lucide::PANEL_RIGHT)
                        "Open in new tab"
                    }
                    MenuItem(on_select = act(|kb, e| if let Entry::Note(id) = e { kb.reveal_in_graph(id) })) {
                        Lucide(icon = lucide::WAYPOINTS)
                        "Show in graph"
                    }
                } else {
                    MenuItem(on_select = act(|kb, e| if let Entry::Folder(id) = e { kb.new_note_in(Some(id)) })) {
                        Lucide(icon = lucide::SQUARE_PEN)
                        "New note here"
                    }
                }
                MenuSeparator()
                MenuItem(on_select = act(|kb, e| kb.renaming.set(Some(e))), shortcut = "F2") {
                    Lucide(icon = lucide::PENCIL)
                    "Rename"
                }
            }
        }
    }
}
