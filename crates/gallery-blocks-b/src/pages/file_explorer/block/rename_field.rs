use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::files::Files;

/// The rename field: it opens with the name selected, Enter keeps the new name and Escape or
/// leaving the field puts the old one back.
#[component]
pub fn RenameField(files: Files, id: u32, name: String) -> impl IntoView {
    let draft = RwSignal::new_local(name);
    let field = NodeRef::new();
    // Once the field exists, it takes the focus with the whole name selected.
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
            label = "New name",
            class = "explorer-item__rename",
            on:click:stop = move |_| {},
            on:double_click:stop = move |_| {},
            on:key_down = move |ev| match &ev.key {
                Key::Named(NamedKey::Enter) => {
                    ev.prevent_default();
                    ev.stop_propagation();
                    files.rename(id, draft.get_untracked());
                }
                Key::Named(NamedKey::Escape) => {
                    ev.stop_propagation();
                    files.renaming.set(None);
                }
                _ => ev.stop_propagation(),
            },
            on:focus_out = move |_| {
                if files.renaming.get_untracked() == Some(id) {
                    files.renaming.set(None);
                }
            }
        )
    }
}
