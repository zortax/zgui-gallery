use zgui::prelude::*;
use zgui::{component, view};

use super::pointer::flag;
use super::sprite::SIZE;
use super::studio::{Drag, Studio};

/// The brush's footprint under the pointer, as an outline over the pixels it would paint, and
/// its mirror image when mirroring is on. It is placed with `transform`, so following the
/// pointer lays nothing out.
#[component]
pub fn BrushCursor(studio: Studio, mirrored: bool) -> impl IntoView {
    let size = move || {
        if studio.effective_tool().uses_brush() {
            i32::from(studio.brush.get())
        } else {
            1
        }
    };
    let shown = move || {
        let panning = studio.spacebar.get() || studio.drag.get() == Some(Drag::Pan);
        let mirror_on = studio.mirror.get() && studio.effective_tool().uses_brush();
        studio.cursor.get().is_some() && !panning && (!mirrored || mirror_on)
    };
    // The footprint's top-left pixel, as `raster::footprint` lays it out.
    let corner = move || {
        let (x, y) = studio.cursor.get()?;
        let s = size();
        let from = -(s - 1) / 2;
        let x = if mirrored {
            SIZE as i32 - 1 - x - from - (s - 1)
        } else {
            x + from
        };
        Some((x, y + from))
    };
    let zoom = move || f64::from(studio.camera.get().zoom);
    let place = move || {
        let (x, y) = corner()?;
        Some(format!(
            "translate({}px, {}px)",
            f64::from(x) * zoom(),
            f64::from(y) * zoom()
        ))
    };
    let side = move || Some(format!("{}px", f64::from(size()) * zoom()));

    view! {
        box(
            class = "ps-brush",
            attr:data-shown = move || flag(shown()),
            attr:data-mirror = flag(mirrored),
            style:transform = place,
            style:width = side,
            style:height = side,
            a11y:hidden = true
        )
    }
}
