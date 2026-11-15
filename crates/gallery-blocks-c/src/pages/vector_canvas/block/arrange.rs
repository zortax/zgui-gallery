//! Grouping and stacking order.

use zgui::prelude::*;

use super::geometry::Rect;
use super::shape::{Kind, Shape};
use super::studio::Studio;
use super::tree;

impl Studio {
    /// Whether every selected shape shares one container, which grouping needs.
    pub fn can_group(self) -> bool {
        self.selection.track();
        self.shapes.track();
        self.can_group_untracked()
    }

    pub fn can_ungroup(self) -> bool {
        let ids = self.selection.get();
        self.shapes.with(|shapes| {
            ids.iter()
                .any(|&id| tree::find(shapes, id).is_some_and(|s| s.kind == Kind::Group))
        })
    }

    /// Puts the selected shapes in a new group where the topmost of them was.
    pub fn group_selected(self) {
        if !self.can_group_untracked() {
            return;
        }
        let ids = self.selection.get_untracked();
        let id = self.fresh_id();
        self.shapes.update(|shapes| {
            let parent = tree::find(shapes, ids[0]).and_then(|s| s.parent);
            let top = ids
                .iter()
                .filter_map(|&i| tree::index_of(shapes, i))
                .max()
                .unwrap_or(shapes.len() - 1);
            let count = shapes.iter().filter(|s| s.kind == Kind::Group).count();
            let mut group = Shape::new(
                id,
                Kind::Group,
                &format!("Group {}", count + 1),
                Rect::default(),
            );
            group.parent = parent;
            shapes.insert(top + 1, group);
            for shape in shapes.iter_mut().filter(|s| ids.contains(&s.id)) {
                shape.parent = Some(id);
            }
            tree::refit(shapes);
        });
        self.collapsed.update(|c| c.retain(|&i| i != id));
        self.select_only(vec![id]);
        self.commit();
    }

    fn can_group_untracked(self) -> bool {
        let ids = self.selection.get_untracked();
        self.shapes.with_untracked(|shapes| {
            let mut parents = ids
                .iter()
                .filter_map(|&id| tree::find(shapes, id))
                .map(|s| s.parent);
            let first = parents.next();
            first.is_some() && parents.all(|p| Some(p) == first)
        })
    }

    /// Lifts the children of each selected group into its place and removes the group.
    pub fn ungroup_selected(self) {
        let ids = self.selection.get_untracked();
        let mut freed = Vec::new();
        self.shapes.update(|shapes| {
            for &id in &ids {
                let Some(group) = tree::find(shapes, id).filter(|s| s.kind == Kind::Group) else {
                    continue;
                };
                let parent = group.parent;
                let kids: Vec<Shape> = tree::children(shapes, Some(id)).cloned().collect();
                shapes.retain(|s| s.parent != Some(id));
                let at = tree::index_of(shapes, id).unwrap_or(shapes.len());
                for (offset, mut kid) in kids.into_iter().enumerate() {
                    kid.parent = parent;
                    freed.push(kid.id);
                    shapes.insert(at + offset, kid);
                }
                shapes.retain(|s| s.id != id);
            }
            tree::refit(shapes);
        });
        if !freed.is_empty() {
            self.select_only(freed);
            self.commit();
        }
    }

    /// Whether some selected shape has a sibling above (or below) it to pass.
    pub fn can_restack(self, up: bool) -> bool {
        let ids = self.selection.get();
        self.shapes
            .with(|shapes| ids.iter().any(|&id| neighbour(shapes, id, up).is_some()))
    }

    /// Moves each selected shape one step up or down among its siblings.
    pub fn restack(self, up: bool) {
        let ids = self.selection.get_untracked();
        let before = self.shapes.get_untracked();
        self.shapes.update(|shapes| {
            let mut order: Vec<u32> = ids.clone();
            // Stepping up starts from the top, so two neighbours do not swap back.
            order.sort_by_key(|&id| tree::index_of(shapes, id));
            if up {
                order.reverse();
            }
            for id in order {
                let (Some(from), Some(to)) =
                    (tree::index_of(shapes, id), neighbour(shapes, id, up))
                else {
                    continue;
                };
                if ids.contains(&shapes[to].id) {
                    continue;
                }
                let shape = shapes.remove(from);
                shapes.insert(to, shape);
            }
        });
        if self.shapes.with_untracked(|s| *s != before) {
            self.commit();
        }
    }
}

/// The list index of the next sibling of `id` above or below it.
fn neighbour(shapes: &[Shape], id: u32, up: bool) -> Option<usize> {
    let at = tree::index_of(shapes, id)?;
    let parent = shapes[at].parent;
    if up {
        (at + 1..shapes.len()).find(|&i| shapes[i].parent == parent)
    } else {
        (0..at).rev().find(|&i| shapes[i].parent == parent)
    }
}
