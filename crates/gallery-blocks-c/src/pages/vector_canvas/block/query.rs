//! What the studio's state says about the selection and the page, for the views to read.

use zgui::prelude::*;

use super::geometry::Rect;
use super::shape::{Kind, Shape};
use super::studio::Studio;
use super::tree;

impl Studio {
    pub fn shape(self, id: u32) -> Option<Shape> {
        self.shapes.with(|s| tree::find(s, id).cloned())
    }

    pub fn shape_untracked(self, id: u32) -> Option<Shape> {
        self.shapes.with_untracked(|s| tree::find(s, id).cloned())
    }

    pub fn is_selected(self, id: u32) -> bool {
        self.selection.with(|s| s.contains(&id))
    }

    pub fn is_selected_untracked(self, id: u32) -> bool {
        self.selection.with_untracked(|s| s.contains(&id))
    }

    pub fn selected(self) -> Vec<Shape> {
        let ids = self.selection.get();
        self.shapes.with(|shapes| {
            ids.iter()
                .filter_map(|&id| tree::find(shapes, id).cloned())
                .collect()
        })
    }

    /// The one selected shape, when exactly one is.
    pub fn single(self) -> Option<Shape> {
        let ids = self.selection.get();
        match ids.as_slice() {
            [id] => self.shape(*id),
            _ => None,
        }
    }

    pub fn single_untracked(self) -> Option<Shape> {
        match self.selection.get_untracked().as_slice() {
            [id] => self.shape_untracked(*id),
            _ => None,
        }
    }

    pub fn selection_bounds(self) -> Option<Rect> {
        let ids = self.selection.get();
        self.shapes.with(|shapes| tree::bounds(shapes, &ids))
    }

    pub fn selection_bounds_untracked(self) -> Option<Rect> {
        let ids = self.selection.get_untracked();
        self.shapes
            .with_untracked(|shapes| tree::bounds(shapes, &ids))
    }

    /// The box a layer's outline is drawn as, and its rotation. A group is the upright box
    /// around what it holds.
    pub fn outline(self, id: u32) -> Option<(Rect, f64)> {
        self.shapes.with(|shapes| {
            let shape = tree::find(shapes, id)?;
            Some(match shape.kind {
                Kind::Group => (shape.bounds(), 0.0),
                _ => (shape.rect, shape.rotation),
            })
        })
    }

    /// The box the selection's handles sit on: one shape's own turned box, or the upright box
    /// around several.
    pub fn selection_frame(self) -> Option<(Rect, f64)> {
        match self.selection.get().as_slice() {
            [] => None,
            [id] => self.outline(*id),
            _ => self.selection_bounds().map(|b| (b, 0.0)),
        }
    }

    /// The box around everything on the page.
    pub fn content_bounds(self) -> Option<Rect> {
        self.shapes.with_untracked(|shapes| {
            let top: Vec<u32> = tree::children(shapes, None).map(|s| s.id).collect();
            tree::bounds(shapes, &top)
        })
    }
}
