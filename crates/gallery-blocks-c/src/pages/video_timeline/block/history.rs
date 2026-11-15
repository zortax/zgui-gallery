//! Undo and redo. Every edit replaces the clip list in one write and keeps the list it
//! replaced, so a step back is putting that list back.

use zgui::prelude::*;

use super::clip::Clip;
use super::cut::Fresh;
use super::editor::Editor;

/// How many steps are kept.
const DEPTH: usize = 100;

impl Editor {
    /// Runs `change` on a copy of the clips and puts the result on the timeline as one step.
    /// Returns whether anything changed. While a drag is under way it owns the clips, so a key
    /// or a button changes nothing until it ends.
    pub fn edit(self, change: impl FnOnce(&mut Vec<Clip>, Fresh)) -> bool {
        if self.dragging() {
            return false;
        }
        let before = self.clips.get_untracked();
        let mut after = before.clone();
        let mut fresh = move || self.fresh_id();
        change(&mut after, &mut fresh);
        self.record(before, after)
    }

    /// Puts `after` on the timeline, keeping `before` to undo to. A gesture that changed the
    /// clips as it went records the list it started from once, when it ends.
    pub fn record(self, before: Vec<Clip>, after: Vec<Clip>) -> bool {
        Editor::put(self.clips, after.clone());
        if before == after {
            return false;
        }
        self.invalidate_changes(&before, &after);
        self.undo.update_value(|undo| {
            undo.push(before);
            if undo.len() > DEPTH {
                undo.remove(0);
            }
        });
        self.redo.set_value(Vec::new());
        self.forget_missing();
        self.count_steps();
        true
    }

    pub fn undo(self) {
        self.travel(true);
    }

    pub fn redo(self) {
        self.travel(false);
    }

    fn travel(self, back: bool) {
        if self.dragging() {
            return;
        }
        let (from, to) = if back {
            (self.undo, self.redo)
        } else {
            (self.redo, self.undo)
        };
        let Some(list) = from.try_update_value(Vec::pop).flatten() else {
            return;
        };
        let now = self.clips.get_untracked();
        self.invalidate_changes(&now, &list);
        to.update_value(|stack| stack.push(now));
        self.clips.set(list);
        self.forget_missing();
        self.count_steps();
    }

    fn dragging(self) -> bool {
        self.gesture.with_value(Option::is_some)
    }

    /// Drops a selection whose clip an edit took away.
    fn forget_missing(self) {
        if let Some(id) = self.selected.get_untracked()
            && self.clip_untracked(id).is_none()
        {
            self.selected.set(None);
        }
    }

    fn count_steps(self) {
        let steps = (
            self.undo.with_value(Vec::len),
            self.redo.with_value(Vec::len),
        );
        Editor::put(self.steps, steps);
    }
}
