use zgui::prelude::*;
use zgui::{component, view};

use super::placed::{Placed, px};
use super::studio::Studio;

/// The outline of the layer under the pointer, or of the row hovered in the layers panel. It
/// is hidden for a selected layer, which has its own box, and while a drag lasts.
#[component]
pub fn HoverOutline(studio: Studio) -> impl IntoView {
    let placed = move || {
        let id = studio.hover.get()?;
        if studio.is_selected(id) || studio.drag.get().is_some() {
            return None;
        }
        let (rect, rotation) = studio.outline(id)?;
        Some(Placed {
            rect: studio.camera.get().screen_rect(rect),
            rotation,
        })
    };
    view! {
        box(
            class = "vc-hover",
            attr:data-shown = move || placed().map(|_| "true".to_owned()),
            style:left = move || placed().and_then(|p| px(p.rect.x)),
            style:top = move || placed().and_then(|p| px(p.rect.y)),
            style:width = move || placed().and_then(|p| px(p.rect.w)),
            style:height = move || placed().and_then(|p| px(p.rect.h)),
            style:transform = move || placed().and_then(Placed::transform)
        )
    }
}
