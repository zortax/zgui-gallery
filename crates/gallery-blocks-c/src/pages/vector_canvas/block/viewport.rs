use zgui::prelude::*;
use zgui::{component, view};

use super::ruler::RulerProps;
use super::stage::StageProps;
use super::studio::Studio;

/// The canvas between the panels: a corner, a ruler along the top, a ruler down the left and
/// the stage. The rulers can be turned off from the page panel, which gives their room back
/// to the stage.
#[component]
pub fn Viewport(studio: Studio, stage: NodeRef) -> impl IntoView {
    view! {
        box(
            class = "vc-viewport",
            attr:data-rulers = move || studio.rulers.get().then(|| "true".to_owned())
        ) {
            box(class = "vc-ruler-corner")
            Ruler(studio = studio, across = true)
            Ruler(studio = studio, across = false)
            Stage(studio = studio, node = stage)
        }
    }
}
