//! Moving between frames, and adding, copying and removing them.

use zgui::prelude::*;

use super::sprite::empty_cel;
use super::studio::Studio;

/// The timeline holds this many frames.
pub const MAX_FRAMES: usize = 12;

impl Studio {
    pub fn go_to_frame(self, frame: usize) {
        let count = self.frames.with_untracked(Vec::len);
        if frame < count {
            Studio::put(self.frame, frame);
        }
    }

    /// The next or previous frame, round the loop.
    pub fn step_frame(self, forward: bool) {
        let count = self.frames.with_untracked(Vec::len).max(1);
        let at = self.frame.get_untracked();
        self.go_to_frame(if forward {
            (at + 1) % count
        } else {
            (at + count - 1) % count
        });
    }

    pub fn can_add_frame(self) -> bool {
        self.frames.with(Vec::len) < MAX_FRAMES
    }

    pub fn can_delete_frame(self) -> bool {
        self.frames.with(Vec::len) > 1
    }

    /// Adds a frame after the current one and goes to it: empty, or a copy of the current one.
    pub fn add_frame(self, copy: bool) {
        if !self.can_add_frame_untracked() {
            return;
        }
        let id = self.fresh_id();
        let at = self.frame.get_untracked();
        self.sprite.update(|s| {
            s.frames.insert(at + 1, id);
            for layer in &mut s.layers {
                let cel = if copy {
                    layer.cels[at].clone()
                } else {
                    empty_cel()
                };
                layer.cels.insert(at + 1, cel);
            }
        });
        self.frame.set(at + 1);
        self.commit();
    }

    /// Removes the current frame; the one before it becomes current.
    pub fn delete_frame(self) {
        let at = self.frame.get_untracked();
        if self.frames.with_untracked(Vec::len) < 2 {
            return;
        }
        self.sprite.update(|s| {
            s.frames.remove(at);
            for layer in &mut s.layers {
                layer.cels.remove(at);
            }
        });
        self.frame.set(at.saturating_sub(1));
        self.commit();
    }

    fn can_add_frame_untracked(self) -> bool {
        self.frames.with_untracked(Vec::len) < MAX_FRAMES
    }
}
