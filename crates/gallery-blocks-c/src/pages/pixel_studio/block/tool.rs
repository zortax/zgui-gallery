use gallery_kit::icons::lucide;

/// What a press on the canvas does.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Tool {
    Pencil,
    Eraser,
    Fill,
    Eyedropper,
    Line,
    Rectangle,
    Select,
}

impl Tool {
    pub const ALL: [Tool; 7] = [
        Tool::Pencil,
        Tool::Eraser,
        Tool::Fill,
        Tool::Eyedropper,
        Tool::Line,
        Tool::Rectangle,
        Tool::Select,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Tool::Pencil => "pencil",
            Tool::Eraser => "eraser",
            Tool::Fill => "fill",
            Tool::Eyedropper => "eyedropper",
            Tool::Line => "line",
            Tool::Rectangle => "rectangle",
            Tool::Select => "select",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.key() == key)
    }

    pub fn label(self) -> &'static str {
        match self {
            Tool::Pencil => "Pencil",
            Tool::Eraser => "Eraser",
            Tool::Fill => "Fill",
            Tool::Eyedropper => "Eyedropper",
            Tool::Line => "Line",
            Tool::Rectangle => "Rectangle",
            Tool::Select => "Marquee",
        }
    }

    /// The letter that picks it, as in Aseprite.
    pub fn shortcut(self) -> char {
        match self {
            Tool::Pencil => 'B',
            Tool::Eraser => 'E',
            Tool::Fill => 'G',
            Tool::Eyedropper => 'I',
            Tool::Line => 'L',
            Tool::Rectangle => 'U',
            Tool::Select => 'M',
        }
    }

    pub fn from_shortcut(c: char) -> Option<Self> {
        let c = c.to_ascii_uppercase();
        Self::ALL.into_iter().find(|t| t.shortcut() == c)
    }

    pub fn icon(self) -> &'static str {
        match self {
            Tool::Pencil => lucide::PENCIL,
            Tool::Eraser => lucide::ERASER,
            Tool::Fill => lucide::PAINT_BUCKET,
            Tool::Eyedropper => lucide::PIPETTE,
            Tool::Line => lucide::SLASH,
            Tool::Rectangle => lucide::SQUARE,
            Tool::Select => lucide::SQUARE_DASHED,
        }
    }

    /// Whether a brush size and mirroring apply to it.
    pub fn uses_brush(self) -> bool {
        matches!(
            self,
            Tool::Pencil | Tool::Eraser | Tool::Line | Tool::Rectangle
        )
    }

    /// What the status line suggests while it is picked.
    pub fn hint(self) -> &'static str {
        match self {
            Tool::Pencil => "Left paints primary, right secondary · Alt picks a colour",
            Tool::Eraser => "Drag to erase · Space-drag to pan",
            Tool::Fill => "Fills the touching area of one colour",
            Tool::Eyedropper => "Left picks primary, right secondary",
            Tool::Line => "Drag a line · Shift snaps to 45°",
            Tool::Rectangle => "Drag a rectangle · Shift keeps it square",
            Tool::Select => "Drag to select · drag inside to move pixels",
        }
    }
}
