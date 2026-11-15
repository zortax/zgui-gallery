//! Where everything goes: the layout turned into rectangles. `targets.rs` turns pointer
//! positions back into tabs and drop zones.
//!
//! Docked stacks are placed in fractions of the dock, so they are styled with percentages and
//! need no measuring; a window resize moves nothing but the percentages' meaning. Only the drag
//! code, which compares those rectangles with a pointer, turns them into pixels.

use super::layout::Layout;
use super::panel::PanelId;
use super::tree::{Axis, Node, NodeId, Zone};

/// The gap between a stack's slot and its card, on every side, in CSS pixels.
pub const INSET: f32 = 2.0;
/// The height of a tab strip.
pub const STRIP: f32 = 34.0;

/// A rectangle in fractions of the dock.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Frac {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Frac {
    pub const FULL: Self = Self {
        x: 0.0,
        y: 0.0,
        w: 1.0,
        h: 1.0,
    };
}

/// A rectangle in CSS pixels from the dock's top-left corner.
#[derive(Copy, Clone, PartialEq, Debug, Default)]
pub struct Px {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Px {
    pub fn contains(self, x: f32, y: f32) -> bool {
        x >= self.x && x <= self.x + self.w && y >= self.y && y <= self.y + self.h
    }

    pub fn center(self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    pub fn inset(self, by: f32) -> Self {
        Self {
            x: self.x + by,
            y: self.y + by,
            w: (self.w - 2.0 * by).max(0.0),
            h: (self.h - 2.0 * by).max(0.0),
        }
    }

    /// The half (or the whole, for the centre) of this rectangle a drop on `zone` fills.
    pub fn part(self, zone: Zone) -> Self {
        let (hw, hh) = (self.w / 2.0, self.h / 2.0);
        match zone {
            Zone::Center => self,
            Zone::Left => Self { w: hw, ..self },
            Zone::Right => Self {
                x: self.x + hw,
                w: hw,
                ..self
            },
            Zone::Top => Self { h: hh, ..self },
            Zone::Bottom => Self {
                y: self.y + hh,
                h: hh,
                ..self
            },
        }
    }
}

/// Where a stack is: a share of the dock, or a floating rectangle.
#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Place {
    Docked(Frac),
    Floating(Px),
}

impl Place {
    /// The slot in pixels, for a dock `field` pixels large.
    pub fn px(self, field: (f32, f32)) -> Px {
        match self {
            Self::Docked(f) => Px {
                x: f.x as f32 * field.0,
                y: f.y as f32 * field.1,
                w: f.w as f32 * field.0,
                h: f.h as f32 * field.1,
            },
            Self::Floating(px) => px,
        }
    }

    /// The card inside the slot: what is drawn and what a pointer hits.
    pub fn card(self, field: (f32, f32)) -> Px {
        self.px(field).inset(INSET)
    }
}

/// A stack with its place and the layer it is drawn in: docked stacks in 0, a maximised one in
/// 1, floating ones from 2 up in their order.
#[derive(Clone, PartialEq, Debug)]
pub struct Placed {
    pub id: NodeId,
    pub tabs: Vec<PanelId>,
    pub active: PanelId,
    pub place: Place,
    pub layer: u32,
}

impl Placed {
    pub fn floating(&self) -> bool {
        matches!(self.place, Place::Floating(_))
    }
}

/// The boundary between child `index` and the next one of a split.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Divider {
    pub split: NodeId,
    pub index: usize,
    pub axis: Axis,
    /// The split's own rectangle.
    pub area: Frac,
    /// Where along the split the boundary is, from 0 to 1.
    pub at: f64,
}

impl Divider {
    pub fn key(&self) -> (NodeId, usize) {
        (self.split, self.index)
    }
}

/// Everything the dock draws, in drawing order.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Arranged {
    pub stacks: Vec<Placed>,
    pub dividers: Vec<Divider>,
}

impl Arranged {
    pub fn stack(&self, id: NodeId) -> Option<&Placed> {
        self.stacks.iter().find(|s| s.id == id)
    }

    /// The topmost stack under a point.
    pub fn stack_at(&self, field: (f32, f32), x: f32, y: f32) -> Option<&Placed> {
        self.stacks
            .iter()
            .filter(|s| s.place.card(field).contains(x, y))
            .max_by_key(|s| s.layer)
    }
}

pub fn arrange(layout: &Layout) -> Arranged {
    let mut out = Arranged::default();
    if let Some(root) = &layout.root {
        walk(root, Frac::FULL, layout.maximized, &mut out);
    }
    for (index, float) in layout.floats.iter().enumerate() {
        out.stacks.push(Placed {
            id: float.stack.id,
            tabs: float.stack.tabs.clone(),
            active: float.stack.active,
            place: Place::Floating(Px {
                x: float.x,
                y: float.y,
                w: float.w,
                h: float.h,
            }),
            layer: 2 + index as u32,
        });
    }
    out
}

fn walk(node: &Node, area: Frac, maximized: Option<NodeId>, out: &mut Arranged) {
    match node {
        Node::Stack(stack) => {
            let big = maximized == Some(stack.id);
            out.stacks.push(Placed {
                id: stack.id,
                tabs: stack.tabs.clone(),
                active: stack.active,
                place: Place::Docked(if big { Frac::FULL } else { area }),
                layer: u32::from(big),
            });
        }
        Node::Split {
            id,
            axis,
            children,
            sizes,
        } => {
            let mut at = 0.0;
            for (index, (child, share)) in children.iter().zip(sizes).enumerate() {
                let part = match axis {
                    Axis::Row => Frac {
                        x: area.x + at * area.w,
                        w: share * area.w,
                        ..area
                    },
                    Axis::Column => Frac {
                        y: area.y + at * area.h,
                        h: share * area.h,
                        ..area
                    },
                };
                walk(child, part, maximized, out);
                at += share;
                if index + 1 < children.len() {
                    out.dividers.push(Divider {
                        split: *id,
                        index,
                        axis: *axis,
                        area,
                        at,
                    });
                }
            }
        }
    }
}

/// A fraction written as a percentage for a style.
pub fn pct(value: f64) -> String {
    format!("{:.4}%", value * 100.0)
}

/// A length in CSS pixels for a style.
pub fn px(value: f32) -> String {
    format!("{value:.1}px")
}

/// A slot's `left`, `top`, `width` and `height`: percentages for a docked stack, pixels for a
/// floating one.
pub fn slot(place: Place) -> [String; 4] {
    match place {
        Place::Docked(f) => [pct(f.x), pct(f.y), pct(f.w), pct(f.h)],
        Place::Floating(r) => [px(r.x), px(r.y), px(r.w), px(r.h)],
    }
}

/// The stacking order of a frame in `layer`; a panel's body sits one above its frame, and the
/// dividers at 3, over the docked stacks and under a maximised one.
pub fn z_frame(layer: u32) -> u32 {
    if layer == 0 { 1 } else { 2 * layer + 2 }
}
