use std::rc::Rc;

use zgui::canvas::{Brush, ShapeBuilder};
use zgui::elements::kurbo::{BezPath, Stroke};
use zgui::prelude::*;
use zgui::{component, view};

/// One axis of a plot: its range, whether it is logarithmic, its tick marks and their labels.
#[derive(Clone, Debug)]
pub struct Axis {
    pub min: f64,
    pub max: f64,
    pub log: bool,
    pub ticks: &'static [(f64, &'static str)],
    pub title: &'static str,
}

impl Axis {
    /// Where a value falls along the axis, from 0 to 1.
    fn at(&self, value: f64) -> f64 {
        let f = |v: f64| if self.log { v.log10() } else { v };
        (f(value) - f(self.min)) / (f(self.max) - f(self.min))
    }
}

/// A series of points, drawn in the colour its class gives it.
#[derive(Clone, Debug)]
pub struct Line {
    pub points: Vec<(f64, f64)>,
    pub class: &'static str,
    pub dashed: bool,
}

/// A line plot: the grid and the lines are drawn on canvases, the labels are elements laid
/// over them, because a canvas draws shapes and not text.
///
/// Each line is a canvas of its own that strokes with its element's `color`, so the style sheet
/// decides the colours. The canvases draw in the plot's own coordinates; the page is scaled
/// from outside, so they never redraw when the reader zooms.
#[component]
pub fn Plot(
    x: Axis,
    y: Axis,
    lines: Vec<Line>,
    legend: Vec<(&'static str, &'static str)>,
) -> impl IntoView {
    let (x, y) = (Rc::new(x), Rc::new(y));
    let grid = {
        let (x, y) = (x.clone(), y.clone());
        zgui::elements::canvas()
            .class("reader-plot__grid")
            .draw(move |cx| {
                let (w, h) = (f64::from(cx.size.width.0), f64::from(cx.size.height.0));
                let mut path = BezPath::new();
                for (v, _) in y.ticks {
                    let py = h * (1.0 - y.at(*v));
                    path.move_to((0.0, py));
                    path.line_to((w, py));
                }
                for (v, _) in x.ticks {
                    let px = w * x.at(*v);
                    path.move_to((px, h));
                    path.line_to((px, h + 3.0));
                }
                cx.scene.push(
                    ShapeBuilder::new(path)
                        .stroke(Brush::Inherited { alpha: 1.0 }, 0.5)
                        .build(),
                );
                let mut frame = BezPath::new();
                frame.move_to((0.0, 0.0));
                frame.line_to((0.0, h));
                frame.line_to((w, h));
                cx.scene.push(
                    ShapeBuilder::new(frame)
                        .stroke(Brush::Inherited { alpha: 1.0 }, 0.8)
                        .build(),
                );
            })
    };
    let curves = lines
        .into_iter()
        .map(|line| {
            let (x, y) = (x.clone(), y.clone());
            let points = Rc::new(line.points);
            zgui::elements::canvas()
                .class(format!("reader-plot__line {}", line.class))
                .draw(move |cx| {
                    let (w, h) = (f64::from(cx.size.width.0), f64::from(cx.size.height.0));
                    let mut path = BezPath::new();
                    for (i, (vx, vy)) in points.iter().enumerate() {
                        let p = (w * x.at(*vx), h * (1.0 - y.at(*vy)));
                        if i == 0 {
                            path.move_to(p)
                        } else {
                            path.line_to(p)
                        }
                    }
                    let stroke = if line.dashed {
                        Stroke::new(0.9).with_dashes(0.0, [3.0, 2.0])
                    } else {
                        Stroke::new(1.1)
                    };
                    cx.scene.push(
                        ShapeBuilder::new(path)
                            .stroke_styled(Brush::Inherited { alpha: 1.0 }, stroke)
                            .build(),
                    );
                })
                .into_view()
        })
        .collect::<Vec<_>>();
    let pct = |v: f64| Some(format!("{:.3}%", v * 100.0));
    let y_labels = y
        .ticks
        .iter()
        .map(|(v, label)| view! { text(class = "reader-plot__ytick", style:top = {pct(1.0 - y.at(*v))}) {{*label}} }.into_view())
        .collect::<Vec<_>>();
    let x_labels = x
        .ticks
        .iter()
        .map(|(v, label)| {
            view! { text(class = "reader-plot__xtick", style:left = {pct(x.at(*v))}) {{*label}} }
                .into_view()
        })
        .collect::<Vec<_>>();
    let legend = legend
        .into_iter()
        .map(|(class, label)| {
            view! {
                row(class = "reader-plot__key") {
                    box(class = format!("reader-plot__swatch {class}"))
                    text {{label}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    view! {
        column(class = "reader-plot") {
            row(class = "reader-plot__legend") {{legend}}
            box(class = "reader-plot__ytitle") {{y.title}}
            box(class = "reader-plot__area") {
                {{grid.into_view()}}
                {curves}
                {y_labels}
                {x_labels}
            }
            box(class = "reader-plot__xtitle") {{x.title}}
        }
    }
}
