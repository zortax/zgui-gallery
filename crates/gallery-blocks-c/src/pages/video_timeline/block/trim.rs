//! Trimming: dragging either end of a clip, and its partner's, within what the neighbours, the
//! source and the shortest length allow, with the change and the new length shown beside the
//! edge.

use zgui::prelude::*;

use super::clip::Clip;
use super::cut::{self, MIN_LEN};
use super::editor::Editor;
use super::hit::Side;
use super::kinds::TrimReadout;

impl Editor {
    pub(super) fn drag_trim(self, id: u32, group: &[u32], side: Side, origin: &[Clip], x: f64) {
        let Some(held) = origin.iter().find(|c| c.id == id).copied() else {
            return;
        };
        let pointer = self.view.get_untracked().frame_at(x).round() as i64;
        let edge = match side {
            Side::Head => held.start,
            Side::Tail => held.end(),
        };
        let wanted = pointer - edge;
        let wanted = wanted + self.snap_shift(&[edge + wanted], group);
        // Every clip of the group has its own limits: the clips beside it, the ends of its
        // source and the shortest length. The shift is the one all of them allow.
        let (mut low, mut high) = (i64::MIN, i64::MAX);
        for c in origin.iter().filter(|c| group.contains(&c.id)) {
            let (before, after) = cut::room(origin, c);
            let (lo, hi) = match side {
                Side::Head => {
                    let source = (c.src_in as f64 * 100.0 / c.fx.speed).floor() as i64;
                    ((before - c.start).max(-source), c.len - MIN_LEN)
                }
                Side::Tail => (MIN_LEN - c.len, (after - c.end()).min(c.max_len() - c.len)),
            };
            low = low.max(lo);
            high = high.min(hi);
        }
        let shift = wanted.clamp(low, high.max(low));
        let mut trimmed = origin.to_vec();
        for c in trimmed.iter_mut().filter(|c| group.contains(&c.id)) {
            match side {
                Side::Head => {
                    c.src_in += c.source_len(shift);
                    c.start += shift;
                    c.len -= shift;
                }
                Side::Tail => c.len += shift,
            }
        }
        let len = held.len + if side == Side::Head { -shift } else { shift };
        Editor::put(
            self.trim,
            Some(TrimReadout {
                edge: edge + shift,
                track: held.track,
                delta: len - held.len,
                len,
            }),
        );
        Editor::put(self.clips, trimmed);
    }
}
