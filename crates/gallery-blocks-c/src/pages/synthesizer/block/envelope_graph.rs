use zgui::canvas::{Brush, ShapeBuilder};
use zgui::elements::kurbo::{BezPath, Point};
use zgui::prelude::*;
use zgui::{component, view};

use super::envelope::{Adsr, fall, rise};
use super::envelope_point::EnvelopePointProps;
use super::param::Stage;
use super::playhead::PlayheadProps;
use super::synth::Synth;

/// The envelope drawn on a canvas, with its three handles laid over it as elements (a canvas
/// has no hit testing of its own) and the dot that follows the newest note.
#[component]
pub fn EnvelopeGraph(
    synth: Synth,
    env: usize,
    active: RwSignal<Option<Stage>, LocalStorage>,
) -> impl IntoView {
    let plot = NodeRef::new();
    let canvas = zgui::elements::canvas()
        .class("syn-graph__canvas")
        .draw(move |cx| {
            let (w, h) = (f64::from(cx.size.width.0), f64::from(cx.size.height.0));
            if w <= 0.0 || h <= 0.0 {
                return;
            }
            let adsr = Adsr::of(synth.sound, env);
            let c = adsr.corners();
            let at = |x: f64, y: f64| Point::new(x * w, (1.0 - y) * h);
            let mut grid = BezPath::new();
            for x in [c.peak, c.knee, c.hold, c.end] {
                grid.move_to(at(x, 0.0));
                grid.line_to(at(x, 1.0));
            }
            cx.scene.push(
                ShapeBuilder::new(grid)
                    .stroke(Brush::Inherited { alpha: 0.12 }, 1.0)
                    .build(),
            );
            let mut curve = BezPath::new();
            curve.move_to(at(0.0, 0.0));
            let segment = |path: &mut BezPath, from: f64, to: f64, y: &dyn Fn(f64) -> f64| {
                for i in 1..=48 {
                    let u = f64::from(i) / 48.0;
                    path.line_to(at(from + (to - from) * u, y(u)));
                }
            };
            segment(&mut curve, 0.0, c.peak, &rise);
            segment(&mut curve, c.peak, c.knee, &|u| {
                adsr.sustain + (1.0 - adsr.sustain) * fall(u)
            });
            curve.line_to(at(c.hold, adsr.sustain));
            segment(&mut curve, c.hold, c.end, &|u| adsr.sustain * fall(u));
            curve.line_to(at(1.0, 0.0));
            let mut area = curve.clone();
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

    let points = [Stage::Attack, Stage::Decay, Stage::Release]
        .map(|stage| {
            view! {
                EnvelopePoint(synth = synth, env = env, stage = stage, plot = plot, active = active)
            }
            .into_view()
        })
        .into_iter()
        .collect::<Vec<_>>();

    view! {
        box(class = "syn-graph") {
            stack(node_ref = plot, class = "syn-graph__plot") {
                {canvas}
                {points}
                Playhead(head = synth.live.env_head[env])
            }
        }
    }
}
