use zgui::canvas::{Brush, ShapeBuilder};
use zgui::elements::kurbo::BezPath;
use zgui::prelude::*;
use zgui::{component, view};

use super::placed::px;
use super::studio::Studio;

/// The distances between numbered ticks a ruler picks from, in world units.
const STEPS: [f64; 13] = [
    1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0, 5000.0, 10000.0,
];

/// The numbered step for a zoom: the first that leaves room for a label.
fn step_for(zoom: f64) -> f64 {
    STEPS
        .into_iter()
        .find(|s| s * zoom >= 56.0)
        .unwrap_or(10000.0)
}

/// A ruler along the top (`across`) or the left of the canvas. Its ticks are drawn by a
/// `canvas`, which redraws when the view moves; its numbers are elements laid over them,
/// because a canvas draws no text. The selection's extent is shaded on it, and a hairline
/// follows the pointer.
#[component]
pub fn Ruler(studio: Studio, across: bool) -> impl IntoView {
    // Where world zero sits along the ruler, and how many pixels a world unit is.
    let axis = move || {
        let c = studio.camera.get();
        (if across { c.x } else { c.y }, c.zoom)
    };
    let length = move || {
        let (w, h) = studio.viewport.get();
        if across { w } else { h }
    };
    let ticks = zgui::elements::canvas()
        .class("vc-ruler__ticks")
        .draw(move |cx| {
            let (origin, zoom) = axis();
            let (w, h) = (f64::from(cx.size.width.0), f64::from(cx.size.height.0));
            let (along, depth) = if across { (w, h) } else { (h, w) };
            let minor = step_for(zoom) / 5.0;
            let first = (-origin / zoom / minor).floor() as i64;
            let last = ((along - origin) / zoom / minor).ceil() as i64;
            let mut path = BezPath::new();
            for k in first..=last {
                let at = (k as f64 * minor * zoom + origin).round() + 0.5;
                let reach = if k % 5 == 0 { 0.5 } else { 0.25 };
                let (a, b) = (depth * (1.0 - reach), depth);
                if across {
                    path.move_to((at, a));
                    path.line_to((at, b));
                } else {
                    path.move_to((a, at));
                    path.line_to((b, at));
                }
            }
            cx.scene.push(
                ShapeBuilder::new(path)
                    .stroke(Brush::Inherited { alpha: 0.55 }, 1.0)
                    .build(),
            );
        })
        .into_view();
    let labels = move || {
        let (origin, zoom) = axis();
        let step = step_for(zoom);
        let first = (-origin / zoom / step).floor() as i64;
        let last = ((length() - origin) / zoom / step).ceil() as i64;
        (first..=last)
            .map(|k| {
                let value = k as f64 * step;
                let at = value * zoom + origin;
                view! {
                    text(
                        class = "vc-ruler__label",
                        style:transform = Some(if across {
                            format!("translateX({:.1}px)", at + 3.0)
                        } else {
                            format!("translateY({:.1}px) rotate(-90deg)", at - 3.0)
                        })
                    ) {{format!("{value:.0}")}}
                }
                .into_view()
            })
            .collect::<Vec<_>>()
    };
    let band = move || {
        let b = studio.selection_bounds()?;
        let (origin, zoom) = axis();
        let (start, size) = if across { (b.x, b.w) } else { (b.y, b.h) };
        Some((start * zoom + origin, size * zoom))
    };
    let hair = move || {
        let (x, y) = studio.cursor.get()?;
        let (origin, zoom) = axis();
        Some((if across { x } else { y }) * zoom + origin)
    };
    // The band runs along the ruler: left and width across, top and height down.
    let band_at = move |pick: fn((f64, f64)) -> f64, on_axis: bool| {
        move || {
            (on_axis == across)
                .then(|| band().map(pick))
                .flatten()
                .and_then(px)
        }
    };

    view! {
        box(
            class = "vc-ruler",
            attr:data-axis = if across { "x" } else { "y" },
            a11y:hidden = true
        ) {
            {ticks}
            box(
                class = "vc-ruler__band",
                attr:data-shown = move || band().map(|_| "true".to_owned()),
                style:left = band_at(|b| b.0, true),
                style:width = band_at(|b| b.1, true),
                style:top = band_at(|b| b.0, false),
                style:height = band_at(|b| b.1, false)
            )
            box(class = "vc-ruler__labels") {
                {move || labels()}
            }
            box(
                class = "vc-ruler__hair",
                attr:data-shown = move || hair().map(|_| "true".to_owned()),
                style:transform = move || hair().map(|at| if across {
                    format!("translateX({at:.1}px)")
                } else {
                    format!("translateY({at:.1}px)")
                })
            )
        }
    }
}
