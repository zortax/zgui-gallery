use gallery_kit::icons::lucide;

use super::shape::Kind;

/// What a press on the canvas does.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Tool {
    Move,
    Frame,
    Rectangle,
    Ellipse,
    Text,
    Pen,
    Hand,
}

impl Tool {
    pub const ALL: [Tool; 7] = [
        Tool::Move,
        Tool::Frame,
        Tool::Rectangle,
        Tool::Ellipse,
        Tool::Text,
        Tool::Pen,
        Tool::Hand,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Tool::Move => "move",
            Tool::Frame => "frame",
            Tool::Rectangle => "rectangle",
            Tool::Ellipse => "ellipse",
            Tool::Text => "text",
            Tool::Pen => "pen",
            Tool::Hand => "hand",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.key() == key)
    }

    pub fn label(self) -> &'static str {
        match self {
            Tool::Move => "Move",
            Tool::Frame => "Frame",
            Tool::Rectangle => "Rectangle",
            Tool::Ellipse => "Ellipse",
            Tool::Text => "Text",
            Tool::Pen => "Pen",
            Tool::Hand => "Hand",
        }
    }

    /// The letter that picks it.
    pub fn shortcut(self) -> char {
        match self {
            Tool::Move => 'V',
            Tool::Frame => 'F',
            Tool::Rectangle => 'R',
            Tool::Ellipse => 'O',
            Tool::Text => 'T',
            Tool::Pen => 'P',
            Tool::Hand => 'H',
        }
    }

    pub fn from_shortcut(c: char) -> Option<Self> {
        let c = c.to_ascii_uppercase();
        Self::ALL.into_iter().find(|t| t.shortcut() == c)
    }

    pub fn icon(self) -> &'static str {
        match self {
            Tool::Move => lucide::MOUSE_POINTER_2,
            Tool::Frame => lucide::FRAME,
            Tool::Rectangle => lucide::SQUARE,
            Tool::Ellipse => lucide::CIRCLE,
            Tool::Text => lucide::TYPE,
            Tool::Pen => lucide::PEN_TOOL,
            Tool::Hand => lucide::HAND,
        }
    }

    /// The shape a drag with this tool draws.
    pub fn draws(self) -> Option<Kind> {
        match self {
            Tool::Frame => Some(Kind::Frame),
            Tool::Rectangle => Some(Kind::Rectangle),
            Tool::Ellipse => Some(Kind::Ellipse),
            Tool::Text => Some(Kind::Text),
            _ => None,
        }
    }
}
