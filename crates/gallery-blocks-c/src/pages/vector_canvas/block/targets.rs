use zgui::prelude::*;

use super::geometry::Rect;
use super::shape::{Kind, Shape};
use super::studio::Studio;
use super::tree;

/// The shapes a moving selection lines up with, the siblings it measures gaps to, and the frame
/// it sits in.
pub fn surroundings(shapes: &[Shape], roots: &[u32]) -> (Vec<Rect>, Vec<Rect>, Option<Rect>) {
    let mut moving: Vec<u32> = roots.to_vec();
    for &root in roots {
        moving.extend(tree::descendants(shapes, root));
        // A group around the selection grows with it, so it is nothing to line up with.
        moving.extend(
            tree::ancestors(shapes, root)
                .into_iter()
                .filter(|&a| tree::find(shapes, a).is_some_and(|s| s.kind == Kind::Group)),
        );
    }
    let still = |s: &&Shape| !moving.contains(&s.id) && !tree::hidden(shapes, s.id);
    let targets = shapes.iter().filter(still).map(Shape::bounds).collect();
    let parent = roots
        .first()
        .and_then(|&id| tree::find(shapes, id))
        .and_then(|s| s.parent);
    let neighbours = tree::children(shapes, parent)
        .filter(still)
        .map(Shape::bounds)
        .collect();
    let frame = parent
        .and_then(|p| tree::find(shapes, p))
        .filter(|s| s.kind == Kind::Frame)
        .map(Shape::bounds);
    (targets, neighbours, frame)
}

/// What a handle acts on: the document as it is, the selected layers that are not locked, and
/// the box around them.
pub fn subject(studio: Studio) -> Option<(Vec<Shape>, Vec<u32>, Rect)> {
    let base = studio.shapes.get_untracked();
    let roots: Vec<u32> = tree::roots(&base, &studio.selection.get_untracked())
        .into_iter()
        .filter(|&id| !tree::locked(&base, id))
        .collect();
    let start = tree::bounds(&base, &roots)?;
    Some((base, roots, start))
}
