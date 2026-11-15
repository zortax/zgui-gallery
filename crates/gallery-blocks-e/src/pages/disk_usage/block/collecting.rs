use zgui::prelude::*;

use super::tree::Id;
use super::usage::Usage;

impl Usage {
    /// Puts an entry in the collector. A folder takes the place of anything inside it that was
    /// collected already, and an entry inside a collected folder is in it already.
    pub fn collect(self, id: Id) {
        let tree = self.tree_untracked();
        let folder = self.folder.get_untracked();
        if tree.within(folder, id) {
            // The folder shown, or one around it: not something to drag out of itself.
            return;
        }
        if self
            .collected
            .with_untracked(|c| c.iter().any(|&held| tree.within(id, held)))
        {
            return;
        }
        self.collected.update(|c| {
            c.retain(|&held| !tree.within(held, id));
            c.push(id);
        });
    }

    pub fn uncollect(self, id: Id) {
        self.collected.update(|c| c.retain(|&held| held != id));
    }

    pub fn clear_collector(self) {
        self.collected.set(Vec::new());
    }

    /// Whether `id` is in the collector, itself or inside a collected folder.
    pub fn is_collected(self, id: Id) -> bool {
        let tree = self.tree_untracked();
        self.collected
            .with(|c| c.iter().any(|&held| tree.within(id, held)))
    }

    /// How much deleting the collected entries frees.
    pub fn reclaimable(self) -> u64 {
        self.sizes.with(|s| {
            self.collected
                .with(|c| c.iter().map(|&id| s.bytes(id)).sum())
        })
    }

    fn reclaimable_untracked(self) -> u64 {
        self.sizes.with_untracked(|s| {
            self.collected
                .with_untracked(|c| c.iter().map(|&id| s.bytes(id)).sum())
        })
    }

    /// Asks before deleting what was collected.
    pub fn ask_delete(self) {
        let count = self.collected.with_untracked(Vec::len);
        if count > 0 {
            self.asked.set((count, self.reclaimable_untracked()));
            self.confirming.set(true);
        }
    }

    /// Deletes everything in the collector, and answers how many entries and bytes that was.
    /// The map eases the cells away and lets the others take the room.
    pub fn delete(self) -> (usize, u64) {
        let gone = self.collected.get_untracked();
        let bytes = self.reclaimable_untracked();
        let volume = self.volume.get_untracked();
        let tree = self.tree_untracked();
        self.deleted
            .update(|d| d[volume].extend(gone.iter().copied()));
        self.collected.set(Vec::new());
        self.hovered.set(None);
        // A folder that was deleted cannot be shown or gone back to.
        let alive = |id: Id| !gone.iter().any(|&g| tree.within(id, g));
        self.history.update(|h| h.retain(|&id| alive(id)));
        let shown = self.folder.get_untracked();
        if !alive(shown) {
            let parent = tree.trail(shown).into_iter().rev().find(|&id| alive(id));
            self.jump();
            self.folder.set(parent.unwrap_or(0));
        }
        (gone.len(), bytes)
    }
}
