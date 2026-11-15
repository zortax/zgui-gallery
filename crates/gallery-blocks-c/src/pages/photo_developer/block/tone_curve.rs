use zgui::canvas::{Brush, ShapeBuilder};
use zgui::elements::kurbo;
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::curve::{Curve, INPUTS, NAMES};
use super::curve_point::CurvePointProps;
use super::darkroom::Darkroom;
use super::levels::{BINS, levels};

/// The tone curve: a canvas draws the grid, the photo's tones and the curve, and five handles
/// laid over it are dragged up and down. The canvas has no hit testing of its own, so the
/// handles are ordinary elements placed at the points.
#[component]
pub fn ToneCurve(room: Darkroom) -> impl IntoView {
    let plot = NodeRef::new();
    // The point being dragged, hovered or focused, which the readout describes.
    let active = RwSignal::new_local(None::<usize>);
    let tones = Memo::new(move |_| levels(room.photo(), &room.look.get()).channels);
    let drawing = zgui::elements::canvas()
        .class("pd-curve__canvas")
        .draw(move |cx| {
            let (w, h) = (f64::from(cx.size.width.0), f64::from(cx.size.height.0));
            if w <= 0.0 || h <= 0.0 {
                return;
            }
            let curve = room.edit().curve;
            let at = |x: f64, y: f64| kurbo::Point::new(x * w, (1.0 - y) * h);
            let mut grid = kurbo::BezPath::new();
            for q in [0.25, 0.5, 0.75] {
                grid.move_to(at(q, 0.0));
                grid.line_to(at(q, 1.0));
                grid.move_to(at(0.0, q));
                grid.line_to(at(1.0, q));
            }
            let mut tone = kurbo::BezPath::new();
            tones.with(|channels| {
                tone.move_to(at(0.0, 0.0));
                let [red, green, blue] = channels;
                let bins = red.iter().zip(green).zip(blue);
                for (i, ((r, g), b)) in bins.enumerate() {
                    let v = (r + g + b) / 3.0;
                    tone.line_to(at(i as f64 / (BINS - 1) as f64, f64::from(v) * 0.9));
                }
                tone.line_to(at(1.0, 0.0));
                tone.close_path();
            });
            let mut diagonal = kurbo::BezPath::new();
            diagonal.move_to(at(0.0, 0.0));
            diagonal.line_to(at(1.0, 1.0));
            let mut line = kurbo::BezPath::new();
            line.move_to(at(0.0, curve.at(0.0)));
            for i in 1..=96 {
                let x = f64::from(i) / 96.0;
                line.line_to(at(x, curve.at(x)));
            }
            cx.scene.push(
                ShapeBuilder::new(tone)
                    .fill(Brush::Inherited { alpha: 0.1 })
                    .build(),
            );
            cx.scene.push(
                ShapeBuilder::new(grid)
                    .stroke(Brush::Inherited { alpha: 0.14 }, 1.0)
                    .build(),
            );
            cx.scene.push(
                ShapeBuilder::new(diagonal)
                    .stroke(Brush::Inherited { alpha: 0.22 }, 1.0)
                    .build(),
            );
            cx.scene.push(
                ShapeBuilder::new(line)
                    .stroke(Brush::Inherited { alpha: 0.95 }, 1.75)
                    .build(),
            );
        })
        .into_view();
    let points = (0..INPUTS.len())
        .map(|index| {
            view! { CurvePoint(room = room, plot = plot, index = index, active = active) }
                .into_view()
        })
        .collect::<Vec<_>>();
    // What the point under the pointer maps, floating in the plot's corner while one is active.
    let readout = move || {
        active.get().map_or_else(String::new, |i| {
            let curve = room.edit().curve;
            format!(
                "{} {:>3.0} → {:>3.0}",
                NAMES[i],
                INPUTS[i] * 255.0,
                curve.0[i] * 255.0
            )
        })
    };
    let preset = Binding::controlled(
        Signal::derive_local(move || {
            room.edit()
                .curve
                .preset()
                .map(|key| vec![key.to_owned()])
                .unwrap_or_default()
        }),
        move |value: Vec<String>| {
            if let Some(curve) = value.first().and_then(|key| Curve::from_preset(key)) {
                room.commit();
                room.update(|edit| edit.curve = curve);
                room.commit();
            }
        },
    );

    view! {
        column(class = "pd-curve") {
            box(class = "pd-curve__well") {
                stack(node_ref = plot, class = "pd-curve__plot") {
                    {drawing}
                    {points}
                }
                text(
                    class = "pd-curve__readout",
                    attr:data-shown = move || active.get().map(|_| "true".to_owned()),
                    a11y:hidden = true
                ) {
                    {move || readout()}
                }
            }
            row(class = "pd-curve__foot") {
                text(class = "pd-curve__label") {"Point curve"}
                ToggleGroup(
                    value = preset,
                    variant = ToggleVariant::Outline,
                    size = ToggleSize::Sm,
                    label = "Curve preset",
                    class = "pd-curve__presets"
                ) {
                    ToggleGroupItem(value = "linear", label = "Linear") {"Linear"}
                    ToggleGroupItem(value = "medium", label = "Medium contrast") {"Med"}
                    ToggleGroupItem(value = "strong", label = "Strong contrast") {"Strong"}
                }
            }
        }
    }
}
