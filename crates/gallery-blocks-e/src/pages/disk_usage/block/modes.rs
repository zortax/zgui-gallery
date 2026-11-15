use super::tree::Id;

/// Where the app is: choosing a disk, scanning one, or showing what was found.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Phase {
    Choose,
    Scanning,
    Ready,
}

/// How the folder is drawn.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum View {
    Treemap,
    Sunburst,
}

impl View {
    pub fn key(self) -> &'static str {
        match self {
            View::Treemap => "treemap",
            View::Sunburst => "sunburst",
        }
    }
}

/// Where a zoom starts: the treemap's transform at the start, and whether it goes into a folder
/// or out of one.
#[derive(Clone, PartialEq, Debug)]
pub struct Zoom {
    pub from: String,
    pub deeper: bool,
}

/// An entry being dragged towards the collector, at a point relative to the block.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Drag {
    pub id: Id,
    pub x: f32,
    pub y: f32,
    /// Whether the pointer is over the collector, which would take it.
    pub over: bool,
    /// How wide the block is, which the ghost stays inside.
    pub room: f32,
}
