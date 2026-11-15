use zgui::prelude::*;

use super::geometry::{Rect, rotate_about};
use super::shape::{Kind, Shape};
use super::studio::Studio;
use super::tree;

/// One of the four box fields of the inspector.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Axis {
    X,
    Y,
    W,
    H,
}

impl Studio {
    /// Changes `ids` in place and fits the groups around them again.
    pub fn edit(self, ids: &[u32], change: impl Fn(&mut Shape)) {
        self.shapes.update(|shapes| {
            for shape in shapes.iter_mut().filter(|s| ids.contains(&s.id)) {
                change(shape);
            }
            tree::refit(shapes);
        });
    }

    pub fn edit_selected(self, change: impl Fn(&mut Shape)) {
        let ids = self.selection.get_untracked();
        self.edit(&ids, change);
    }

    /// Moves `roots` and everything they hold by a distance from where they were in `base`.
    pub fn translate_from(self, base: &[Shape], roots: &[u32], dx: f64, dy: f64) {
        let mut moving: Vec<u32> = roots.to_vec();
        for &root in roots {
            moving.extend(tree::descendants(base, root));
        }
        let mut shapes = base.to_vec();
        for shape in shapes.iter_mut().filter(|s| moving.contains(&s.id)) {
            shape.rect = shape.rect.offset(dx, dy);
        }
        tree::refit(&mut shapes);
        self.shapes.set(shapes);
    }

    /// Stretches `roots` and what they hold from the box `from` onto the box `to`. A frame's
    /// children keep their size when the frame alone is stretched.
    pub fn scale_from(self, base: &[Shape], roots: &[u32], from: Rect, to: Rect) {
        let mut moving: Vec<u32> = roots.to_vec();
        for &root in roots {
            let lone_frame =
                roots.len() == 1 && tree::find(base, root).is_some_and(|s| s.kind == Kind::Frame);
            if !lone_frame {
                moving.extend(tree::descendants(base, root));
            }
        }
        let mut shapes = base.to_vec();
        for shape in shapes.iter_mut().filter(|s| moving.contains(&s.id)) {
            let mapped = shape.rect.mapped(from, to);
            shape.rect = Rect {
                w: mapped.w.max(1.0),
                h: mapped.h.max(1.0),
                ..mapped
            };
        }
        tree::refit(&mut shapes);
        self.shapes.set(shapes);
    }

    /// Turns `roots` and what they hold by `degrees` about `pivot`.
    pub fn rotate_from(self, base: &[Shape], roots: &[u32], pivot: (f64, f64), degrees: f64) {
        let mut turning: Vec<u32> = roots.to_vec();
        for &root in roots {
            turning.extend(tree::descendants(base, root));
        }
        let mut shapes = base.to_vec();
        for shape in shapes.iter_mut().filter(|s| turning.contains(&s.id)) {
            if shape.kind == Kind::Group {
                continue;
            }
            let (cx, cy) = rotate_about(shape.rect.centre(), pivot, degrees);
            shape.rect.x = cx - shape.rect.w / 2.0;
            shape.rect.y = cy - shape.rect.h / 2.0;
            shape.rotation = super::geometry::normalise_degrees(shape.rotation + degrees);
        }
        tree::refit(&mut shapes);
        self.shapes.set(shapes);
    }

    /// Sets one of the inspector's box fields. One shape is edited directly; several, or a
    /// group, are moved or stretched as one box.
    pub fn set_axis(self, axis: Axis, value: f64) {
        let base = self.shapes.get_untracked();
        let ids = self.selection.get_untracked();
        let roots = tree::roots(&base, &ids);
        let single = match roots.as_slice() {
            [id] => tree::find(&base, *id).filter(|s| s.kind != Kind::Group),
            _ => None,
        };
        let from = match single {
            Some(s) => s.rect,
            None => match tree::bounds(&base, &roots) {
                Some(b) => b,
                None => return,
            },
        };
        let mut to = from;
        match axis {
            Axis::X => to.x = value,
            Axis::Y => to.y = value,
            Axis::W => to.w = value.max(1.0),
            Axis::H => to.h = value.max(1.0),
        }
        match axis {
            Axis::X | Axis::Y => self.translate_from(&base, &roots, to.x - from.x, to.y - from.y),
            Axis::W | Axis::H if single.is_some_and(|s| s.kind != Kind::Frame) => {
                self.edit(&roots, |s| s.rect = to);
            }
            Axis::W | Axis::H => self.scale_from(&base, &roots, from, to),
        }
    }

    /// Sets the rotation of every selected shape, each about its own centre.
    pub fn set_rotation(self, degrees: f64) {
        let ids = self.selection.get_untracked();
        let roots = self.shapes.with_untracked(|s| tree::roots(s, &ids));
        for id in roots {
            let now = self.shapes.get_untracked();
            let Some(shape) = tree::find(&now, id) else {
                continue;
            };
            let (pivot, by) = (shape.bounds().centre(), degrees - shape.rotation);
            self.rotate_from(&now, &[id], pivot, by);
        }
    }

    pub fn nudge(self, dx: f64, dy: f64) {
        let base = self.shapes.get_untracked();
        let ids = self.selection.get_untracked();
        let roots: Vec<u32> = tree::roots(&base, &ids)
            .into_iter()
            .filter(|&id| !tree::locked(&base, id))
            .collect();
        if roots.is_empty() {
            return;
        }
        self.translate_from(&base, &roots, dx, dy);
        self.commit();
    }
}
