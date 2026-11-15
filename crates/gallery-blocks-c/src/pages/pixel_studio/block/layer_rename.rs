use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::studio::Studio;

/// The inline rename field. It sits over the name at the row's height, opens with the name
/// selected, keeps the new name on Enter or when focus leaves, and gives up on Escape.
#[component]
pub fn LayerRename(studio: Studio, id: u32, name: String) -> impl IntoView {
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
            label = "Layer name",
            class = "ps-layer__rename",
            on:click:stop = move |_| {},
            on:double_click:stop = move |_| {},
            on:key_down = move |ev| match &ev.key {
                Key::Named(NamedKey::Enter) => {
                    ev.prevent_default();
                    ev.stop_propagation();
                    studio.rename(id, draft.get_untracked());
                }
                Key::Named(NamedKey::Escape) => {
                    ev.stop_propagation();
                    studio.renaming.set(None);
                }
                _ => ev.stop_propagation(),
            },
            on:focus_out = move |_| {
                if studio.renaming.get_untracked() == Some(id) {
                    studio.rename(id, draft.get_untracked());
                }
            }
        )
    }
}
