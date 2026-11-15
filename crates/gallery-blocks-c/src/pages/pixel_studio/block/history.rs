use zgui::prelude::*;

use super::raster::PxRect;
use super::sprite::Sprite;
use super::studio::Studio;

/// How many steps of undo are kept.
const DEPTH: usize = 100;

/// One step of undo: the sprite after a change, and where the selection was before and after
/// it. Only a move of the selected pixels moves the selection, so only undoing or redoing a
/// move puts the selection back.
#[derive(Clone, PartialEq, Debug)]
pub struct Step {
    sprite: Sprite,
    selection: (Option<PxRect>, Option<PxRect>),
}

impl Step {
    pub fn first(sprite: Sprite) -> Self {
        Self {
            sprite,
            selection: (None, None),
        }
    }
}

impl Studio {
    /// Records the sprite as one step of undo, if it changed since the last step. A stroke
    /// changes the sprite on every move and commits once, when the button comes up, so one
    /// stroke is one step.
    pub fn commit(self) {
        self.record(self.selection.get_untracked());
    }

    /// Records a move of the selected pixels, which took the selection from `before` to where
    /// it is now.
    pub fn commit_move(self, before: PxRect) {
        self.record(Some(before));
    }

    fn record(self, before: Option<PxRect>) {
        let at = self.at.get_untracked();
        let same = self.history.with_untracked(|h| {
            self.sprite
                .with_untracked(|now| h.get(at).is_some_and(|step| step.sprite == *now))
        });
        if same {
            return;
        }
        let step = Step {
            sprite: self.sprite.get_untracked(),
            selection: (before, self.selection.get_untracked()),
        };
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

    /// Steps back, unless a drag on the canvas is still going.
    pub fn undo(self) {
        let at = self.at.get_untracked();
        if at == 0 || self.drag.with_untracked(Option::is_some) {
            return;
        }
        let undone = self.history.with_untracked(|h| h[at].selection);
        self.restore(at - 1);
        if undone.0 != undone.1 {
            self.place_selection(undone.0);
        }
    }

    pub fn redo(self) {
        let at = self.at.get_untracked() + 1;
        if self.drag.with_untracked(Option::is_some) {
            return;
        }
        let Some(redone) = self
            .history
            .with_untracked(|h| h.get(at).map(|s| s.selection))
        else {
            return;
        };
        self.restore(at);
        if redone.0 != redone.1 {
            self.place_selection(redone.1);
        }
    }

    /// Puts step `at` back. The frame and the layer being edited stay, when they still exist.
    fn restore(self, at: usize) {
        let Some(sprite) = self
            .history
            .with_untracked(|h| h.get(at).map(|s| s.sprite.clone()))
        else {
            return;
        };
        self.pending.set(None);
        self.renaming.set(None);
        let frames = sprite.frames.len();
        if self.frame.get_untracked() >= frames {
            self.frame.set(frames - 1);
        }
        if sprite.position(self.layer.get_untracked()).is_none()
            && let Some(layer) = sprite.layers.last()
        {
            self.layer.set(layer.id);
        }
        self.sprite.set(sprite);
        self.at.set(at);
    }
}
