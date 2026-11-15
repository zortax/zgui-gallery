use zgui::canvas::{Brush, ShapeBuilder};
use zgui::elements::kurbo::{BezPath, Point, Stroke};
use zgui::prelude::*;
use zgui::{component, view};

use super::pointer::flag;
use super::synth::Synth;
use super::voice_counter::VoiceCounterProps;

/// An oscilloscope on the output. The engine hands it two cycles of the lowest note each frame,
/// so a held chord stands still and only beats where the unison voices drift. While nothing
/// sounds, the trace lies flat and a hint floats over it.
#[component]
pub fn Scope(synth: Synth) -> impl IntoView {
    let scope = synth.live.scope;
    let canvas = zgui::elements::canvas()
        .class("syn-scope__canvas")
        .draw(move |cx| {
            let (w, h) = (f64::from(cx.size.width.0), f64::from(cx.size.height.0));
            if w <= 0.0 || h <= 0.0 {
                return;
            }
            let mut grid = BezPath::new();
            for q in [0.25, 0.5, 0.75] {
                grid.move_to((0.0, q * h));
                grid.line_to((w, q * h));
                grid.move_to((q * w, 0.0));
                grid.line_to((q * w, h));
            }
            cx.scene.push(
                ShapeBuilder::new(grid)
                    .stroke(Brush::Inherited { alpha: 0.1 }, 1.0)
                    .build(),
            );
            let mut trace = BezPath::new();
            scope.with(|samples| {
                if samples.len() < 2 {
                    trace.move_to((0.0, h / 2.0));
                    trace.line_to((w, h / 2.0));
                    return;
                }
                let last = (samples.len() - 1) as f64;
                for (i, sample) in samples.iter().enumerate() {
                    let y = (f64::from(*sample) * 2.4).clamp(-1.0, 1.0);
                    let at = Point::new(i as f64 / last * w, h / 2.0 - y * (h / 2.0 - 4.0));
                    if i == 0 {
                        trace.move_to(at)
                    } else {
                        trace.line_to(at)
                    }
                }
            });
            // A wide faint stroke under a thin bright one, for a phosphor's glow.
            let glow = Stroke::new(5.0).with_join(zgui::elements::kurbo::Join::Round);
            cx.scene.push(
                ShapeBuilder::new(trace.clone())
                    .stroke_styled(Brush::Inherited { alpha: 0.18 }, glow)
                    .build(),
            );
            cx.scene.push(
                ShapeBuilder::new(trace)
                    .stroke(Brush::Inherited { alpha: 1.0 }, 1.5)
                    .build(),
            );
        });
    let idle = move || scope.with(Vec::is_empty);

    view! {
        column(class = "syn-panel syn-scope", attr:data-accent = "scope") {
            row(class = "syn-head") {
                text(class = "syn-head__title") {"Output"}
                VoiceCounter(synth = synth)
            }
            stack(class = "syn-scope__screen") {
                {canvas}
                text(
                    class = "syn-scope__hint",
                    attr:data-shown = move || flag(idle()),
                    a11y:hidden = true
                ) {
                    "Play a note"
                }
            }
        }
    }
}
