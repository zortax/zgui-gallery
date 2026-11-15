use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::export::copy;
use super::schema::Entry;
use super::workbench::Workbench;

/// Puts the node's name on the clipboard, as it would be typed into a query.
pub fn copy_name(entry: &Entry, toasts: Option<ToastQueue>) {
    copy(
        entry.insert.clone(),
        "Name copied".into(),
        entry.insert.clone(),
        toasts,
    );
}

/// The context menu of the explorer. One menu serves every row: a secondary press selects its
/// row first, so the menu acts on the selected node. What does not apply is disabled.
#[component]
pub fn TreeMenu(bench: Workbench) -> impl IntoView {
    let tree = bench.tree;
    let toasts = use_toaster();
    let selected = move || tree.selected.get().map(|s| tree.entry(s));
    let not_relation = Signal::derive_local(move || !selected().is_some_and(|e| e.is_relation()));
    let not_named = Signal::derive_local(move || !selected().is_some_and(|e| e.inserts()));

    view! {
        MenuItem(
            disabled = not_relation,
            on_select = UnsyncCallback::new(move |()| {
                if let Some(entry) = selected().filter(Entry::is_relation) {
                    bench.select_top(&entry.insert);
                }
            })
        ) {
            Lucide(icon = lucide::TABLE_2)
            "Select top 100"
        }
        MenuItem(
            disabled = not_named,
            shortcut = "Enter",
            on_select = UnsyncCallback::new(move |()| {
                if let Some(entry) = selected() {
                    bench.insert(&entry.insert);
                }
            })
        ) {
            Lucide(icon = lucide::TEXT_CURSOR_INPUT)
            "Insert into console"
        }
        MenuSeparator()
        MenuItem(
            shortcut = "Ctrl+C",
            on_select = UnsyncCallback::new(move |()| {
                if let Some(entry) = selected() {
                    copy_name(&entry, toasts);
                }
            })
        ) {
            Lucide(icon = lucide::COPY)
            "Copy name"
        }
    }
}
