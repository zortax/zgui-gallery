use zgui::canvas::{Brush, ShapeBuilder};
use zgui::elements::kurbo::{BezPath, Point};
use zgui::prelude::*;
use zgui::{component, view};

use super::dsp;
use super::param::Param;
use super::playhead::PlayheadProps;
use super::synth::Synth;

/// Two cycles of the LFO, as tall as its amount, with a dot that runs along them while a note
/// sounds.
#[component]
pub fn LfoPreview(synth: Synth) -> impl IntoView {
    let sound = synth.sound;
    let canvas = zgui::elements::canvas()
        .class("syn-lfo__canvas")
        .draw(move |cx| {
            let (w, h) = (f64::from(cx.size.width.0), f64::from(cx.size.height.0));
            if w <= 0.0 || h <= 0.0 {
                return;
            }
            let shape = sound.lfo.get();
            let depth = dsp::lfo_depth(sound.get(Param::LfoAmount));
            let at = |x: f64, y: f64| Point::new(x * w, h / 2.0 - y * depth * (h / 2.0));
            let mut axis = BezPath::new();
            axis.move_to((0.0, h / 2.0));
            axis.line_to((w, h / 2.0));
            axis.move_to((w / 2.0, 0.0));
            axis.line_to((w / 2.0, h));
            cx.scene.push(
                ShapeBuilder::new(axis)
                    .stroke(Brush::Inherited { alpha: 0.14 }, 1.0)
                    .build(),
            );
            let mut line = BezPath::new();
            for i in 0..=200 {
                let x = f64::from(i) / 200.0;
                // Just short of each cycle's end, so a step is drawn upright.
                let phase = (x * 2.0).min(1.9999);
                let point = at(x, dsp::lfo(shape, phase));
                if i == 0 {
                    line.move_to(point)
                } else {
                    line.line_to(point)
                }
            }
            cx.scene.push(
                ShapeBuilder::new(line)
                    .stroke(Brush::Inherited { alpha: 1.0 }, 1.75)
                    .build(),
            );
        });

    view! {
        box(class = "syn-graph syn-graph--lfo") {
            stack(class = "syn-graph__plot") {
                {canvas}
                Playhead(head = synth.live.lfo_head)
            }
        }
    }
}
