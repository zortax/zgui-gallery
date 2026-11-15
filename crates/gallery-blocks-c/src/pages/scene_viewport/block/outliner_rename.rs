use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::editor::Editor;

/// The inline rename field. It lies over the name at the row's height, opens with the name
/// selected, keeps the new name on Enter or when focus leaves, and gives up on Escape; then the
/// focus goes back to the tree.
#[component]
pub fn OutlinerRename(editor: Editor, id: u32, name: String, list: NodeRef) -> impl IntoView {
    let draft = RwSignal::new_local(name);
    let field = NodeRef::new();
    let focus = RenderEffect::new(move |_| {
        if field.get().is_some() {
            field.focus();
            field.select_all();
        }
    });
    on_cleanup_local(move || drop(focus));

    view! {
        Input(
            node_ref = field,
            value = draft,
            label = "Object name",
            class = "sv-row__rename",
            on:pointer_down:stop = move |_| {},
            on:double_click:stop = move |_| {},
            on:key_down = move |ev| match &ev.key {
                Key::Named(NamedKey::Enter) => {
                    ev.prevent_default();
                    ev.stop_propagation();
                    editor.rename(id, draft.get_untracked());
                    list.focus();
                }
                Key::Named(NamedKey::Escape) => {
                    ev.stop_propagation();
                    editor.renaming.set(None);
                    list.focus();
                }
                _ => ev.stop_propagation(),
            },
            on:focus_out = move |_| {
                if editor.renaming.get_untracked() == Some(id) {
                    editor.rename(id, draft.get_untracked());
                }
            }
        )
    }
}
