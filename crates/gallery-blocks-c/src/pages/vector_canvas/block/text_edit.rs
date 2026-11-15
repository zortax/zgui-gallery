use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::studio::Studio;

/// Typing into a text layer, in place. The field lies exactly over the text in the layer's
/// own type, so the words do not move when editing starts. Escape or leaving the field keeps
/// what was typed; a layer left empty is removed.
#[component]
pub fn TextEdit(studio: Studio, id: u32) -> impl IntoView {
    let start = studio
        .shape_untracked(id)
        .and_then(|s| s.text)
        .map(|t| t.content)
        .unwrap_or_default();
    let draft = RwSignal::new_local(start);
    let field = NodeRef::new();
    let focus = RenderEffect::new(move |_| {
        if field.get().is_some() {
            field.focus();
            field.select_all();
        }
    });
    on_cleanup_local(move || drop(focus));
    let finish = move || {
        if studio.editing.get_untracked() == Some(id) {
            studio.finish_text(id, draft.get_untracked());
        }
    };

    view! {
        Textarea(
            node_ref = field,
            value = draft,
            label = "Text",
            class = "vc-text-edit",
            on:pointer_down:stop = move |_| {},
            on:key_down = move |ev| {
                if ev.key == Key::Named(NamedKey::Escape) {
                    ev.prevent_default();
                    finish();
                }
                ev.stop_propagation();
            },
            on:focus_out = move |_| finish()
        )
    }
}
