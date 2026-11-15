use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_primitives::prelude::{PresenceProps, use_presence};

use super::book::Book;
use super::compare_lane::CompareLaneProps;

/// Compare mode: the sample in up to three families, one above the other, set the same way.
///
/// `Presence` mounts it over the specimen when compare mode comes on and keeps it mounted
/// through its fade out, so the specimen under it is the only thing there the rest of the time.
#[component]
pub fn ComparePanel(book: Book) -> impl IntoView {
    let surface = NodeRef::new();
    let present = Signal::derive_local(move || book.comparing.get());

    view! {
        Presence(present = present, surface = surface) {
            CompareSurface(book = book, surface = surface)
        }
    }
}

/// The lanes, with the state `Presence` gives them: `open`, then `closed` while they fade.
#[component]
fn CompareSurface(book: Book, surface: NodeRef) -> impl IntoView {
    let presence = use_presence();
    let state = move || presence.map(|p| p.state_name().to_owned());

    view! {
        column(class = "fb-compare", node_ref = surface, attr:data-state = state, a11y:label = "Compare") {
            CompareLane(book = book, lane = 0)
            CompareLane(book = book, lane = 1)
            CompareLane(book = book, lane = 2)
        }
    }
}
