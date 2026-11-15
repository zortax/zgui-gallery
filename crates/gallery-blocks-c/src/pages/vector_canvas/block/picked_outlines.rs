use zgui::prelude::*;
use zgui::{component, view};

use super::picked_outline::PickedOutlineProps;
use super::studio::Studio;

/// With several layers selected, a thin outline around each of them inside the selection's
/// box, turned with the layer.
#[component]
pub fn PickedOutlines(studio: Studio) -> impl IntoView {
    let ids = move || {
        let ids = studio.selection.get();
        if ids.len() > 1 { ids } else { Vec::new() }
    };
    view! {
        for id in move || ids(), key = |id: &u32| *id {
            PickedOutline(studio = studio, id = id)
        }
    }
}
