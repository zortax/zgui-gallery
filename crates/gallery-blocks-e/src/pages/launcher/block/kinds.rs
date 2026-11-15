use gallery_kit::icons::lucide;

use super::calc::Answer;
use super::clips::Clip;

/// What the launcher is searching: everything, the emoji, or the clipboard history.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    Root,
    Emoji,
    Clipboard,
}

impl Mode {
    pub const ALL: [Self; 3] = [Self::Root, Self::Emoji, Self::Clipboard];

    pub fn title(self) -> &'static str {
        match self {
            Self::Root => "Launcher",
            Self::Emoji => "Search Emoji",
            Self::Clipboard => "Clipboard History",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Root => lucide::COMMAND,
            Self::Emoji => lucide::SMILE,
            Self::Clipboard => lucide::CLIPBOARD_LIST,
        }
    }

    pub fn placeholder(self) -> &'static str {
        match self {
            Self::Root => "Search for apps, files and commands…",
            Self::Emoji => "Search emoji by name…",
            Self::Clipboard => "Search your clipboard history…",
        }
    }
}

/// What is selected in the root results: the calculator's answer, or a row.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RootPick {
    Answer,
    Row(usize),
}

/// The launcher's popovers. One at a time, and closing the window closes it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Surface {
    Actions,
    SkinTone,
}

/// What Enter acts on, whatever the mode: the preview pane, the footer and the actions panel
/// all show this.
#[derive(Clone, Debug, PartialEq)]
pub enum Current {
    Nothing,
    Answer(Answer),
    /// By index into `ENTRIES`.
    Entry(usize),
    /// By index into `EMOJIS`.
    Emoji(usize),
    Clip(Clip),
}

/// A line in the footer that stands in for the mode's name for a moment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Toast {
    pub id: u32,
    pub text: String,
}

/// What the desktop shows once the window has closed on an action: a HUD with what happened
/// and, for something that opens, its icon zooming out of where the window was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hud {
    pub id: u32,
    pub text: String,
    pub icon: &'static str,
    /// The icon tile's colour, for something that opens.
    pub tint: Option<&'static str>,
    /// An emoji shown in place of the icon.
    pub glyph: Option<String>,
}
