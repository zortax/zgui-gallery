use zgui::canvas::{Brush, ShapeBuilder};
use zgui::elements::kurbo::BezPath;
use zgui::prelude::*;

use super::capture::{Micros, capture};
use super::data::{BUDGET_60, BUDGET_120};

/// The frame time at the top of the strip: two 60 Hz frames, so the 60 Hz line is the middle.
pub const CEILING: Micros = 2.0 * BUDGET_60;

/// Which budget a frame kept to. Each speed is one canvas, coloured by the style sheet.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Speed {
    Fast,
    Late,
    Slow,
}

impl Speed {
    fn of(time: Micros) -> Self {
        if time <= BUDGET_120 {
            Speed::Fast
        } else if time <= BUDGET_60 {
            Speed::Late
        } else {
            Speed::Slow
        }
    }

    fn key(self) -> &'static str {
        match self {
            Speed::Fast => "fast",
            Speed::Late => "late",
            Speed::Slow => "slow",
        }
    }
}

fn rect(path: &mut BezPath, x0: f64, y0: f64, x1: f64, y1: f64) {
    path.move_to((x0, y0));
    path.line_to((x1, y0));
    path.line_to((x1, y1));
    path.line_to((x0, y1));
    path.close_path();
}

/// One bar per frame of `speed`, as tall as its frame took; frames over the ceiling are cut off
/// at the top. The canvas redraws only when its box changes size.
pub fn bars(speed: Speed) -> AnyView {
    AnyView::new(
        zgui::elements::canvas()
            .class(format!(
                "prof-plot__layer prof-bars prof-bars--{}",
                speed.key()
            ))
            .draw(move |cx| {
                let (width, height) = (f64::from(cx.size.width.0), f64::from(cx.size.height.0));
                let frames = &capture().frames;
                if width <= 0.0 || frames.is_empty() {
                    return;
                }
                let pitch = width / frames.len() as f64;
                let gap = if pitch >= 3.0 { 1.0 } else { 0.0 };
                let mut path = BezPath::new();
                for (index, frame) in frames.iter().enumerate() {
                    if Speed::of(frame.time()) != speed {
                        continue;
                    }
                    let tall = (frame.time() / CEILING).min(1.0) * height;
                    let x = index as f64 * pitch;
                    rect(
                        &mut path,
                        x,
                        height - tall.max(1.0),
                        x + pitch - gap,
                        height,
                    );
                }
                cx.scene.push(
                    ShapeBuilder::new(path)
                        .fill(Brush::Inherited { alpha: 1.0 })
                        .build(),
                );
            }),
    )
}

/// The 60 Hz and 120 Hz budgets as dashed lines across the strip.
pub fn budget_lines() -> AnyView {
    AnyView::new(
        zgui::elements::canvas()
            .class("prof-plot__layer prof-budget")
            .draw(move |cx| {
                let (width, height) = (f64::from(cx.size.width.0), f64::from(cx.size.height.0));
                let mut path = BezPath::new();
                for budget in [BUDGET_60, BUDGET_120] {
                    let y = (height - budget / CEILING * height).round() + 0.5;
                    let mut x = 0.0;
                    while x < width {
                        path.move_to((x, y));
                        path.line_to(((x + 4.0).min(width), y));
                        x += 7.0;
                    }
                }
                cx.scene.push(
                    ShapeBuilder::new(path)
                        .stroke(Brush::Inherited { alpha: 1.0 }, 1.0)
                        .build(),
                );
            }),
    )
}
