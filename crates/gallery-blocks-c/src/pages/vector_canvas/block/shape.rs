//! What a document is made of: shapes in a tree, each with a box in world units and its paint.

use gallery_kit::icons::lucide;

use super::geometry::Rect;
pub use super::rgb::Rgb;
pub use super::typeface::{Align, Family, Text};

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Kind {
    Frame,
    Group,
    Rectangle,
    Ellipse,
    Text,
    Path,
    Image,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Frame => "Frame",
            Kind::Group => "Group",
            Kind::Rectangle => "Rectangle",
            Kind::Ellipse => "Ellipse",
            Kind::Text => "Text",
            Kind::Path => "Vector",
            Kind::Image => "Image",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Kind::Frame => lucide::FRAME,
            Kind::Group => lucide::GROUP,
            Kind::Rectangle => lucide::SQUARE,
            Kind::Ellipse => lucide::CIRCLE,
            Kind::Text => lucide::TYPE,
            Kind::Path => lucide::PEN_TOOL,
            Kind::Image => lucide::IMAGE,
        }
    }

    /// Frames and groups hold other shapes.
    pub fn is_container(self) -> bool {
        matches!(self, Kind::Frame | Kind::Group)
    }

    pub fn has_radius(self) -> bool {
        matches!(self, Kind::Frame | Kind::Rectangle | Kind::Image)
    }

    /// A group is only the sum of its children and has no paint of its own.
    pub fn has_paint(self) -> bool {
        self != Kind::Group
    }

    pub fn key(self) -> &'static str {
        match self {
            Kind::Frame => "frame",
            Kind::Group => "group",
            Kind::Rectangle => "rectangle",
            Kind::Ellipse => "ellipse",
            Kind::Text => "text",
            Kind::Path => "path",
            Kind::Image => "image",
        }
    }
}

/// A vector path written in a box of its own; it is stretched onto the layer's box when drawn,
/// so resizing a vector layer never rewrites its points.
#[derive(Clone, PartialEq, Debug)]
pub struct PathData {
    pub d: String,
    pub size: (f64, f64),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Shape {
    pub id: u32,
    pub kind: Kind,
    pub name: String,
    /// The frame or group it sits in.
    pub parent: Option<u32>,
    /// Its box before rotation, in world units. Children's boxes are in world units too, not
    /// relative to their parent, so moving a frame moves each child's box with it.
    pub rect: Rect,
    /// Degrees clockwise about the centre.
    pub rotation: f64,
    pub fill: Option<Rgb>,
    pub stroke: Option<Rgb>,
    pub stroke_width: f64,
    /// `0..=1`.
    pub opacity: f64,
    pub radius: f64,
    pub text: Option<Text>,
    pub path: Option<PathData>,
    pub visible: bool,
    pub locked: bool,
}

impl Shape {
    pub fn new(id: u32, kind: Kind, name: &str, rect: Rect) -> Self {
        Self {
            id,
            kind,
            name: name.to_owned(),
            parent: None,
            rect,
            rotation: 0.0,
            fill: None,
            stroke: None,
            stroke_width: 1.0,
            opacity: 1.0,
            radius: 0.0,
            text: None,
            path: None,
            visible: true,
            locked: false,
        }
    }

    /// The box it covers on the page once rotated.
    pub fn bounds(&self) -> Rect {
        self.rect.rotated_bounds(self.rotation)
    }
}
