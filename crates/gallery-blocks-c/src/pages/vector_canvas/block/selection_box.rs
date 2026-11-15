use zgui::prelude::*;
use zgui::{component, view};

use super::handle::HandleProps;
use super::placed::{Placed, px};
use super::rotate_handle::RotateHandleProps;
use super::shape::Kind;
use super::studio::{Drag, Studio};

/// The eight resize handles, as which side of the box each one is on.
const SIDES: [(f64, f64); 8] = [
    (-1.0, -1.0),
    (0.0, -1.0),
    (1.0, -1.0),
    (1.0, 0.0),
    (1.0, 1.0),
    (0.0, 1.0),
    (-1.0, 1.0),
    (-1.0, 0.0),
];

/// The selection's box in screen pixels, turned with a single rotated shape. Its handles are
/// children of the box, so they turn with it, and they are sized in screen pixels, so they
/// keep their size at any zoom. Under the box sits a pill with the selection's size, or its
/// angle while it turns.
#[component]
pub fn SelectionBox(studio: Studio, stage: NodeRef) -> impl IntoView {
    let placed = move || {
        let (rect, rotation) = studio.selection_frame()?;
        Some(Placed {
            rect: studio.camera.get().screen_rect(rect),
            rotation,
        })
    };
    // The pill reads the size, or the angle while one shape is being turned.
    let size = move || {
        let (rect, rotation) = studio.selection_frame()?;
        let bounds = studio.camera.get().screen_rect(studio.selection_bounds()?);
        // A group is always upright, its children turned instead, so it has no angle to show.
        let turning = studio.drag.get() == Some(Drag::Rotate)
            && studio.single().is_some_and(|s| s.kind != Kind::Group);
        let label = if turning {
            format!("{rotation:.0}°")
        } else {
            format!("{:.0} × {:.0}", rect.w, rect.h)
        };
        Some((label, bounds))
    };
    let handles = SIDES
        .into_iter()
        .map(|side| view! { Handle(studio = studio, stage = stage, side = side) }.into_view())
        .collect::<Vec<_>>();
    let quiet = move || {
        studio.editing.get().is_some()
            || matches!(studio.drag.get(), Some(Drag::Move | Drag::Marquee))
    };

    view! {
        box(
            class = "vc-selection",
            attr:data-shown = move || placed().map(|_| "true".to_owned()),
            attr:data-quiet = move || quiet().then(|| "true".to_owned()),
            style:left = move || placed().and_then(|p| px(p.rect.x)),
            style:top = move || placed().and_then(|p| px(p.rect.y)),
            style:width = move || placed().and_then(|p| px(p.rect.w)),
            style:height = move || placed().and_then(|p| px(p.rect.h)),
            style:transform = move || placed().and_then(Placed::transform)
        ) {
            {handles}
            RotateHandle(studio = studio, stage = stage)
        }
        box(
            class = "vc-size-pill",
            attr:data-shown = move || size().map(|_| "true".to_owned()),
            style:left = move || size().and_then(|(_, b)| px(b.x + b.w / 2.0)),
            style:top = move || size().and_then(|(_, b)| px(b.bottom() + 8.0))
        ) {
            text {{move || size().map(|(label, _)| label).unwrap_or_default()}}
        }
    }
}
