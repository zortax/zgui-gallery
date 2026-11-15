use zgui::prelude::*;
use zgui::{component, view};

use super::placed::{Placed, px};
use super::studio::Studio;

/// The outline of one selected layer, turned with it.
#[component]
pub fn PickedOutline(studio: Studio, id: u32) -> impl IntoView {
    let placed = move || {
        let (rect, rotation) = studio.outline(id)?;
        Some(Placed {
            rect: studio.camera.get().screen_rect(rect),
            rotation,
        })
    };
    view! {
        box(
            class = "vc-picked",
            style:left = move || placed().and_then(|p| px(p.rect.x)),
            style:top = move || placed().and_then(|p| px(p.rect.y)),
            style:width = move || placed().and_then(|p| px(p.rect.w)),
            style:height = move || placed().and_then(|p| px(p.rect.h)),
            style:transform = move || placed().and_then(Placed::transform)
        )
    }
}
