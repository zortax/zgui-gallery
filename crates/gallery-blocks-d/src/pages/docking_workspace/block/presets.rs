//! The layout presets. Each is a plain `Layout` value.
//!
//! The stacks are numbered the same way in every preset — 1 holds the documents, 2 to 6 the tool
//! stacks — so a stack that exists in both the old preset and the new one keeps its identity and
//! slides to its new place rather than being replaced.

use super::layout::Layout;
use super::panel::PanelId;
use super::panel::PanelId as P;
use super::tree::{Axis, Node, Stack};

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Preset {
    Default,
    Debug,
    Writing,
    Review,
}

impl Preset {
    pub const ALL: [Self; 4] = [Self::Default, Self::Debug, Self::Writing, Self::Review];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::Debug => "Debug",
            Self::Writing => "Writing",
            Self::Review => "Review",
        }
    }

    pub const fn key(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Debug => "debug",
            Self::Writing => "writing",
            Self::Review => "review",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.key() == key)
    }

    pub const fn shortcut(self) -> &'static str {
        match self {
            Self::Default => "Alt+1",
            Self::Debug => "Alt+2",
            Self::Writing => "Alt+3",
            Self::Review => "Alt+4",
        }
    }

    pub fn layout(self) -> Layout {
        let root = match self {
            Self::Default => row(
                10,
                [
                    (
                        0.24,
                        column(
                            11,
                            [
                                (0.56, stack(2, &[P::Explorer, P::Outline])),
                                (0.44, stack(3, &[P::Properties])),
                            ],
                        ),
                    ),
                    (
                        0.51,
                        column(
                            12,
                            [
                                (0.66, stack(1, &[P::Scene, P::Script])),
                                (0.34, stack(6, &[P::Console, P::Problems, P::Timeline])),
                            ],
                        ),
                    ),
                    (
                        0.25,
                        column(
                            13,
                            [
                                (0.44, stack(4, &[P::Preview])),
                                (0.56, stack(5, &[P::Layout, P::Inspector])),
                            ],
                        ),
                    ),
                ],
            ),
            Self::Debug => row(
                10,
                [
                    (0.21, stack(2, &[P::Outline, P::Explorer])),
                    (
                        0.49,
                        column(
                            12,
                            [
                                (0.58, stack(1, &[P::Script, P::Scene])),
                                (0.42, stack(6, &[P::Console, P::Problems])),
                            ],
                        ),
                    ),
                    (
                        0.30,
                        column(
                            13,
                            [
                                (0.40, stack(4, &[P::Inspector, P::Preview])),
                                (0.60, stack(5, &[P::Layout, P::Properties])),
                            ],
                        ),
                    ),
                ],
            ),
            Self::Writing => row(
                10,
                [
                    (0.18, stack(2, &[P::Outline, P::Explorer])),
                    (0.60, stack(1, &[P::Script, P::Scene])),
                    (
                        0.22,
                        column(
                            13,
                            [
                                (0.46, stack(4, &[P::Preview])),
                                (0.54, stack(5, &[P::Layout, P::Problems])),
                            ],
                        ),
                    ),
                ],
            ),
            Self::Review => column(
                14,
                [
                    (
                        0.68,
                        row(
                            15,
                            [
                                (0.52, stack(1, &[P::Scene, P::Script])),
                                (
                                    0.48,
                                    column(
                                        13,
                                        [
                                            (0.58, stack(4, &[P::Preview])),
                                            (0.42, stack(5, &[P::Layout, P::Inspector])),
                                        ],
                                    ),
                                ),
                            ],
                        ),
                    ),
                    (0.32, stack(6, &[P::Timeline, P::Problems, P::Console])),
                ],
            ),
        };
        Layout {
            root: Some(root),
            floats: Vec::new(),
            maximized: None,
            popped: Vec::new(),
        }
    }
}

/// The first id a stack or split made by docking gets; the presets use the ones below it.
pub const FIRST_FREE_ID: u32 = 100;

fn stack(id: u32, tabs: &[PanelId]) -> Node {
    Node::Stack(Stack::new(id, tabs))
}

fn row<const N: usize>(id: u32, parts: [(f64, Node); N]) -> Node {
    split(id, Axis::Row, parts)
}

fn column<const N: usize>(id: u32, parts: [(f64, Node); N]) -> Node {
    split(id, Axis::Column, parts)
}

fn split<const N: usize>(id: u32, axis: Axis, parts: [(f64, Node); N]) -> Node {
    let (sizes, children) = parts.into_iter().unzip();
    Node::Split {
        id,
        axis,
        children,
        sizes,
    }
}
