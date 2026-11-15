//! Snapping: a dragged edge that comes within a few pixels of the playhead, a mark or another
//! clip's edge jumps to it, and a line shows where.

use zgui::prelude::*;

use super::editor::Editor;

/// How close an edge has to come to snap, in pixels.
const REACH: f64 = 8.0;

impl Editor {
    /// The frames edges snap to: the start, the playhead, the marks, and both ends of every clip
    /// but `except`.
    fn targets(self, except: &[u32]) -> Vec<i64> {
        let marks = self.marks.get_untracked();
        let mut targets = vec![0, self.playhead.get_untracked()];
        targets.extend(marks.mark_in);
        targets.extend(marks.mark_out);
        self.clips.with_untracked(|clips| {
            for c in clips.iter().filter(|c| !except.contains(&c.id)) {
                targets.extend([c.start, c.end()]);
            }
        });
        targets
    }

    /// Of `edges`, the frames of what is being dragged, finds the one nearest a target within
    /// reach and returns how far to shift to land on it, showing the snap line there. With
    /// snapping off, or nothing in reach, the shift is zero and the line goes.
    pub fn snap_shift(self, edges: &[i64], except: &[u32]) -> i64 {
        let reach = REACH / self.view.get_untracked().ppf;
        let mut best: Option<(i64, i64)> = None;
        if self.snapping.get_untracked() {
            for target in self.targets(except) {
                for &edge in edges {
                    let shift = target - edge;
                    if (shift as f64).abs() <= reach
                        && best.is_none_or(|(b, _)| shift.abs() < b.abs())
                    {
                        best = Some((shift, target));
                    }
                }
            }
        }
        Editor::put(self.snap, best.map(|(_, at)| at));
        best.map_or(0, |(shift, _)| shift)
    }
}
