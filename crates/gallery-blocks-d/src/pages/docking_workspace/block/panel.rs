//! The panels the workspace has: what each is called, how it is drawn in a tab, and the name the
//! saved layout knows it by.

use gallery_kit::icons::lucide;

/// One panel. The set is fixed; a layout only decides where each one is, or that it is closed.
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum PanelId {
    Scene,
    Script,
    Explorer,
    Outline,
    Properties,
    Inspector,
    Console,
    Problems,
    Preview,
    Timeline,
    Layout,
}

impl PanelId {
    pub const ALL: [Self; 11] = [
        Self::Scene,
        Self::Script,
        Self::Explorer,
        Self::Outline,
        Self::Properties,
        Self::Inspector,
        Self::Console,
        Self::Problems,
        Self::Preview,
        Self::Timeline,
        Self::Layout,
    ];

    /// What the tab says.
    pub const fn title(self) -> &'static str {
        match self {
            Self::Scene => "title_screen.scene",
            Self::Script => "menu.rs",
            Self::Explorer => "Explorer",
            Self::Outline => "Outline",
            Self::Properties => "Properties",
            Self::Inspector => "Inspector",
            Self::Console => "Console",
            Self::Problems => "Problems",
            Self::Preview => "Preview",
            Self::Timeline => "Timeline",
            Self::Layout => "Layout",
        }
    }

    /// The name in the saved layout.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Scene => "scene",
            Self::Script => "script",
            Self::Explorer => "explorer",
            Self::Outline => "outline",
            Self::Properties => "properties",
            Self::Inspector => "inspector",
            Self::Console => "console",
            Self::Problems => "problems",
            Self::Preview => "preview",
            Self::Timeline => "timeline",
            Self::Layout => "layout",
        }
    }

    pub const fn icon(self) -> &'static str {
        match self {
            Self::Scene => lucide::CLAPPERBOARD,
            Self::Script => lucide::FILE_CODE,
            Self::Explorer => lucide::FOLDER_TREE,
            Self::Outline => lucide::LIST_TREE,
            Self::Properties => lucide::SLIDERS_HORIZONTAL,
            Self::Inspector => lucide::GAUGE,
            Self::Console => lucide::TERMINAL,
            Self::Problems => lucide::TRIANGLE_ALERT,
            Self::Preview => lucide::MONITOR_PLAY,
            Self::Timeline => lucide::FILM,
            Self::Layout => lucide::BRACES,
        }
    }
}
