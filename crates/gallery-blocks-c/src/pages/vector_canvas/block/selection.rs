use zgui::prelude::*;

use super::geometry::Rect;
use super::shape::Kind;
use super::studio::Studio;
use super::tree;

impl Studio {
    pub fn select_only(self, ids: Vec<u32>) {
        if self.selection.with_untracked(|s| *s != ids) {
            self.selection.set(ids);
        }
        self.renaming.set(None);
        self.settle();
    }

    pub fn toggle_selected(self, id: u32) {
        self.selection.update(|ids| {
            if let Some(at) = ids.iter().position(|&i| i == id) {
                ids.remove(at);
            } else {
                // A shape and a container it sits in are never selected together.
                let inside = self.shapes.with_untracked(|s| tree::ancestors(s, id));
                let holds = self.shapes.with_untracked(|s| tree::descendants(s, id));
                ids.retain(|i| !inside.contains(i) && !holds.contains(i));
                ids.push(id);
            }
        });
        self.settle();
    }

    pub fn clear_selection(self) {
        self.select_only(Vec::new());
    }

    /// Everything beside the first selected shape, or every frame and loose shape on the page.
    pub fn select_all(self) {
        let ids = self.shapes.with_untracked(|shapes| {
            let parent = self
                .selection
                .with_untracked(|s| s.first().copied())
                .and_then(|id| tree::find(shapes, id))
                .and_then(|s| s.parent);
            tree::children(shapes, parent)
                .filter(|s| !s.locked && s.visible)
                .map(|s| s.id)
                .collect()
        });
        self.select_only(ids);
    }

    /// What a rubber band may pick: the shapes inside frames, the loose shapes on the page, and
    /// frames the band wholly covers.
    pub fn marquee_hits(self, band: Rect) -> Vec<u32> {
        self.shapes.with_untracked(|shapes| {
            let mut hits = Vec::new();
            for top in tree::children(shapes, None) {
                if top.locked || !top.visible {
                    continue;
                }
                if top.kind != Kind::Frame {
                    if band.intersects(top.bounds()) {
                        hits.push(top.id);
                    }
                    continue;
                }
                let inner: Vec<u32> = tree::children(shapes, Some(top.id))
                    .filter(|s| !s.locked && s.visible && band.intersects(s.bounds()))
                    .map(|s| s.id)
                    .collect();
                let b = top.bounds();
                let covers = band.contains((b.x, b.y)) && band.contains((b.right(), b.bottom()));
                if covers {
                    hits.push(top.id);
                } else {
                    hits.extend(inner);
                }
            }
            hits
        })
    }
}
