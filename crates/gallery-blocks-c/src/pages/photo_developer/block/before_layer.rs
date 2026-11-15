use zgui::prelude::*;
use zgui::{component, view};

use super::darkroom::Darkroom;
use super::placement::Rect;

/// The photo as shot, over the developed one and cut off at the divider. `clip-path` is not
/// drawn by the engine, so the cut is a box with `overflow: hidden` whose width is the
/// divider's position; the photo inside keeps the sheet's size, so it lines up exactly.
#[component]
pub fn BeforeLayer(room: Darkroom) -> impl IntoView {
    let sheet_px = move |pick: fn(Rect) -> f64| move || Rect::px(pick(room.placement.get().sheet));
    view! {
        box(
            class = "pd-before",
            attr:data-shown = move || room.compare.get().then(|| "true".to_owned()),
            style:width = move || Some(format!("{:.3}%", room.split.get() * 100.0)),
            a11y:hidden = true
        ) {
            box(
                class = "pd-sheet",
                style:left = sheet_px(|r| r.x),
                style:top = sheet_px(|r| r.y),
                style:width = sheet_px(|r| r.w),
                style:height = sheet_px(|r| r.h)
            ) {
                image(
                    src = move || Some(room.photo().image.to_owned()),
                    class = "pd-before__image"
                )
            }
        }
    }
}
