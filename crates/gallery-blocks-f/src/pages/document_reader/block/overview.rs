use zgui::canvas::{Brush, ShapeBuilder};
use zgui::elements::kurbo::{BezPath, Stroke};
use zgui::prelude::*;
use zgui::{component, view};

/// A box of the diagram: where it is (x, y, width, height, in points), its name and a detail.
type Node = (f32, f32, f32, f32, &'static str, &'static str, &'static str);

const NODES: [Node; 8] = [
    (0.0, 22.0, 58.0, 40.0, "Clients", "GET / PUT", "plain"),
    (84.0, 16.0, 86.0, 52.0, "DRAM tier", "256 GB · SLRU", "data"),
    (
        200.0,
        22.0,
        78.0,
        40.0,
        "Admission gate",
        "score > θ(t)",
        "act",
    ),
    (
        308.0,
        10.0,
        104.0,
        64.0,
        "Flash tier",
        "4 TB · 256 MB segments",
        "data",
    ),
    (436.0, 22.0, 39.0, 40.0, "Origin", "store", "plain"),
    (
        84.0,
        122.0,
        86.0,
        40.0,
        "Sampler",
        "a(t)  v(t)  d(t)",
        "tide",
    ),
    (
        200.0,
        122.0,
        98.0,
        40.0,
        "Forecaster",
        "Q̂τ(t + h), 9 KB",
        "tide",
    ),
    (
        328.0,
        122.0,
        84.0,
        40.0,
        "Controller",
        "θ and flush mark",
        "tide",
    ),
];

/// The arrows: the request path along the top, the control path along the bottom and up.
const PATHS: [&[(f64, f64)]; 4] = [
    &[(58.0, 42.0), (84.0, 42.0)],
    &[(170.0, 42.0), (200.0, 42.0)],
    &[(278.0, 42.0), (308.0, 42.0)],
    &[(412.0, 42.0), (436.0, 42.0)],
];
const CONTROL: [&[(f64, f64)]; 5] = [
    &[(127.0, 68.0), (127.0, 122.0)],
    &[(170.0, 142.0), (200.0, 142.0)],
    &[(298.0, 142.0), (328.0, 142.0)],
    &[
        (354.0, 122.0),
        (354.0, 100.0),
        (239.0, 100.0),
        (239.0, 62.0),
    ],
    &[(394.0, 122.0), (394.0, 74.0)],
];

/// Figure 1: boxes laid out at fixed points, with the arrows between them drawn on a canvas
/// beneath. The request path is solid and the control path dashed.
#[component]
pub fn Overview() -> impl IntoView {
    let arrows = |paths: &'static [&'static [(f64, f64)]], dashed: bool, class: &'static str| {
        zgui::elements::canvas()
            .class(format!("reader-diagram__arrows {class}"))
            .draw(move |cx| {
                for points in paths {
                    let mut path = BezPath::new();
                    for (i, p) in points.iter().enumerate() {
                        if i == 0 {
                            path.move_to(*p)
                        } else {
                            path.line_to(*p)
                        }
                    }
                    let stroke = if dashed {
                        Stroke::new(0.8).with_dashes(0.0, [3.0, 2.0])
                    } else {
                        Stroke::new(0.9)
                    };
                    cx.scene.push(
                        ShapeBuilder::new(path)
                            .stroke_styled(Brush::Inherited { alpha: 1.0 }, stroke)
                            .build(),
                    );
                    // The head, pointing along the last segment.
                    let (a, b) = (points[points.len() - 2], points[points.len() - 1]);
                    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                    let len = dx.hypot(dy);
                    let (ux, uy) = (dx / len, dy / len);
                    let mut head = BezPath::new();
                    head.move_to(b);
                    head.line_to((b.0 - ux * 4.5 - uy * 2.5, b.1 - uy * 4.5 + ux * 2.5));
                    head.line_to((b.0 - ux * 4.5 + uy * 2.5, b.1 - uy * 4.5 - ux * 2.5));
                    head.close_path();
                    cx.scene.push(
                        ShapeBuilder::new(head)
                            .fill(Brush::Inherited { alpha: 1.0 })
                            .build(),
                    );
                }
            })
            .into_view()
    };
    let px = |v: f32| Some(format!("{v}px"));
    let nodes = NODES
        .iter()
        .map(|&(x, y, w, h, name, detail, kind)| {
            view! {
                column(
                    class = "reader-diagram__node",
                    attr:data-kind = {Some(kind.to_owned())},
                    style:left = {px(x)},
                    style:top = {px(y)},
                    style:width = {px(w)},
                    style:height = {px(h)}
                ) {
                    box(class = "reader-diagram__name") {{name}}
                    box(class = "reader-diagram__detail") {{detail}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    let label = |x: f32, y: f32, text: &'static str| {
        view! { box(class = "reader-diagram__label", style:left = {px(x)}, style:top = {px(y)}) {{text}} }
    };
    view! {
        box(class = "reader-art reader-diagram") {
            {{arrows(&PATHS, false, "reader-diagram__arrows--data")}}
            {{arrows(&CONTROL, true, "reader-diagram__arrows--control")}}
            {nodes}
            {{label(173.0, 31.0, "demote")}}
            {{label(283.0, 31.0, "admit")}}
            {{label(416.0, 31.0, "miss")}}
            {{label(131.0, 92.0, "counters")}}
            {{label(245.0, 88.0, "threshold θ")}}
            {{label(398.0, 92.0, "flush")}}
        }
    }
}
