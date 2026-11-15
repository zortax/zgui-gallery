use zgui::prelude::*;
use zgui::{component, view};

use super::shape_view::ShapeViewProps;
use super::studio::Studio;
use super::tree;

/// The page in world units. Every shape is an absolutely placed element in it, painted in
/// stacking order, and the whole layer is drawn through the camera's transform: panning and
/// zooming change one `transform` and lay nothing out again.
#[component]
pub fn World(studio: Studio) -> impl IntoView {
    // Only a change of order or membership rebuilds the list; a drag changes neither.
    let order = Memo::new(move |_| studio.shapes.with(|s| tree::paint_order(s, None)));
    view! {
        box(
            class = "vc-world",
            style:transform = move || Some(studio.camera.get().transform())
        ) {
            for id in move || order.get(), key = |id: &u32| *id {
                ShapeView(studio = studio, id = id)
            }
        }
    }
}
