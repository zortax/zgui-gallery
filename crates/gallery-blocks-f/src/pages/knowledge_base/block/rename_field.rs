use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::kb::{Entry, Kb};

/// The field a tree row's name is edited in, the height of the row's own text so the row keeps
/// its size. It opens with the name selected; Enter keeps the new name, and Escape or leaving the
/// field puts the old one back.
#[component]
pub fn RenameField(kb: Kb, entry: Entry, name: String) -> impl IntoView {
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
            label = "New name",
            class = "kb-row__rename",
            on:click:stop = move |_| {},
            on:pointer_down:stop = move |_| {},
            on:key_down = move |ev| match &ev.key {
                Key::Named(NamedKey::Enter) => {
                    ev.prevent_default();
                    ev.stop_propagation();
                    kb.rename(entry, &draft.get_untracked());
                }
                Key::Named(NamedKey::Escape) => {
                    ev.stop_propagation();
                    kb.renaming.set(None);
                    kb.tree.focus();
                }
                _ => ev.stop_propagation(),
            },
            on:focus_out = move |_| {
                if kb.renaming.get_untracked() == Some(entry) {
                    kb.renaming.set(None);
                }
            }
        )
    }
}
