//! Tools and new shapes: shapes drawn with a tool, and lines placed with the pen.

use zgui::prelude::*;

use super::geometry::Rect;
use super::shape::{Align, Family, Kind, PathData, Rgb, Shape, Text};
use super::studio::Studio;
use super::tool::Tool;
use super::tree;

impl Studio {
    /// Picks a tool. Leaving the pen keeps the line drawn so far.
    pub fn pick_tool(self, tool: Tool) {
        if self.tool.get_untracked() == Tool::Pen && tool != Tool::Pen {
            self.finish_pen(false);
        }
        self.tool.set(tool);
    }

    pub fn fresh_id(self) -> u32 {
        let id = self.next_id.get_value();
        self.next_id.set_value(id + 1);
        id
    }

    /// Adds a shape of `kind` filling `rect`, inside the frame under its centre, on top of
    /// everything else there, and selects it.
    pub fn create(self, kind: Kind, rect: Rect) -> u32 {
        let id = self.fresh_id();
        let (parent, count) = self.shapes.with_untracked(|shapes| {
            let parent = (kind != Kind::Frame)
                .then(|| {
                    tree::children(shapes, None)
                        .filter(|s| s.kind == Kind::Frame && s.rect.contains(rect.centre()))
                        .last()
                        .map(|s| s.id)
                })
                .flatten();
            (parent, shapes.iter().filter(|s| s.kind == kind).count())
        });
        let mut shape = Shape::new(id, kind, &format!("{} {}", kind.label(), count + 1), rect);
        shape.parent = parent;
        match kind {
            Kind::Frame => shape.fill = Some(Rgb(0xFFFFFF)),
            Kind::Text => {
                shape.fill = Some(Rgb(0x14161A));
                shape.text = Some(Text {
                    content: String::new(),
                    family: Family::Inter,
                    size: 16.0,
                    weight: 400,
                    align: Align::Start,
                    leading: 1.3,
                });
            }
            _ => shape.fill = Some(Rgb(0xD9D9D9)),
        }
        self.shapes.update(|shapes| shapes.push(shape));
        self.select_only(vec![id]);
        id
    }

    pub fn resize_new(self, id: u32, rect: Rect) {
        self.edit(&[id], |s| s.rect = rect);
    }

    /// Turns the pen's points into a vector layer: a closed outline, or an open line.
    pub fn finish_pen(self, closed: bool) {
        let points = self.pen.get_untracked();
        self.pen.set(Vec::new());
        if points.len() < 2 {
            return;
        }
        let xs = points.iter().map(|p| p.0);
        let ys = points.iter().map(|p| p.1);
        let (x0, x1) = (
            xs.clone().fold(f64::MAX, f64::min),
            xs.fold(f64::MIN, f64::max),
        );
        let (y0, y1) = (
            ys.clone().fold(f64::MAX, f64::min),
            ys.fold(f64::MIN, f64::max),
        );
        let (w, h) = ((x1 - x0).max(1.0), (y1 - y0).max(1.0));
        let mut d = String::new();
        for (i, (x, y)) in points.iter().enumerate() {
            let verb = if i == 0 { 'M' } else { 'L' };
            d.push_str(&format!("{verb}{:.1} {:.1} ", x - x0, y - y0));
        }
        if closed {
            d.push('Z');
        }
        let id = self.create(Kind::Path, Rect::new(x0, y0, w, h));
        self.edit(&[id], |s| {
            s.fill = closed.then_some(Rgb(0xC9D6CF));
            s.stroke = Some(Rgb(0x14161A));
            s.stroke_width = 2.0;
            s.path = Some(PathData {
                d: d.trim().to_owned(),
                size: (w, h),
            });
        });
        self.commit();
    }
}
