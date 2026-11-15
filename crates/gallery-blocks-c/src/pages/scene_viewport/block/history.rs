use zgui::prelude::*;

use super::editor::Editor;
use super::model::{Object, Pick, World};
use super::outline::Row;

/// How many steps of undo are kept.
const DEPTH: usize = 64;

/// One step of undo: the scene after a change, what it was called, and what was selected before
/// and after it, so undoing a change selects what it touched. The camera is a view, not part of
/// the scene, and is left where it is, as in every 3D editor.
#[derive(Clone, PartialEq, Debug)]
pub struct Step {
    pub label: String,
    objects: Vec<Object>,
    world: World,
    before: Pick,
    after: Pick,
}

impl Step {
    pub fn first(objects: Vec<Object>, world: World, pick: Pick) -> Self {
        Self {
            label: "Open scene".to_owned(),
            objects,
            world,
            before: pick,
            after: pick,
        }
    }
}

impl Editor {
    /// Records the scene as one step of undo, if it changed since the last step. A scrub changes
    /// the scene on every move and commits once, when it ends.
    pub fn commit(self, label: impl Into<String>) {
        let objects = self.objects.get_untracked();
        let world = self.world.get_untracked();
        let at = self.at.get_untracked();
        let same = self.history.with_untracked(|h| {
            h.get(at)
                .is_some_and(|s| s.objects == objects && s.world == world)
        });
        if same {
            return;
        }
        let after = self.pick.get_untracked();
        let step = Step {
            label: label.into(),
            objects,
            world,
            before: self.settled.get_value(),
            after,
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

    pub fn can_undo(self) -> bool {
        self.at.get() > 0
    }

    pub fn can_redo(self) -> bool {
        self.at.get() + 1 < self.history.with(Vec::len)
    }

    /// Notes the selection as the one undo goes back to, unless a change is still waiting to be
    /// committed.
    pub(super) fn settle(self) {
        let at = self.at.get_untracked();
        let clean = self.history.with_untracked(|h| {
            h.get(at).is_some_and(|s| {
                self.objects.with_untracked(|o| *o == s.objects)
                    && self.world.with_untracked(|w| *w == s.world)
            })
        });
        if clean {
            self.settled.set_value(self.pick.get_untracked());
        }
    }

    /// Goes back one step and selects what was selected before it.
    pub fn undo(self) {
        let at = self.at.get_untracked();
        if at > 0 {
            let before = self.history.with_untracked(|h| h[at].before);
            self.restore(at - 1, Some(before));
        }
    }

    pub fn redo(self) {
        self.restore(self.at.get_untracked() + 1, None);
    }

    /// Goes to step `at` of the history, as the history list does when a step is clicked, and
    /// selects `pick`, or what was selected after that step.
    pub fn restore(self, at: usize, pick: Option<Pick>) {
        let Some(step) = self.history.with_untracked(|h| h.get(at).cloned()) else {
            return;
        };
        self.renaming.set(None);
        let pick = match pick.unwrap_or(step.after) {
            Pick::Object(id) if !step.objects.iter().any(|o| o.id == id) => Pick::Nothing,
            other => other,
        };
        self.objects.set(step.objects);
        Editor::put(self.world, step.world);
        Editor::put(self.pick, pick);
        Editor::put(self.cursor, Row::of(pick));
        self.settled.set_value(pick);
        self.at.set(at);
    }
}
