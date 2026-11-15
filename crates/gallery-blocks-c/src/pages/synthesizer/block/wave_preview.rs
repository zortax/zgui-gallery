use zgui::canvas::{Brush, ShapeBuilder};
use zgui::elements::kurbo::{BezPath, Point, Stroke};
use zgui::prelude::*;
use zgui::{component, view};

use super::dsp;
use super::param::{OscKnob, Param};
use super::synth::Synth;

/// How many points one drawing of the wave takes.
const STEPS: usize = 220;

/// A drawing of what the oscillator plays. The pitch knobs set how many cycles fit, the level
/// sets the height, the wavetable position morphs the shape, and each unison voice adds a
/// fainter copy, spread in phase by the detune. The canvas reads the knobs while it draws, so it
/// redraws whenever one of them moves.
#[component]
pub fn WavePreview(synth: Synth, osc: usize) -> impl IntoView {
    let sound = synth.sound;
    let canvas = zgui::elements::canvas()
        .class("syn-wave__canvas")
        .draw(move |cx| {
            let (w, h) = (f64::from(cx.size.width.0), f64::from(cx.size.height.0));
            if w <= 0.0 || h <= 0.0 {
                return;
            }
            let k = |knob: OscKnob| sound.get(Param::Osc(osc, knob));
            let shape = sound.waves[osc].get();
            let pitch = 12.0 * k(OscKnob::Octave) + k(OscKnob::Semi) + k(OscKnob::Fine) / 100.0;
            let cycles = (2.0 * 2_f64.powf(pitch / 24.0)).clamp(0.75, 6.0);
            let height = (h / 2.0 - 3.0) * (0.12 + 0.88 * k(OscKnob::Level) / 100.0);
            let position = k(OscKnob::Position) / 255.0;
            let unison = k(OscKnob::Voices) as usize;
            let spread = k(OscKnob::Detune) / 100.0;
            let trace = |offset: f64| {
                let mut path = BezPath::new();
                for i in 0..=STEPS {
                    let x = i as f64 / STEPS as f64;
                    let y = dsp::wave(shape, position, x * cycles + offset);
                    let at = Point::new(x * w, h / 2.0 - y * height);
                    if i == 0 {
                        path.move_to(at)
                    } else {
                        path.line_to(at)
                    }
                }
                path
            };
            let mut axis = BezPath::new();
            axis.move_to((0.0, h / 2.0));
            axis.line_to((w, h / 2.0));
            cx.scene.push(
                ShapeBuilder::new(axis)
                    .stroke(Brush::Inherited { alpha: 0.18 }, 1.0)
                    .build(),
            );
            for voice in 1..unison.min(5) {
                let offset = voice.div_ceil(2) as f64
                    * 0.06
                    * spread
                    * if voice % 2 == 0 { 1.0 } else { -1.0 };
                let ghost =
                    ShapeBuilder::new(trace(offset)).stroke(Brush::Inherited { alpha: 0.2 }, 1.0);
                cx.scene.push(ghost.build());
            }
            let mut area = trace(0.0);
            area.line_to((w, h / 2.0));
            area.line_to((0.0, h / 2.0));
            area.close_path();
            cx.scene.push(
                ShapeBuilder::new(area)
                    .fill(Brush::Inherited { alpha: 0.1 })
                    .build(),
            );
            let line = Stroke::new(1.75).with_join(zgui::elements::kurbo::Join::Round);
            cx.scene.push(
                ShapeBuilder::new(trace(0.0))
                    .stroke_styled(Brush::Inherited { alpha: 1.0 }, line)
                    .build(),
            );
        });

    view! {
        box(class = "syn-wave", a11y:hidden = true) {
            {canvas}
        }
    }
}
