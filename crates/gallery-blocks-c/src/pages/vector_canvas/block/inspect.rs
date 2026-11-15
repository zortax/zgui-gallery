//! What the inspector shows for the selection: one value, "Mixed" when the selected shapes
//! differ, or nothing when the property does not apply to them.

use zgui::prelude::*;

use super::editing::Axis;
use super::shape::{Kind, Rgb, Shape};
use super::studio::Studio;
use super::tree;

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Field {
    One(f64),
    /// The selected shapes differ; the value is the first one's, which a scrub starts from.
    Mixed(f64),
    /// Nothing selected has this property.
    Off,
}

impl Field {
    fn of(values: impl IntoIterator<Item = f64>) -> Self {
        let mut values = values.into_iter();
        let Some(first) = values.next() else {
            return Field::Off;
        };
        if values.all(|v| (v - first).abs() < 0.005) {
            Field::One(first)
        } else {
            Field::Mixed(first)
        }
    }

    pub fn start(self) -> Option<f64> {
        match self {
            Field::One(v) | Field::Mixed(v) => Some(v),
            Field::Off => None,
        }
    }
}

/// A fill or a stroke across the selection.
#[derive(Copy, Clone, PartialEq, Debug)]
pub enum PaintField {
    One(Option<Rgb>),
    Mixed,
    Off,
}

fn paint_of(values: Vec<Option<Rgb>>) -> PaintField {
    match values.split_first() {
        None => PaintField::Off,
        Some((first, rest)) if rest.iter().all(|v| v == first) => PaintField::One(*first),
        Some(_) => PaintField::Mixed,
    }
}

impl Studio {
    /// The selected shapes that have `property`.
    fn having(self, property: fn(&Shape) -> bool) -> Vec<Shape> {
        self.selected().into_iter().filter(property).collect()
    }

    pub fn axis(self, axis: Axis) -> Field {
        let ids = self.selection.get();
        let rect = self.shapes.with(|shapes| {
            let roots = tree::roots(shapes, &ids);
            match roots.as_slice() {
                [id] => tree::find(shapes, *id).map(|s| match s.kind {
                    Kind::Group => s.bounds(),
                    _ => s.rect,
                }),
                _ => tree::bounds(shapes, &roots),
            }
        });
        match rect {
            None => Field::Off,
            Some(r) => Field::One(match axis {
                Axis::X => r.x,
                Axis::Y => r.y,
                Axis::W => r.w,
                Axis::H => r.h,
            }),
        }
    }

    pub fn rotation(self) -> Field {
        Field::of(self.selected().iter().map(|s| s.rotation))
    }

    pub fn radius(self) -> Field {
        let shapes = self.selected();
        if shapes.is_empty() || !shapes.iter().all(|s| s.kind.has_radius()) {
            return Field::Off;
        }
        Field::of(shapes.iter().map(|s| s.radius))
    }

    pub fn opacity(self) -> Field {
        Field::of(self.selected().iter().map(|s| s.opacity * 100.0))
    }

    pub fn stroke_width(self) -> Field {
        Field::of(
            self.having(|s| s.stroke.is_some())
                .iter()
                .map(|s| s.stroke_width),
        )
    }

    pub fn fill(self) -> PaintField {
        paint_of(
            self.having(|s| s.kind.has_paint())
                .iter()
                .map(|s| s.fill)
                .collect(),
        )
    }

    pub fn stroke(self) -> PaintField {
        paint_of(
            self.having(|s| s.kind.has_paint())
                .iter()
                .map(|s| s.stroke)
                .collect(),
        )
    }

    /// Whether everything selected is text, which the type settings need.
    pub fn all_text(self) -> bool {
        let shapes = self.selected();
        !shapes.is_empty() && shapes.iter().all(|s| s.kind == Kind::Text)
    }

    pub fn text_field(self, read: fn(&Shape) -> Option<f64>) -> Field {
        if !self.all_text() {
            return Field::Off;
        }
        Field::of(self.selected().iter().filter_map(read))
    }

    /// A type setting written as a string, empty when the selection differs.
    pub fn text_choice(self, read: fn(&Shape) -> Option<String>) -> String {
        if !self.all_text() {
            return String::new();
        }
        let values: Vec<String> = self.selected().iter().filter_map(read).collect();
        match values.split_first() {
            Some((first, rest)) if rest.iter().all(|v| v == first) => first.clone(),
            _ => String::new(),
        }
    }
}
