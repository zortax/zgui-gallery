use zgui::canvas::{Brush, ShapeBuilder};
use zgui::elements::kurbo::{BezPath, Point};
use zgui::prelude::*;
use zgui::{component, view};

use super::dsp;
use super::filter_point::FilterPointProps;
use super::param::Param;
use super::pointer::flag;
use super::synth::Synth;

/// The plot's range, in dB, from its top edge to its bottom edge.
const TOP_DB: f64 = 24.0;
const BOTTOM_DB: f64 = -42.0;

/// The filter's frequency response from 20 Hz to 20 kHz, drawn on a canvas that redraws when
/// the type, the cutoff or the resonance changes. While a note sounds, a line marks where the
/// envelope and the matrix have moved the cutoff; it rides on a full-size layer moved with
/// `translateX`, so it never lays anything out.
#[component]
pub fn FilterResponse(synth: Synth) -> impl IntoView {
    let sound = synth.sound;
    let plot = NodeRef::new();
    let canvas = zgui::elements::canvas()
        .class("syn-response__canvas")
        .draw(move |cx| {
            let (w, h) = (f64::from(cx.size.width.0), f64::from(cx.size.height.0));
            if w <= 0.0 || h <= 0.0 {
                return;
            }
            let (kind, cutoff) = (sound.filter.get(), sound.get(Param::Cutoff));
            let resonance = sound.get(Param::Resonance);
            let y = |db: f64| ((TOP_DB - db) / (TOP_DB - BOTTOM_DB)).clamp(0.0, 1.0) * h;
            let mut grid = BezPath::new();
            for hz in [100.0, 1_000.0, 10_000.0] {
                let x = dsp::frequency_x(hz) * w;
                grid.move_to((x, 0.0));
                grid.line_to((x, h));
            }
            grid.move_to((0.0, y(0.0)));
            grid.line_to((w, y(0.0)));
            cx.scene.push(
                ShapeBuilder::new(grid)
                    .stroke(Brush::Inherited { alpha: 0.14 }, 1.0)
                    .build(),
            );
            let mut curve = BezPath::new();
            for i in 0..=160 {
                let x = f64::from(i) / 160.0;
                let db = dsp::response(kind, cutoff, resonance, dsp::frequency_at(x));
                let at = Point::new(x * w, y(db));
                if i == 0 {
                    curve.move_to(at)
                } else {
                    curve.line_to(at)
                }
            }
            let mut area = curve.clone();
            area.line_to((w, h));
            area.line_to((0.0, h));
            area.close_path();
            cx.scene.push(
                ShapeBuilder::new(area)
                    .fill(Brush::Inherited { alpha: 0.12 })
                    .build(),
            );
            cx.scene.push(
                ShapeBuilder::new(curve)
                    .stroke(Brush::Inherited { alpha: 1.0 }, 1.75)
                    .build(),
            );
        });
    let sweep = synth.live.cutoff;
    let labels = [(100.0, "100"), (1_000.0, "1k"), (10_000.0, "10k")]
        .map(|(hz, label)| {
            view! {
                text(
                    class = "syn-response__label",
                    style:left = format!("{:.2}%", dsp::frequency_x(hz) * 100.0)
                ) {{label}}
            }
            .into_view()
        })
        .into_iter()
        .collect::<Vec<_>>();

    view! {
        box(class = "syn-response") {
            stack(node_ref = plot, class = "syn-response__plot") {
                {canvas}
                box(
                    class = "syn-response__sweep",
                    attr:data-shown = move || flag(sweep.get().is_some()),
                    style:transform = move || {
                        sweep.get().map(|x| format!("translateX({:.3}%)", x * 100.0))
                    },
                    a11y:hidden = true
                ) {
                    box(class = "syn-response__sweep-line")
                }
                {labels}
                FilterPoint(synth = synth, plot = plot)
            }
        }
    }
}
