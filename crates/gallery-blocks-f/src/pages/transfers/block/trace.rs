use zgui::canvas::{Brush, ShapeBuilder};
use zgui::elements::kurbo::BezPath;
use zgui::prelude::*;
use zgui::reactive::Memo;
use zgui::{component, view};

use super::data::HISTORY;

/// One series of the speed graph, drawn on a canvas as a line over a faint fill.
///
/// The canvas is built once; its draw closure reads two memos, so it redraws when the samples
/// or the scale change and at no other time. It is one sample wider than the graph, and a
/// keyframe animation slides it left by one sample over each second, so the history scrolls
/// smoothly although the data changes once a second. A new `animation-name` restarts a running
/// animation, so `phase` switches the trace between two keyframes that differ only in name.
#[component]
pub fn Trace(
    /// The samples, oldest first, in bytes per second.
    values: Memo<Vec<f64>>,
    /// The rate at the top of the graph.
    ceiling: Memo<f64>,
    /// Which colour the stylesheet gives it.
    tone: &'static str,
    /// Flips with every second, which restarts the slide.
    phase: Signal<bool, LocalStorage>,
) -> impl IntoView {
    let canvas = zgui::elements::canvas()
        .class("xfer-trace__canvas")
        .draw(move |cx| {
            let (width, height) = (f64::from(cx.size.width.0), f64::from(cx.size.height.0));
            let max = ceiling.get().max(1.0);
            let mut line = BezPath::new();
            let mut area = BezPath::new();
            values.with(|values| {
                if width <= 0.0 || height <= 0.0 || values.is_empty() {
                    return;
                }
                let step = width / (HISTORY - 1) as f64;
                // A pixel of room top and bottom, so the stroke is never cut in half.
                let y = |v: f64| height - 1.0 - (v / max).clamp(0.0, 1.0) * (height - 2.0);
                for (i, v) in values.iter().enumerate() {
                    let point = (i as f64 * step, y(*v));
                    if i == 0 {
                        line.move_to(point);
                    } else {
                        line.line_to(point);
                    }
                }
                area = line.clone();
                area.line_to(((values.len() - 1) as f64 * step, height));
                area.line_to((0.0, height));
                area.close_path();
            });
            // In the element's own colour, which the stylesheet sets.
            cx.scene.push(
                ShapeBuilder::new(area)
                    .fill(Brush::Inherited { alpha: 0.18 })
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
            class = "xfer-trace",
            attr:data-tone = tone,
            attr:data-phase = move || Some(if phase.get() { "a" } else { "b" }.to_owned())
        ) {
            {canvas.into_view()}
        }
    }
}
