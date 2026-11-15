use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::lab::Lab;

/// The inline rename field. It sits where the name was, at the row's height, opens with the
/// name selected, keeps the new name on Enter or when focus leaves, and
/// gives up on Escape.
#[component]
pub fn RenameField(lab: Lab, id: u32, name: String) -> impl IntoView {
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
            label = "Swatch name",
            class = "lab-swatch__rename",
            on:click:stop = move |_| {},
            on:key_down = move |ev| match &ev.key {
                Key::Named(NamedKey::Enter) => {
                    ev.prevent_default();
                    ev.stop_propagation();
                    lab.rename(id, draft.get_untracked());
                }
                Key::Named(NamedKey::Escape) => {
                    ev.stop_propagation();
                    lab.renaming.set(None);
                }
                _ => ev.stop_propagation(),
            },
            on:focus_out = move |_| {
                if lab.renaming.get_untracked() == Some(id) {
                    lab.rename(id, draft.get_untracked());
                }
            }
        )
    }
}
