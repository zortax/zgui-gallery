use zgui::prelude::*;

use super::data::RECENT_SLOTS;
use super::lab::Lab;
use super::paint::Paint;

/// How many colours the history keeps, so the status line's two-digit count always fits.
const DEPTH: usize = 99;

/// Undo, redo and the recent colours. A drag changes the colour on every move but is
/// recorded once, when it ends: that is what `commit` is for.
impl Lab {
    /// Records the colour as a step of the history and as a recent colour, if it changed.
    pub fn commit(self) {
        let paint = self.paint.get_untracked();
        let at = self.at.get_untracked();
        if self.history.with_untracked(|h| h[at].same(paint)) {
            return;
        }
        self.history.update(|history| {
            history.truncate(at + 1);
            history.push(paint);
            if history.len() > DEPTH {
                history.remove(0);
            }
        });
        self.at
            .set(self.history.with_untracked(|history| history.len() - 1));
        self.recent.update(|recent| {
            recent.retain(|p| !p.same(paint));
            recent.insert(0, paint);
            recent.truncate(RECENT_SLOTS);
        });
    }

    /// The colour before this one: the last recorded colour while an edit is in progress,
    /// and the one recorded before it otherwise.
    pub fn previous(self) -> Paint {
        let at = self.at.get();
        let paint = self.paint.get();
        self.history.with(|history| {
            if history[at].same(paint) {
                history[at.saturating_sub(1)]
            } else {
                history[at]
            }
        })
    }

    pub fn can_undo(self) -> bool {
        self.at.get() > 0
    }

    pub fn can_redo(self) -> bool {
        self.at.get() + 1 < self.history.with(Vec::len)
    }

    pub fn undo(self) {
        self.commit();
        let at = self.at.get_untracked();
        if at > 0 {
            self.step_to(at - 1);
        }
    }

    pub fn redo(self) {
        let at = self.at.get_untracked();
        if at + 1 < self.history.with_untracked(Vec::len) {
            self.step_to(at + 1);
        }
    }

    fn step_to(self, at: usize) {
        self.at.set(at);
        self.set_paint(self.history.with_untracked(|history| history[at]));
    }
}
