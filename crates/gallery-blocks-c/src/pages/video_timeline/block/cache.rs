//! The render cache: stretches of the timeline whose frames the viewer has drawn since they
//! last changed, shown as a strip along the ruler. Playing fills it; an edit empties the
//! stretch it touched.

use zgui::prelude::*;

use super::clip::Clip;
use super::editor::Editor;

impl Editor {
    /// Marks a frame drawn.
    pub fn cache_frame(self, frame: i64) {
        if !self.caching.get_untracked()
            || self
                .cached
                .with_untracked(|c| c.iter().any(|(a, b)| (*a..*b).contains(&frame)))
        {
            return;
        }
        self.cached.update(|ranges| {
            ranges.push((frame, frame + 1));
            ranges.sort_unstable();
            let mut merged: Vec<(i64, i64)> = Vec::with_capacity(ranges.len());
            for &(a, b) in ranges.iter() {
                match merged.last_mut() {
                    Some(last) if a <= last.1 => last.1 = last.1.max(b),
                    _ => merged.push((a, b)),
                }
            }
            *ranges = merged;
        });
    }

    /// Forgets frames `a..b`.
    pub fn invalidate(self, a: i64, b: i64) {
        let hit = self
            .cached
            .with_untracked(|c| c.iter().any(|(x, y)| *x < b && *y > a));
        if !hit {
            return;
        }
        self.cached.update(|ranges| {
            *ranges = ranges
                .iter()
                .flat_map(|&(x, y)| [(x, y.min(a)), (x.max(b), y)])
                .filter(|(x, y)| x < y)
                .collect();
        });
    }

    pub fn clear_cache(self) {
        Editor::put(self.cached, Vec::new());
    }

    /// How many frames are cached.
    pub fn cached_frames(self) -> i64 {
        self.cached.with(|c| c.iter().map(|(a, b)| b - a).sum())
    }

    /// Forgets the picture wherever a video clip differs between two lists of clips.
    pub(super) fn invalidate_changes(self, before: &[Clip], after: &[Clip]) {
        let changed = |from: &[Clip], to: &[Clip]| -> Vec<(i64, i64)> {
            from.iter()
                .filter(|c| c.track.is_video() && !to.contains(c))
                .map(|c| (c.start, c.end()))
                .collect()
        };
        for (a, b) in changed(before, after)
            .into_iter()
            .chain(changed(after, before))
        {
            self.invalidate(a, b);
        }
    }
}
