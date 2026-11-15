use zgui::prelude::*;

use super::rect::Rect;
use super::tree::Id;
use super::usage::Usage;

impl Usage {
    /// The folder a click on the map opens, when it lands on `id`: a folder's name strip or
    /// frame opens that folder, and a file opens the folder it is in one level down from the
    /// folder shown, so the map goes down a level at a time. `None` for a file of the folder
    /// shown.
    pub fn opens(self, id: Id) -> Option<Id> {
        let tree = self.tree_untracked();
        let current = self.folder.get_untracked();
        let target = if tree.node(id).folder {
            id
        } else {
            let trail = tree.trail(id);
            let at = trail.iter().position(|&step| step == current)?;
            *trail.get(at + 1)?
        };
        let node = tree.node(target);
        (target != current && node.folder && !node.children.is_empty()).then_some(target)
    }

    /// Opens a folder: the map moves there, zooming from wherever the folder is on screen now
    /// when it is inside the folder shown, or out of the folder left when it contains it.
    pub fn open(self, target: Id) {
        let current = self.folder.get_untracked();
        if target == current {
            return;
        }
        self.history.update(|h| h.push(current));
        self.go(current, target);
    }

    /// One folder up.
    pub fn up(self) {
        let tree = self.tree_untracked();
        if let Some(parent) = tree.node(self.folder.get_untracked()).parent {
            self.open(parent);
        }
    }

    /// The folder shown before this one.
    pub fn back(self) {
        let Some(target) = self.history.with_untracked(|h| h.last().copied()) else {
            return;
        };
        self.history.update(|h| {
            h.pop();
        });
        self.go(self.folder.get_untracked(), target);
    }

    fn go(self, from: Id, to: Id) {
        let tree = self.tree_untracked();
        self.hovered.set(None);
        let (w, h) = self.stage_size.get_untracked();
        // Where a folder that is not on the map would have been: the middle of the stage.
        let middle = Rect::new(w * 0.3, h * 0.3, w * 0.4, h * 0.4);
        if tree.within(to, from) {
            // Deeper: the cell of the folder, or of the innermost folder around it on screen.
            let cell = tree
                .trail(to)
                .into_iter()
                .rev()
                .find_map(|id| self.frame.with_untracked(|f| f.rect(id)));
            self.jump();
            self.folder.set(to);
            self.zoom_in_from(cell.unwrap_or(middle));
        } else {
            self.jump();
            self.folder.set(to);
            if tree.within(from, to) {
                // Shallower: where the folder left sits in the new map, or the innermost
                // folder around it that is drawn.
                let layout = self.layout.get_untracked();
                let cell = tree
                    .trail(from)
                    .into_iter()
                    .rev()
                    .find_map(|id| layout.iter().find(|c| c.id == id).map(|c| c.rect));
                self.zoom_out_of(cell.unwrap_or(middle));
            }
        }
    }
}
