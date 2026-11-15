use zgui::prelude::*;

use super::shape::Shape;
use super::studio::Studio;
use super::tree;

/// How many steps of undo are kept.
const DEPTH: usize = 100;

/// One step of undo: the document after a change, and what was selected before and after it,
/// so undoing a change selects what it changed.
#[derive(Clone, PartialEq, Debug)]
pub struct Step {
    shapes: Vec<Shape>,
    before: Vec<u32>,
    after: Vec<u32>,
}

impl Step {
    pub fn first(shapes: Vec<Shape>) -> Self {
        Self {
            shapes,
            before: Vec::new(),
            after: Vec::new(),
        }
    }
}

impl Studio {
    /// Records the document as one step of undo, if it changed since the last step. A drag
    /// changes the document on every move and commits once, when it ends.
    pub fn commit(self) {
        let now = self.shapes.get_untracked();
        let at = self.at.get_untracked();
        if self
            .history
            .with_untracked(|h| h.get(at).map(|s| &s.shapes) == Some(&now))
        {
            return;
        }
        let after = self.selection.get_untracked();
        let step = Step {
            shapes: now,
            before: self.settled.get_value(),
            after: after.clone(),
        };
        self.settled.set_value(after);
        self.history.update(|h| {
            h.truncate(at + 1);
            h.push(step);
            if h.len() > DEPTH {
                h.remove(0);
            }
        });
        self.at.set(self.history.with_untracked(|h| h.len() - 1));
    }

    /// Notes the selection as the one undo goes back to, unless a change to the document is
    /// still waiting to be committed.
    pub(super) fn settle(self) {
        let at = self.at.get_untracked();
        let clean = self.history.with_untracked(|h| {
            h.get(at)
                .is_some_and(|step| self.shapes.with_untracked(|now| step.shapes == *now))
        });
        if clean {
            self.settled.set_value(self.selection.get_untracked());
        }
    }

    pub fn can_undo(self) -> bool {
        self.at.get() > 0
    }

    pub fn can_redo(self) -> bool {
        self.at.get() + 1 < self.history.with(Vec::len)
    }

    /// Goes back one step and selects what was selected before it.
    pub fn undo(self) {
        let at = self.at.get_untracked();
        if at > 0 {
            let picked = self.history.with_untracked(|h| h[at].before.clone());
            self.restore(at - 1, picked);
        }
    }

    /// Goes forward one step and selects what was selected after it.
    pub fn redo(self) {
        let at = self.at.get_untracked() + 1;
        if let Some(picked) = self
            .history
            .with_untracked(|h| h.get(at).map(|s| s.after.clone()))
        {
            self.restore(at, picked);
        }
    }

    fn restore(self, at: usize, mut picked: Vec<u32>) {
        let Some(shapes) = self
            .history
            .with_untracked(|h| h.get(at).map(|s| s.shapes.clone()))
        else {
            return;
        };
        self.editing.set(None);
        self.renaming.set(None);
        picked.retain(|&id| tree::find(&shapes, id).is_some());
        self.shapes.set(shapes);
        self.selection.set(picked.clone());
        self.settled.set_value(picked);
        self.at.set(at);
    }
}
