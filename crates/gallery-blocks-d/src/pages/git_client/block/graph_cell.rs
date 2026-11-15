use zgui::canvas::{Brush, ShapeBuilder};
use zgui::elements::kurbo::BezPath;
use zgui::prelude::*;
use zgui::{component, view};

use super::graph::{COLORS, GraphRow, Lane};
use super::repo::{ROW, Repo};

/// How wide one lane is, in CSS pixels.
pub const LANE: f32 = 14.0;
/// Where the first lane starts.
const INSET: f64 = 6.0;

fn x(col: u8) -> f64 {
    INSET + f64::from(col) * f64::from(LANE) + f64::from(LANE) / 2.0
}

/// The lines of one colour in one row, as a path: lanes passing by, lanes curving into the dot
/// from above, and lanes leaving it for the parents below.
///
/// A curve is one quadratic segment with its control point on the corner, so a lane that turns
/// into a dot runs down, bends, and meets the dot level with it, the way every Git client
/// draws a branch point and a merge.
fn path_for(row: &GraphRow, color: u8) -> BezPath {
    let (h, mid) = (f64::from(ROW), f64::from(ROW) / 2.0);
    let mut path = BezPath::new();
    let Some(node) = row.node else { return path };
    let xn = x(node.col);
    let mine = |lanes: &[Lane]| {
        lanes
            .iter()
            .filter(|l| l.color == color)
            .copied()
            .collect::<Vec<_>>()
    };
    for lane in mine(&row.through) {
        path.move_to((x(lane.col), 0.0));
        path.line_to((x(lane.col), h));
    }
    for lane in mine(&row.into) {
        path.move_to((x(lane.col), 0.0));
        if lane.col == node.col {
            path.line_to((xn, mid));
        } else {
            path.quad_to((x(lane.col), mid), (xn, mid));
        }
    }
    for lane in mine(&row.out) {
        path.move_to((xn, mid));
        if lane.col == node.col {
            path.line_to((xn, h));
        } else {
            path.quad_to((x(lane.col), mid), (x(lane.col), h));
        }
    }
    path
}

/// The graph column of the history row at `index`: one canvas per lane colour, stacked, and the
/// commit's dot on top as an element.
///
/// A canvas strokes with the element's own `color` through `Brush::Inherited`, so each colour
/// gets a canvas of its own and the style sheet decides what the colours are; a theme change
/// recolours every lane without redrawing anything. The canvases belong to the row's slot and
/// redraw from a memo of this row's lanes, so a commit added at the top redraws the lines in
/// place. The dot is an element so that its ring can take the row's background.
#[component]
pub fn GraphCell(repo: Repo, index: usize) -> impl IntoView {
    let row = Memo::new(move |_| repo.graph.with(|g| g.rows.get(index).cloned()));
    let canvases = (0..COLORS)
        .map(|color| {
            zgui::elements::canvas()
                .class(format!("gitc-lane gitc-lane-c{color}"))
                .draw(move |cx| {
                    let Some(row) = row.get() else { return };
                    let path = path_for(&row, color);
                    if !path.elements().is_empty() {
                        cx.scene.push(
                            ShapeBuilder::new(path)
                                .stroke(Brush::Inherited { alpha: 1.0 }, 2.0)
                                .build(),
                        );
                    }
                })
                .into_view()
        })
        .collect::<Vec<_>>();
    let node = move || row.with(|r| r.as_ref().and_then(|r| r.node));

    view! {
        box(class = "gitc-col gitc-col--graph gitc-graph") {
            {canvases}
            box(
                class = "gitc-graph__dot",
                attr:data-color = move || node().map(|n| n.color.to_string()),
                style:left = move || node().map(|n| format!("{}px", x(n.col) - 5.0))
            )
        }
    }
}
