//! Deleting, duplicating, hiding, locking and renaming layers.

use zgui::prelude::*;

use super::shape::Shape;
use super::studio::Studio;
use super::tree;

impl Studio {
    pub fn delete_selected(self) {
        let ids = self.selection.get_untracked();
        if ids.is_empty() {
            return;
        }
        self.shapes.update(|shapes| {
            let mut gone = ids.clone();
            for &id in &ids {
                gone.extend(tree::descendants(shapes, id));
            }
            shapes.retain(|s| !gone.contains(&s.id));
            tree::refit(shapes);
        });
        self.select_only(Vec::new());
        self.hover.set(None);
        self.commit();
    }

    /// Copies the selection, offset a little, just above the originals, and selects the copies.
    pub fn duplicate_selected(self) {
        let base = self.shapes.get_untracked();
        let roots = tree::roots(&base, &self.selection.get_untracked());
        if roots.is_empty() {
            return;
        }
        let mut shapes = base.clone();
        let mut copies = Vec::new();
        for root in roots {
            let mut family = vec![root];
            family.extend(tree::descendants(&base, root));
            let fresh: Vec<(u32, u32)> = family.iter().map(|&id| (id, self.fresh_id())).collect();
            let renumber = |id: u32| fresh.iter().find(|(old, _)| *old == id).map(|p| p.1);
            let mut clones: Vec<Shape> = base
                .iter()
                .filter(|s| family.contains(&s.id))
                .cloned()
                .map(|mut s| {
                    s.id = renumber(s.id).unwrap_or(s.id);
                    s.parent = s.parent.map(|p| renumber(p).unwrap_or(p));
                    s.rect = s.rect.offset(16.0, 16.0);
                    s.locked = false;
                    s
                })
                .collect();
            if let Some(first) = clones.first_mut() {
                first.name = format!("{} copy", first.name);
                copies.push(first.id);
            }
            let at = tree::index_of(&shapes, root).map_or(shapes.len(), |i| i + 1);
            for (offset, clone) in clones.drain(..).enumerate() {
                shapes.insert(at + offset, clone);
            }
        }
        tree::refit(&mut shapes);
        self.shapes.set(shapes);
        self.select_only(copies);
        self.commit();
    }

    pub fn toggle_visible(self, id: u32) {
        self.edit(&[id], |s| s.visible = !s.visible);
        self.commit();
    }

    pub fn toggle_locked(self, id: u32) {
        self.edit(&[id], |s| s.locked = !s.locked);
        if self.shapes.with_untracked(|s| tree::locked(s, id)) {
            self.selection.update(|ids| ids.retain(|&i| i != id));
        }
        self.commit();
    }

    pub fn rename(self, id: u32, name: String) {
        let name = name.trim().to_owned();
        if !name.is_empty() {
            self.edit(&[id], |s| s.name.clone_from(&name));
            self.commit();
        }
        self.renaming.set(None);
    }

    /// Keeps what was typed into a text layer; a layer left empty is removed.
    pub fn finish_text(self, id: u32, content: String) {
        self.editing.set(None);
        if content.trim().is_empty() {
            self.shapes.update(|shapes| {
                shapes.retain(|s| s.id != id);
                tree::refit(shapes);
            });
            self.selection.update(|ids| ids.retain(|&i| i != id));
        } else {
            self.edit(&[id], |s| {
                if let Some(text) = &mut s.text {
                    text.content.clone_from(&content);
                }
                if s.name.starts_with("Text ") || s.name == "Text" {
                    s.name = content.chars().take(28).collect();
                }
            });
        }
        self.commit();
    }
}
