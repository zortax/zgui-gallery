//! The sunburst: the folder shown in the middle, its entries in a ring around it, theirs in the
//! next ring out, each spanning an angle in proportion to its size.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use zgui::elements::kurbo::{BezPath, CircleSegment, Point, Shape as _};

use super::kind::Kind;
use super::tree::{Id, Sizes, Tree};

/// How many rings are drawn around the middle.
pub const RINGS: u8 = 5;
/// The narrowest segment drawn, in radians; anything thinner is too small to see or point at.
const NARROWEST: f64 = 0.004;

/// How tall a segment's name is, in CSS pixels, and how wide it has to be to be worth showing.
pub const LINE: f64 = 18.0;
const NARROWEST_NAME: f64 = 44.0;

/// One entry's piece of a ring.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    pub id: Id,
    /// 1 for the entries of the folder shown, 2 for theirs, and so on.
    pub ring: u8,
    /// Where it starts and how far it runs, clockwise from twelve o'clock, in radians.
    pub start: f64,
    pub sweep: f64,
    pub kind: Kind,
}

/// Where the rings are on a stage of a given size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rings {
    pub centre: Point,
    /// The radius of the hole in the middle, and how wide each ring is.
    pub hole: f64,
    pub width: f64,
}

impl Rings {
    pub fn fit(w: f64, h: f64) -> Self {
        let outer = (w.min(h) / 2.0 - 10.0).max(10.0);
        let hole = outer * 0.26;
        Self {
            centre: Point::new(w / 2.0, h / 2.0),
            hole,
            width: (outer - hole) / f64::from(RINGS),
        }
    }

    /// The outline of a segment, with a hairline of room on every side.
    pub fn outline(&self, seg: &Segment) -> BezPath {
        let inner = self.hole + self.width * f64::from(seg.ring - 1) + 1.0;
        let outer = inner + self.width - 2.0;
        // A gap of about a pixel at the inner edge, whatever the radius.
        let gap = (0.75 / inner).min(seg.sweep / 4.0);
        CircleSegment::new(
            self.centre,
            outer,
            inner,
            seg.start - FRAC_PI_2 + gap,
            (seg.sweep - 2.0 * gap).max(0.0),
        )
        .path_elements(0.1)
        .collect()
    }

    /// Whether a point is in the hole, which stands for the folder shown.
    pub fn in_hole(&self, x: f64, y: f64) -> bool {
        (Point::new(x, y) - self.centre).hypot() < self.hole
    }

    /// Where a segment's name fits, if it does: the line's corners stay inside the ring and
    /// inside the segment's angle. `None` when that leaves too little room to read a name.
    pub fn name(&self, seg: &Segment) -> Option<Name> {
        if self.width < LINE + 4.0 {
            return None;
        }
        let mid = self.hole + self.width * (f64::from(seg.ring) - 0.5);
        let outer = self.hole + self.width * f64::from(seg.ring) - 2.0;
        let inner = mid - LINE / 2.0;
        let across = 2.0 * (outer.powi(2) - (mid + LINE / 2.0).powi(2)).max(0.0).sqrt();
        let half = (seg.sweep / 2.0 - 3.0 / inner).min(FRAC_PI_2 - 0.05);
        let along = 2.0 * inner * half.tan();
        let width = across.min(along);
        if half <= 0.0 || width < NARROWEST_NAME {
            return None;
        }
        let angle = seg.start + seg.sweep / 2.0;
        let turn = if angle > FRAC_PI_2 && angle < 3.0 * FRAC_PI_2 {
            angle - PI
        } else {
            angle
        };
        Some(Name {
            id: seg.id,
            centre: Point::new(
                self.centre.x + mid * angle.sin(),
                self.centre.y - mid * angle.cos(),
            ),
            width,
            turn,
        })
    }

    /// The segment under a point.
    pub fn hit(&self, segments: &[Segment], x: f64, y: f64) -> Option<Id> {
        let offset = Point::new(x, y) - self.centre;
        let radius = offset.hypot();
        if radius < self.hole {
            return None;
        }
        let ring = ((radius - self.hole) / self.width).floor() as u8 + 1;
        let angle = (offset.y.atan2(offset.x) + FRAC_PI_2).rem_euclid(TAU);
        segments
            .iter()
            .find(|s| s.ring == ring && angle >= s.start && angle < s.start + s.sweep)
            .map(|s| s.id)
    }
}

/// Where a segment's name goes: a line across the middle of its ring, centred on the segment,
/// turned to follow the ring and kept upright.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Name {
    pub id: Id,
    pub centre: Point,
    pub width: f64,
    /// Clockwise, in radians.
    pub turn: f64,
}

/// The segments of `folder`'s rings, parents before their contents.
pub fn segments(tree: &Tree, sizes: &Sizes, folder: Id) -> Vec<Segment> {
    let mut out = Vec::new();
    let total = sizes.bytes(folder);
    if total > 0 {
        place(tree, sizes, folder, 0.0, TAU, 1, total as f64, &mut out);
    }
    out
}

fn place(
    tree: &Tree,
    sizes: &Sizes,
    folder: Id,
    start: f64,
    sweep: f64,
    ring: u8,
    total: f64,
    out: &mut Vec<Segment>,
) {
    let mut entries: Vec<(Id, u64)> = tree
        .node(folder)
        .children
        .iter()
        .map(|&id| (id, sizes.bytes(id)))
        .filter(|(_, b)| *b > 0)
        .collect();
    entries.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let scale = sweep / total.max(1.0);
    let mut at = start;
    for (id, bytes) in entries {
        let span = bytes as f64 * scale;
        if span >= NARROWEST {
            let node = tree.node(id);
            out.push(Segment {
                id,
                ring,
                start: at,
                sweep: span,
                kind: node.kind,
            });
            if node.folder && ring < RINGS {
                place(tree, sizes, id, at, span, ring + 1, bytes as f64, out);
            }
        }
        at += span;
    }
}
