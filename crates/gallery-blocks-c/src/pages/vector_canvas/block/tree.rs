//! The document is one flat list in stacking order, bottom first, and each shape names its
//! parent. These read the tree out of that list.

use super::geometry::Rect;
use super::shape::{Kind, Shape};

pub fn find(shapes: &[Shape], id: u32) -> Option<&Shape> {
    shapes.iter().find(|s| s.id == id)
}

pub fn index_of(shapes: &[Shape], id: u32) -> Option<usize> {
    shapes.iter().position(|s| s.id == id)
}

/// The direct children of `parent` (the page itself for `None`), bottom first.
pub fn children(shapes: &[Shape], parent: Option<u32>) -> impl Iterator<Item = &Shape> {
    shapes.iter().filter(move |s| s.parent == parent)
}

/// The shapes painted directly inside `within` (the page itself for `None`), in the order they
/// are painted: each group before what it holds. A frame paints and clips its own contents, so
/// what a frame holds is left out.
pub fn paint_order(shapes: &[Shape], within: Option<u32>) -> Vec<u32> {
    fn walk(shapes: &[Shape], parent: Option<u32>, out: &mut Vec<u32>) {
        for child in children(shapes, parent) {
            out.push(child.id);
            if child.kind != Kind::Frame {
                walk(shapes, Some(child.id), out);
            }
        }
    }
    let mut out = Vec::new();
    walk(shapes, within, &mut out);
    out
}

/// The frame whose box clips `id`, if it sits in one.
pub fn clipping_frame(shapes: &[Shape], id: u32) -> Option<u32> {
    ancestors(shapes, id)
        .into_iter()
        .find(|&a| find(shapes, a).is_some_and(|s| s.kind == Kind::Frame))
}

/// The rows of the layers panel, top of the stack first, with their depth. What a folded
/// container holds is left out.
pub fn layer_rows(shapes: &[Shape], folded: &[u32]) -> Vec<(u32, usize)> {
    fn walk(
        shapes: &[Shape],
        parent: Option<u32>,
        depth: usize,
        folded: &[u32],
        out: &mut Vec<(u32, usize)>,
    ) {
        let kids: Vec<&Shape> = children(shapes, parent).collect();
        for kid in kids.into_iter().rev() {
            out.push((kid.id, depth));
            if kid.kind.is_container() && !folded.contains(&kid.id) {
                walk(shapes, Some(kid.id), depth + 1, folded, out);
            }
        }
    }
    let mut out = Vec::with_capacity(shapes.len());
    walk(shapes, None, 0, folded, &mut out);
    out
}

/// Everything inside `id`, at any depth.
pub fn descendants(shapes: &[Shape], id: u32) -> Vec<u32> {
    let mut out = Vec::new();
    let mut stack = vec![id];
    while let Some(parent) = stack.pop() {
        for child in children(shapes, Some(parent)) {
            out.push(child.id);
            stack.push(child.id);
        }
    }
    out
}

/// The containers `id` sits in, innermost first.
pub fn ancestors(shapes: &[Shape], id: u32) -> Vec<u32> {
    let mut out = Vec::new();
    let mut at = find(shapes, id).and_then(|s| s.parent);
    while let Some(parent) = at {
        out.push(parent);
        at = find(shapes, parent).and_then(|s| s.parent);
    }
    out
}

pub fn depth(shapes: &[Shape], id: u32) -> usize {
    ancestors(shapes, id).len()
}

/// Hidden or locked, by itself or by a container it sits in.
pub fn hidden(shapes: &[Shape], id: u32) -> bool {
    std::iter::once(id)
        .chain(ancestors(shapes, id))
        .any(|i| find(shapes, i).is_some_and(|s| !s.visible))
}

pub fn locked(shapes: &[Shape], id: u32) -> bool {
    std::iter::once(id)
        .chain(ancestors(shapes, id))
        .any(|i| find(shapes, i).is_some_and(|s| s.locked))
}

/// What a click on `id` selects: the outermost group it sits in below its frame, as in most
/// design tools. A deep click (Ctrl) selects the shape itself.
pub fn click_target(shapes: &[Shape], id: u32) -> u32 {
    let mut target = id;
    for parent in ancestors(shapes, id) {
        match find(shapes, parent).map(|s| s.kind) {
            Some(Kind::Group) => target = parent,
            _ => break,
        }
    }
    target
}

/// Removes ids whose container is also in the list, so a move or a delete touches each shape
/// once.
pub fn roots(shapes: &[Shape], ids: &[u32]) -> Vec<u32> {
    ids.iter()
        .copied()
        .filter(|&id| !ancestors(shapes, id).iter().any(|a| ids.contains(a)))
        .collect()
}

/// The box around several shapes, rotation included.
pub fn bounds(shapes: &[Shape], ids: &[u32]) -> Option<Rect> {
    ids.iter()
        .filter_map(|&id| find(shapes, id))
        .map(Shape::bounds)
        .reduce(Rect::union)
}

/// Fits every group to what it holds, innermost first, and drops groups left empty.
pub fn refit(shapes: &mut Vec<Shape>) {
    loop {
        let empty: Vec<u32> = shapes
            .iter()
            .filter(|s| s.kind == Kind::Group && children(shapes, Some(s.id)).next().is_none())
            .map(|s| s.id)
            .collect();
        if empty.is_empty() {
            break;
        }
        shapes.retain(|s| !empty.contains(&s.id));
    }
    let mut groups: Vec<(usize, u32)> = shapes
        .iter()
        .filter(|s| s.kind == Kind::Group)
        .map(|s| (depth(shapes, s.id), s.id))
        .collect();
    groups.sort_by_key(|g| std::cmp::Reverse(g.0));
    for (_, id) in groups {
        let kids: Vec<u32> = children(shapes, Some(id)).map(|s| s.id).collect();
        if let (Some(rect), Some(at)) = (bounds(shapes, &kids), index_of(shapes, id)) {
            shapes[at].rect = rect;
            shapes[at].rotation = 0.0;
        }
    }
}
