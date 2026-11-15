//! Resizing the selection from one of its handles.
//!
//! One shape is resized in its own frame, so a rotated rectangle stretches along its own sides
//! and the corner across from the handle stays where it is on the page. Several shapes, or a
//! group, are stretched as one upright box.

use zgui::prelude::*;

use super::geometry::{Rect, rotate_about};
use super::gesture::SNAP;
use super::shape::{Kind, Shape};
use super::snap;
use super::stretch::{extents, snap_point, span};
use super::studio::Studio;
use super::targets::{subject, surroundings};
use super::tree;

pub struct Resize {
    base: Vec<Shape>,
    roots: Vec<u32>,
    /// The shape resized in its own frame, when there is one.
    single: Option<Shape>,
    /// The upright box several shapes are stretched as.
    start: Rect,
    /// Which side the handle is on: -1, 0 or 1 across and down.
    side: (f64, f64),
    targets: Vec<Rect>,
}

impl Resize {
    pub fn begin(studio: Studio, side: (f64, f64)) -> Option<Self> {
        let (base, roots, start) = subject(studio)?;
        let single = match roots.as_slice() {
            [id] => tree::find(&base, *id)
                .filter(|s| s.kind != Kind::Group)
                .cloned(),
            _ => None,
        };
        let (targets, _, _) = surroundings(&base, &roots);
        Some(Self {
            base,
            roots,
            single,
            start,
            side,
            targets,
        })
    }

    /// Follows the pointer at `world`. Shift keeps the proportions from a corner; Ctrl lets go
    /// of the guides.
    pub fn update(&self, studio: Studio, world: (f64, f64), keep_ratio: bool, free: bool) {
        let threshold = (studio.snapping.get_untracked() && !free)
            .then(|| SNAP / studio.camera.get_untracked().zoom);
        let keep = keep_ratio && self.side.0 != 0.0 && self.side.1 != 0.0;
        match &self.single {
            Some(shape) => self.one(studio, shape, world, threshold, keep),
            None => self.many(studio, world, threshold, keep),
        }
    }

    /// One shape, in its own frame: the pointer is turned back by the shape's rotation, the
    /// box is spanned from the fixed edge to it there, and its new centre turned forward again.
    fn one(
        &self,
        studio: Studio,
        shape: &Shape,
        world: (f64, f64),
        threshold: Option<f64>,
        keep: bool,
    ) {
        let (hx, hy) = self.side;
        let r = shape.rect;
        let c0 = r.centre();
        let upright = shape.rotation.abs() < 1e-6;
        let mut q = rotate_about(world, c0, -shape.rotation);
        if let Some(threshold) = threshold.filter(|_| upright) {
            snap_point(&mut q, self.side, &self.targets, threshold);
        }
        let (ax, ay) = (-hx * r.w / 2.0, -hy * r.h / 2.0);
        let (ex, ey) = extents(
            (q.0 - c0.0 - ax, q.1 - c0.1 - ay),
            (r.w, r.h),
            self.side,
            keep,
        );
        let (x0, x1) = span(hx, ax, ex, (-r.w / 2.0, r.w / 2.0));
        let (y0, y1) = span(hy, ay, ey, (-r.h / 2.0, r.h / 2.0));
        let (w, h) = ((x1 - x0).max(1.0), (y1 - y0).max(1.0));
        let local = (c0.0 + (x0 + x1) / 2.0, c0.1 + (y0 + y1) / 2.0);
        let (cx, cy) = rotate_about(local, c0, shape.rotation);
        let rect = Rect::new(cx - w / 2.0, cy - h / 2.0, w, h);
        let mut shapes = self.base.clone();
        if let Some(s) = shapes.iter_mut().find(|s| s.id == shape.id) {
            s.rect = rect;
        }
        tree::refit(&mut shapes);
        studio.shapes.set(shapes);
        let guides = if upright {
            snap::guides(rect, &self.targets)
        } else {
            Vec::new()
        };
        studio.guides.set(guides);
    }

    /// Several shapes, or a group: the upright box around them is spanned from its fixed edge
    /// to the pointer, and everything in it stretched along.
    fn many(&self, studio: Studio, world: (f64, f64), threshold: Option<f64>, keep: bool) {
        let (hx, hy) = self.side;
        let b = self.start;
        let mut p = world;
        if let Some(threshold) = threshold {
            snap_point(&mut p, self.side, &self.targets, threshold);
        }
        let ax = if hx < 0.0 { b.right() } else { b.x };
        let ay = if hy < 0.0 { b.bottom() } else { b.y };
        let (ex, ey) = extents((p.0 - ax, p.1 - ay), (b.w, b.h), self.side, keep);
        let (x0, x1) = span(hx, ax, ex, (b.x, b.right()));
        let (y0, y1) = span(hy, ay, ey, (b.y, b.bottom()));
        let to = Rect::new(x0, y0, (x1 - x0).max(1.0), (y1 - y0).max(1.0));
        studio.scale_from(&self.base, &self.roots, b, to);
        studio.guides.set(snap::guides(to, &self.targets));
    }
}
