//! The split tree: rows and columns of splits whose leaves are tab stacks. `tree_ops.rs` holds
//! what docking does to it.

use super::panel::PanelId;

/// What names a split or a stack. Stacks keep their names across layouts, which is what lets a
/// panel glide from its old place to its new one when a preset is applied.
pub type NodeId = u32;

/// Which way a split lays out its children: side by side, or one above the other.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Axis {
    Row,
    Column,
}

impl Axis {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Row => "row",
            Self::Column => "column",
        }
    }
}

/// Where on a stack a dragged panel lands: in its tabs, or in a new stack beside it.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Zone {
    Center,
    Left,
    Right,
    Top,
    Bottom,
}

impl Zone {
    pub const ALL: [Self; 5] = [
        Self::Center,
        Self::Left,
        Self::Right,
        Self::Top,
        Self::Bottom,
    ];
    pub const EDGES: [Self; 4] = [Self::Left, Self::Right, Self::Top, Self::Bottom];

    /// The axis of the split a drop on this side makes, or `None` for the centre.
    pub const fn axis(self) -> Option<Axis> {
        match self {
            Self::Left | Self::Right => Some(Axis::Row),
            Self::Top | Self::Bottom => Some(Axis::Column),
            Self::Center => None,
        }
    }

    /// Whether the new stack goes before the one it was dropped on.
    pub const fn before(self) -> bool {
        matches!(self, Self::Left | Self::Top)
    }

    pub const fn key(self) -> &'static str {
        match self {
            Self::Center => "center",
            Self::Left => "left",
            Self::Right => "right",
            Self::Top => "top",
            Self::Bottom => "bottom",
        }
    }
}

/// A stack of tabbed panels, one of them showing.
#[derive(Clone, PartialEq, Debug)]
pub struct Stack {
    pub id: NodeId,
    pub tabs: Vec<PanelId>,
    pub active: PanelId,
}

impl Stack {
    /// A stack showing its first tab.
    pub fn new(id: NodeId, tabs: &[PanelId]) -> Self {
        Self {
            id,
            tabs: tabs.to_vec(),
            active: tabs[0],
        }
    }

    /// Adds `panel` at `index` (the end when `None`) and shows it.
    pub fn insert(&mut self, panel: PanelId, index: Option<usize>) {
        self.tabs.retain(|p| *p != panel);
        let at = index.unwrap_or(self.tabs.len()).min(self.tabs.len());
        self.tabs.insert(at, panel);
        self.active = panel;
    }

    /// Keeps the tabs `keep` accepts. When the showing one goes, its neighbour shows instead.
    pub fn retain(&mut self, keep: &impl Fn(PanelId) -> bool) {
        let at = self.tabs.iter().position(|p| *p == self.active);
        self.tabs.retain(|p| keep(*p));
        if !self.tabs.contains(&self.active)
            && let Some(at) = at
            && !self.tabs.is_empty()
        {
            self.active = self.tabs[at.min(self.tabs.len() - 1)];
        }
    }
}

/// A split of children with their shares of it, or a stack.
#[derive(Clone, PartialEq, Debug)]
pub enum Node {
    Split {
        id: NodeId,
        axis: Axis,
        children: Vec<Node>,
        /// One share per child, adding up to one.
        sizes: Vec<f64>,
    },
    Stack(Stack),
}

/// The smallest a docked stack may be, across and along a split, in CSS pixels.
pub const MIN_WIDE: f64 = 140.0;
pub const MIN_TALL: f64 = 96.0;

impl Node {
    pub fn id(&self) -> NodeId {
        match self {
            Self::Stack(stack) => stack.id,
            Self::Split { id, .. } => *id,
        }
    }

    /// Whether this node or one inside it is called `id`.
    pub fn contains(&self, id: NodeId) -> bool {
        self.id() == id
            || matches!(self, Self::Split { children, .. } if children.iter().any(|c| c.contains(id)))
    }

    pub fn stack(&self, id: NodeId) -> Option<&Stack> {
        match self {
            Self::Stack(stack) => (stack.id == id).then_some(stack),
            Self::Split { children, .. } => children.iter().find_map(|c| c.stack(id)),
        }
    }

    pub fn stack_mut(&mut self, id: NodeId) -> Option<&mut Stack> {
        match self {
            Self::Stack(stack) => (stack.id == id).then_some(stack),
            Self::Split { children, .. } => children.iter_mut().find_map(|c| c.stack_mut(id)),
        }
    }

    /// Every stack, in reading order.
    pub fn stacks<'a>(&'a self, out: &mut Vec<&'a Stack>) {
        match self {
            Self::Stack(stack) => out.push(stack),
            Self::Split { children, .. } => children.iter().for_each(|c| c.stacks(out)),
        }
    }

    /// The smallest this node can be along `axis`, in CSS pixels. A split shares its length out
    /// in proportion, so one running that way is as small as its children allow at their shares;
    /// one running across is as small as its largest child allows.
    pub fn min_along(&self, axis: Axis) -> f64 {
        match self {
            Self::Stack(_) if axis == Axis::Row => MIN_WIDE,
            Self::Stack(_) => MIN_TALL,
            Self::Split {
                axis: own,
                children,
                sizes,
                ..
            } => children
                .iter()
                .zip(sizes)
                .map(|(c, share)| {
                    let min = c.min_along(axis);
                    if *own == axis {
                        min / share.max(0.01)
                    } else {
                        min
                    }
                })
                .fold(0.0, f64::max),
        }
    }

    /// The split called `id`.
    pub fn split(&self, id: NodeId) -> Option<&Self> {
        match self {
            Self::Stack(_) => None,
            Self::Split { id: own, .. } if *own == id => Some(self),
            Self::Split { children, .. } => children.iter().find_map(|c| c.split(id)),
        }
    }

    /// The shares of the split called `id`, mutably.
    pub fn sizes_mut(&mut self, id: NodeId) -> Option<&mut Vec<f64>> {
        match self {
            Self::Stack(_) => None,
            Self::Split {
                id: own,
                sizes,
                children,
                ..
            } => {
                if *own == id {
                    Some(sizes)
                } else {
                    children.iter_mut().find_map(|c| c.sizes_mut(id))
                }
            }
        }
    }

    /// Whether two nodes are arranged alike: the same stacks with the same tabs, in splits of
    /// the same shares. Which tab a stack shows, and what a split is called, do not matter.
    pub fn same_shape(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Stack(a), Self::Stack(b)) => a.id == b.id && a.tabs == b.tabs,
            (
                Self::Split {
                    axis,
                    children,
                    sizes,
                    ..
                },
                Self::Split {
                    axis: axis2,
                    children: children2,
                    sizes: sizes2,
                    ..
                },
            ) => {
                axis == axis2
                    && children.len() == children2.len()
                    && sizes.iter().zip(sizes2).all(|(a, b)| (a - b).abs() < 1e-6)
                    && children.iter().zip(children2).all(|(a, b)| a.same_shape(b))
            }
            _ => false,
        }
    }
}
