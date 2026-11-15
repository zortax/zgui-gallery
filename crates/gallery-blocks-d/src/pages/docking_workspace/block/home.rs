//! Where panels were docked, noted before every change so that a panel taken out of the dock
//! can be put back in the same place.

use super::panel::PanelId;
use super::tree::{Axis, Node, NodeId, Zone};

/// A place for a new stack beside a node: the node, the side, and the share of the room the two
/// will have together that the new stack takes.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Beside {
    pub node: NodeId,
    pub zone: Zone,
    pub share: f64,
}

/// Where a panel was docked: its stack, and its stack's place beside its neighbour, so the place
/// can be made again once the stack itself has gone.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Home {
    pub stack: NodeId,
    pub beside: Option<Beside>,
}

impl Node {
    /// Where every panel in this node is docked. `beside` is this node's place beside its
    /// neighbour.
    pub fn homes(&self, beside: Option<Beside>, out: &mut Vec<(PanelId, Home)>) {
        match self {
            Self::Stack(stack) => out.extend(stack.tabs.iter().map(|p| {
                let home = Home {
                    stack: stack.id,
                    beside,
                };
                (*p, home)
            })),
            Self::Split {
                axis,
                children,
                sizes,
                ..
            } => {
                let (before, after) = match axis {
                    Axis::Row => (Zone::Left, Zone::Right),
                    Axis::Column => (Zone::Top, Zone::Bottom),
                };
                let place = |at: usize, other: usize, zone: Zone| Beside {
                    node: children[other].id(),
                    zone,
                    share: sizes[at] / (sizes[at] + sizes[other]),
                };
                for (at, child) in children.iter().enumerate() {
                    let next = (at + 1 < children.len()).then(|| place(at, at + 1, before));
                    let previous = at.checked_sub(1).map(|other| place(at, other, after));
                    child.homes(next.or(previous), out);
                }
            }
        }
    }
}
