use zgui::prelude::*;
use zgui::{component, view};

use super::active_item::ActiveItem;
use super::editor::Editor;
use super::outline::Row;
use super::outliner_row::{OutlinerRowProps, ROW};

/// The outliner: the scene as a tree of its camera, its sun and its objects.
///
/// The tree is one stop for Tab. Up and Down walk the rows and pick what they show, Left and
/// Right fold and unfold, F2 renames and Enter frames the object in the view; the row the keys
/// are on is named as the tree's active descendant. Rows have one height and are placed by
/// `transform` from their index, so adding, deleting or folding slides them.
#[component]
pub fn Outliner(editor: Editor) -> impl IntoView {
    let rows = Memo::new(move |_| editor.rows());
    let active = ActiveItem::new();
    let list = NodeRef::new();
    let count = move || match editor.objects.with(Vec::len) {
        1 => "1 object".to_owned(),
        n => format!("{n} objects"),
    };

    view! {
        column(class = "sv-outliner") {
            row(class = "sv-pane-head") {
                text(class = "sv-pane-head__title") {"Outliner"}
                text(class = "sv-pane-head__meta") {{move || count()}}
            }
            box(class = "sv-outliner__port") {
                box(
                    node_ref = list,
                    class = "sv-tree",
                    tabindex = Focus::Sequential,
                    style:height = move || Some(format!("{}px", rows.with(Vec::len) as f64 * ROW)),
                    a11y:role = {Role::Tree},
                    a11y:label = "Outliner",
                    a11y:active_descendant = move || active.id(),
                    on:key_down = move |ev| {
                        let handled = match &ev.key {
                            Key::Named(NamedKey::ArrowUp) => { editor.step_row(-1); true }
                            Key::Named(NamedKey::ArrowDown) => { editor.step_row(1); true }
                            Key::Named(NamedKey::ArrowLeft) => { editor.sideways(false); true }
                            Key::Named(NamedKey::ArrowRight) => { editor.sideways(true); true }
                            Key::Named(NamedKey::Home) => { editor.step_row(-100); true }
                            Key::Named(NamedKey::End) => { editor.step_row(100); true }
                            Key::Named(NamedKey::Enter) => { editor.frame_selected(); true }
                            Key::Named(NamedKey::F2) => match editor.cursor.get_untracked() {
                                Row::Object(id) => { editor.renaming.set(Some(id)); true }
                                _ => false,
                            },
                            _ => false,
                        };
                        if handled {
                            ev.prevent_default();
                            ev.stop_propagation();
                        }
                    }
                ) {
                    for row in move || rows.get(), key = |r: &Row| *r {
                        OutlinerRow(
                            editor = editor,
                            row = row,
                            rows = rows,
                            active = active,
                            list = list
                        )
                    }
                }
            }
        }
    }
}
