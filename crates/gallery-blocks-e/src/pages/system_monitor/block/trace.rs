use zgui::canvas::{Brush, ShapeBuilder};
use zgui::elements::kurbo::BezPath;
use zgui::prelude::*;
use zgui::{component, view};

use super::data::HISTORY;

/// One series of a history graph, drawn on a canvas as a line over a faint fill.
///
/// The canvas is one sample wider than its graph, and a keyframe animation slides it left by
/// one sample over each second. Every new reading redraws it one sample along and restarts the
/// slide, so the history scrolls smoothly although the data only changes once a second.
///
/// There is no call that restarts a running CSS animation, but a new `animation-name` starts
/// one from the beginning. So `phase` switches the trace between two keyframes that are the
/// same apart from their names.
#[component]
pub fn Trace(
    /// The samples, oldest first.
    values: Signal<Vec<f64>, LocalStorage>,
    /// The value at the top of the graph.
    max: Signal<f64, LocalStorage>,
    /// Which colour the stylesheet gives it.
    tone: &'static str,
    /// Flips on every reading, which restarts the slide.
    phase: Signal<bool, LocalStorage>,
) -> impl IntoView {
    let canvas = zgui::elements::canvas()
        .class("sysmon-trace__canvas")
        .draw(move |cx| {
            let values = values.get();
            let max = max.get().max(f64::EPSILON);
            let (width, height) = (f64::from(cx.size.width.0), f64::from(cx.size.height.0));
            if width <= 0.0 || height <= 0.0 || values.is_empty() {
                return;
            }
            let step = width / (HISTORY - 1) as f64;
            // A pixel of room top and bottom, so the line's stroke is never cut in half.
            let y = |v: f64| height - 1.0 - (v / max).clamp(0.0, 1.0) * (height - 2.0);
            let mut line = BezPath::new();
            for (i, v) in values.iter().enumerate() {
                let point = (i as f64 * step, y(*v));
                if i == 0 {
                    line.move_to(point)
                } else {
                    line.line_to(point)
                }
            }
            let mut area = line.clone();
            area.line_to(((values.len() - 1) as f64 * step, height));
            area.line_to((0.0, height));
            area.close_path();
            // Both brushes are the element's own `color`, so the theme colours the trace.
            cx.scene.push(
                ShapeBuilder::new(area)
                    .fill(Brush::Inherited { alpha: 0.16 })
                    .build(),
            );
            cx.scene.push(
                ShapeBuilder::new(line)
                    .stroke(Brush::Inherited { alpha: 1.0 }, 1.5)
                    .build(),
            );
        });

    view! {
        box(
            class = "sysmon-trace",
            attr:data-tone = tone,
            attr:data-phase = move || Some(if phase.get() { "a" } else { "b" }.to_owned())
        ) {
            {canvas.into_view()}
        }
    }
}
