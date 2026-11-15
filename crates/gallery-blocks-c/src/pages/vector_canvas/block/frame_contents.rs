use zgui::prelude::*;
use zgui::{component, view};

use super::placed::px;
use super::shape::Shape;
use super::shape_view::ShapeViewProps;
use super::studio::Studio;
use super::tree;

/// The width of a frame's border, which its contents are placed inside.
fn border(frame: &Shape) -> f64 {
    frame.stroke.map_or(0.0, |_| frame.stroke_width)
}

/// What a frame holds, inside the frame's element, which clips it with `overflow: hidden`.
/// Every layer keeps its place in world units: this layer is moved back by the frame's corner
/// (and its border), and turned back by the frame's rotation about the frame's centre.
#[component]
pub fn FrameContents(studio: Studio, id: u32) -> impl IntoView {
    let order = Memo::new(move |_| studio.shapes.with(|s| tree::paint_order(s, Some(id))));
    let frame = Memo::new(move |_| studio.shape(id));
    let read =
        move |f: fn(&Shape) -> Option<String>| move || frame.with(|s| s.as_ref().and_then(f));
    view! {
        box(
            class = "vc-shape__contents",
            style:left = read(|s| px(-s.rect.x - border(s))),
            style:top = read(|s| px(-s.rect.y - border(s))),
            style:transform-origin = read(|s| {
                let (cx, cy) = s.rect.centre();
                (s.rotation != 0.0).then(|| format!("{cx:.2}px {cy:.2}px"))
            }),
            style:transform = read(|s| (s.rotation != 0.0).then(|| format!("rotate({:.3}deg)", -s.rotation)))
        ) {
            for id in move || order.get(), key = |id: &u32| *id {
                ShapeView(studio = studio, id = id)
            }
        }
    }
}
