use std::f64::consts::PI;

use zgui::canvas::{Brush, ShapeBuilder};
use zgui::elements::kurbo::{self, Shape as _};
use zgui::prelude::*;
use zgui::{component, view};

use super::param::Param;
use super::synth::Synth;

/// The knob's travel, from the stop on the left to the one on the right, in degrees.
const SWEEP_DEGREES: f64 = 270.0;
/// Where the travel starts, in degrees clockwise from three o'clock: about seven o'clock.
const START_DEGREES: f64 = 135.0;
const STROKE: f64 = 3.0;

/// The knob's face: its travel and its value drawn as arcs on two canvases, under a cap whose
/// pointer turns with `transform: rotate`. Each canvas strokes in its own CSS `color`, so the
/// arcs follow the theme and the section's accent. A bipolar knob's arc grows from the top.
#[component]
pub fn KnobFace(synth: Synth, param: Param) -> impl IntoView {
    let fraction = move || param.fraction(synth.sound.get(param));
    let travel = zgui::elements::canvas()
        .class("syn-knob__travel")
        .draw(move |cx| {
            let (w, h) = (f64::from(cx.size.width.0), f64::from(cx.size.height.0));
            if let Some(arc) = arc(w, h, 0.0, 1.0) {
                cx.scene.push(stroke(arc));
            }
        });
    let value = zgui::elements::canvas()
        .class("syn-knob__arc")
        .draw(move |cx| {
            let (w, h) = (f64::from(cx.size.width.0), f64::from(cx.size.height.0));
            let at = fraction();
            let from: f64 = if param.bipolar() { 0.5 } else { 0.0 };
            if let Some(arc) = arc(w, h, from.min(at), from.max(at)) {
                cx.scene.push(stroke(arc));
            }
        });
    let turn = move || {
        let degrees = (fraction() - 0.5) * SWEEP_DEGREES;
        Some(format!("rotate({degrees:.2}deg)"))
    };

    view! {
        stack(class = "syn-knob__face", a11y:hidden = true) {
            {travel}
            {value}
            box(class = "syn-knob__cap") {
                box(class = "syn-knob__dial", style:transform = turn) {
                    box(class = "syn-knob__tick")
                }
            }
        }
    }
}

/// The part of the travel between two fractions, or nothing while the canvas has no size yet
/// or the part is too short to see.
fn arc(w: f64, h: f64, from: f64, to: f64) -> Option<kurbo::BezPath> {
    let radius = w.min(h) / 2.0 - STROKE / 2.0 - 0.5;
    if radius <= 0.0 || to - from < 0.004 {
        return None;
    }
    let arc = kurbo::Arc::new(
        (w / 2.0, h / 2.0),
        (radius, radius),
        (START_DEGREES + from * SWEEP_DEGREES) * PI / 180.0,
        (to - from) * SWEEP_DEGREES * PI / 180.0,
        0.0,
    );
    Some(arc.to_path(0.05))
}

fn stroke(path: kurbo::BezPath) -> zgui::canvas::Shape {
    let style = kurbo::Stroke::new(STROKE).with_caps(kurbo::Cap::Round);
    ShapeBuilder::new(path)
        .stroke_styled(Brush::Inherited { alpha: 1.0 }, style)
        .build()
}
