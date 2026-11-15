//! Dragging a partition's edge on the bar: the end grows it into the free space after it or
//! shrinks it, the start moves its beginning. Sizes snap to whole MiB, and to the ends of the
//! room when the pointer comes within a few pixels of them.

use zgui::prelude::*;

use super::geometry::{Span, span_of};
use super::model::{Seg, SegKey};
use super::partitioner::Partitioner;
use super::plan::{Room, room};

/// Within this many pixels of the end of the room, an edge snaps to it.
const MAGNET_PX: f64 = 6.0;

/// Which edge of a partition is held.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Edge {
    Start,
    End,
}

/// A drag in progress.
#[derive(Clone, PartialEq, Debug)]
pub struct Drag {
    pub part: u32,
    pub edge: Edge,
    /// Where the partition was, and where the drag has it now.
    pub from: (u64, u64),
    pub start: u64,
    pub size: u64,
    pub room: Room,
    x0: f32,
    mib_per_px: f64,
    /// The bar as it was laid out when the press began.
    base: Vec<(SegKey, Span)>,
    /// The stretch of disk the drag can change (the partition and the free space on the held
    /// side), and where on the bar it is drawn.
    range: (u64, u64),
    span: Span,
}

impl Drag {
    /// The bar's layout during the drag: pieces inside the range are drawn in proportion
    /// within its span, everything else where it was when the press began.
    pub fn layout(&self, segs: &[Seg]) -> Vec<(SegKey, Span)> {
        let (lo, hi) = self.range;
        let scale = self.span.width / (hi - lo).max(1) as f64;
        segs.iter()
            .map(|seg| {
                let inside = seg.start >= lo && seg.end() <= hi;
                let mapped = Span {
                    left: self.span.left + (seg.start - lo.min(seg.start)) as f64 * scale,
                    width: seg.size as f64 * scale,
                };
                let span = match inside {
                    true => mapped,
                    false => span_of(&self.base, seg.key).unwrap_or(mapped),
                };
                (seg.key, span)
            })
            .collect()
    }

    /// Where the held edge is, as a fraction of the bar.
    pub fn edge_at(&self) -> f64 {
        let (lo, hi) = self.range;
        let mib = match self.edge {
            Edge::Start => self.start,
            Edge::End => self.start + self.size,
        };
        self.span.left + (mib - lo) as f64 / (hi - lo).max(1) as f64 * self.span.width
    }

    pub fn changed(&self) -> bool {
        (self.start, self.size) != self.from
    }

    /// The free space before and after the partition, within its room.
    pub fn gaps(&self) -> (u64, u64) {
        (
            self.start - self.room.lo,
            self.room.hi - self.start - self.size,
        )
    }
}

impl Partitioner {
    /// A press on a partition's edge, at window `x` in CSS pixels.
    pub fn press_edge(self, id: u32, edge: Edge, x: f32) {
        let Some(part) = self.part(id) else { return };
        let Some(room) = self.preview.with_untracked(|parts| room(parts, id)) else {
            return;
        };
        let base = self.geometry.get_untracked();
        let device = part.device;
        let side = match edge {
            Edge::Start => self.segs.with_untracked(|segs| {
                segs.iter()
                    .position(|s| s.key == SegKey::Part(id))
                    .and_then(|at| at.checked_sub(1))
                    .and_then(|at| segs.get(at))
                    .filter(|s| s.part.is_none())
                    .map(|s| s.key)
            }),
            Edge::End => Some(SegKey::Free { device, after: id }),
        };
        let Some(mine) = span_of(&base, SegKey::Part(id)) else {
            return;
        };
        let span = match side.and_then(|key| span_of(&base, key)) {
            Some(other) if edge == Edge::Start => Span {
                left: other.left,
                width: mine.right() - other.left,
            },
            Some(other) => Span {
                left: mine.left,
                width: other.right() - mine.left,
            },
            None => mine,
        };
        let range = match edge {
            Edge::Start => (room.lo, part.end()),
            Edge::End => (part.start, room.hi),
        };
        let px = f64::from(self.bar_px()).max(1.0) * span.width;
        self.drag.set(Some(Drag {
            part: id,
            edge,
            from: (part.start, part.size),
            start: part.start,
            size: part.size,
            room,
            x0: x,
            mib_per_px: (range.1 - range.0) as f64 / px.max(1.0),
            base,
            range,
            span,
        }));
    }

    /// The pointer moved with an edge held.
    pub fn drag_to(self, x: f32) {
        let Some(mut d) = self.drag.get_untracked() else {
            return;
        };
        let delta = f64::from(x - d.x0) * d.mib_per_px;
        let magnet = MAGNET_PX * d.mib_per_px;
        let snap = |v: f64, lo: u64, hi: u64| {
            let v = v.round().clamp(lo as f64, hi as f64);
            if v - lo as f64 <= magnet {
                lo
            } else if hi as f64 - v <= magnet {
                hi
            } else {
                v as u64
            }
        };
        let (from_start, from_size) = d.from;
        let r = d.room;
        match d.edge {
            Edge::End => {
                let lo = from_start + r.min;
                let hi = r.hi.min(from_start + r.max);
                let end = snap((from_start + from_size) as f64 + delta, lo, hi.max(lo));
                d.size = end - from_start;
            }
            Edge::Start => {
                let end = from_start + from_size;
                let lo = r.lo.max(end.saturating_sub(r.max));
                let hi = end - r.min;
                d.start = snap(from_start as f64 + delta, lo, hi.max(lo));
                d.size = end - d.start;
            }
        }
        if self
            .drag
            .with_untracked(|cur| cur.as_ref().map(|c| (c.start, c.size)))
            != Some((d.start, d.size))
        {
            self.drag.set(Some(d));
        }
    }

    /// The edge was let go: a changed partition queues a Resize/Move.
    pub fn release_edge(self) {
        let Some(d) = self.drag.get_untracked() else {
            return;
        };
        self.drag.set(None);
        if d.changed() {
            self.queue_resize(d.part, (d.start, d.size));
        }
    }

    pub fn cancel_drag(self) {
        self.drag.set(None);
    }

    pub fn dragging(self) -> bool {
        self.drag.with(Option::is_some)
    }
}
