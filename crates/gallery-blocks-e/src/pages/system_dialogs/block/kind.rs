use gallery_kit::icons::lucide;
use zgui::prelude::Role;

/// One of the dialogs the launcher opens. Only one is up at a time.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Open,
    Save,
    Print,
    Copy,
    Close,
    Quit,
    About,
}

/// Where a dialog is shown: inside the page, over the dimmed editor, or in a window of its own.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Place {
    Page,
    Window,
}

impl Kind {
    pub const ALL: [Self; 7] = [
        Self::Open,
        Self::Save,
        Self::Print,
        Self::Copy,
        Self::Close,
        Self::Quit,
        Self::About,
    ];

    /// The launcher's label for it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Open => "Open",
            Self::Save => "Save As",
            Self::Print => "Print",
            Self::Copy => "Back Up",
            Self::Close => "Close",
            Self::Quit => "Quit",
            Self::About => "About",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Open => lucide::FOLDER_OPEN,
            Self::Save => lucide::SAVE,
            Self::Print => lucide::PRINTER,
            Self::Copy => lucide::HARD_DRIVE_DOWNLOAD,
            Self::Close => lucide::X,
            Self::Quit => lucide::LOG_OUT,
            Self::About => lucide::INFO,
        }
    }

    /// The window title, and the name a screen reader gives the dialog.
    pub fn title(self) -> &'static str {
        match self {
            Self::Open => "Open File",
            Self::Save => "Save File",
            Self::Print => "Print",
            Self::Copy => "Copying Files",
            Self::Close => "Save Changes?",
            Self::Quit => "Save Changes?",
            Self::About => "About Inkwell",
        }
    }

    /// What it is to a screen reader: the "Save changes?" questions are alerts.
    pub fn role(self) -> Role {
        match self {
            Self::Close | Self::Quit => Role::AlertDialog,
            _ => Role::Dialog,
        }
    }

    /// The name `block.css` sizes the dialog by.
    pub fn slug(self) -> &'static str {
        match self {
            Self::Open | Self::Save => "chooser",
            Self::Print => "print",
            Self::Copy => "copy",
            Self::Close => "close",
            Self::Quit => "quit",
            Self::About => "about",
        }
    }

    /// The size of its own window, in CSS pixels: the size it has in the page.
    pub fn window_size(self) -> (f32, f32) {
        match self {
            Self::Open | Self::Save => (860.0, 540.0),
            Self::Print => (820.0, 560.0),
            Self::Copy => (520.0, 320.0),
            Self::Close => (400.0, 236.0),
            Self::Quit => (440.0, 420.0),
            Self::About => (400.0, 556.0),
        }
    }

    /// Whether its window can be resized: only the file chooser's, whose list takes the room.
    pub fn resizable(self) -> bool {
        matches!(self, Self::Open | Self::Save)
    }
}
