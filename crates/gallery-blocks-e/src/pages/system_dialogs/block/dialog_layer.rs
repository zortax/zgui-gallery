use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_primitives::prelude::{FocusScopeProps, PresenceProps, use_presence};

use super::dialog_body::DialogBodyProps;
use super::dialogs::Dialogs;
use super::kind::{Kind, Place};

/// One dialog's place in the page: a scrim over the editor and the dialog centred on it.
///
/// `Presence` mounts it when it opens and keeps it mounted through its exit animation, so it
/// comes and goes with the same keyframes every surface uses. While it is up, a modal
/// `FocusScope` keeps Tab inside it; it moves the focus in as it goes up, and gives it back
/// to the launcher button that opened it as it is released.
#[component]
pub fn DialogLayer(dialogs: Dialogs, kind: Kind) -> impl IntoView {
    let layer = NodeRef::new();
    let present = Signal::derive_local(move || dialogs.in_page(kind));

    view! {
        Presence(present = present, surface = layer) {
            LayerSurface(dialogs = dialogs, kind = kind, layer = layer, open = present)
        }
    }
}

/// The scrim and the dialog, with the state `Presence` gives them: `open`, then `closed`
/// while they animate out.
#[component]
fn LayerSurface(
    dialogs: Dialogs,
    kind: Kind,
    layer: NodeRef,
    open: Signal<bool, LocalStorage>,
) -> impl IntoView {
    let presence = use_presence();
    let state = move || presence.map(|p| p.state_name().to_owned());
    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        if matches!(ev.key, Key::Named(NamedKey::Escape)) {
            dialogs.escape(kind);
            ev.prevent_default();
            ev.stop_propagation();
        }
    };

    view! {
        box(class = "sd-layer", node_ref = layer, attr:data-state = state) {
            FocusScope(trapped = open, options = FocusTrapOptions::MODAL, class = "sd-layer__scope") {
                column(
                    class = "sd-card",
                    attr:data-kind = kind.slug(),
                    a11y:role = {kind.role()},
                    a11y:label = kind.title(),
                    on:key_down = on_key
                ) {
                    DialogBody(dialogs = dialogs, kind = kind, place = Place::Page)
                }
            }
        }
    }
}
