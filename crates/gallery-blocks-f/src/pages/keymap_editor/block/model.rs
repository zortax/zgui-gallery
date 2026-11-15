//! What the table is made of: commands' categories, the keybinding rows, and how they sort.

use super::chord::Chord;

/// Where a command lives in the application's menus; the keyboard is tinted by it.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Category {
    File,
    Edit,
    Selection,
    View,
    Go,
    Debug,
    Terminal,
}

impl Category {
    pub const ALL: [Self; 7] = [
        Self::File,
        Self::Edit,
        Self::Selection,
        Self::View,
        Self::Go,
        Self::Debug,
        Self::Terminal,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::File => "File",
            Self::Edit => "Edit",
            Self::Selection => "Selection",
            Self::View => "View",
            Self::Go => "Go",
            Self::Debug => "Debug",
            Self::Terminal => "Terminal",
        }
    }

    /// The value of `data-cat`, which the style sheet colours.
    pub fn slug(self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Edit => "edit",
            Self::Selection => "selection",
            Self::View => "view",
            Self::Go => "go",
            Self::Debug => "debug",
            Self::Terminal => "terminal",
        }
    }
}

/// One command the application can run.
#[derive(Copy, Clone, Debug)]
pub struct Command {
    pub id: &'static str,
    pub title: &'static str,
    pub category: Category,
    /// The keybindings it ships with, each with the context it applies in.
    pub keys: &'static [(&'static str, &'static str)],
}

/// Whether a keybinding is the application's own or the person's.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Source {
    User,
    Default,
}

/// One line of the table: a command and one of its keybindings, or a command with none.
#[derive(Clone, PartialEq, Debug)]
pub struct Row {
    pub id: u32,
    /// Index into the command list.
    pub command: usize,
    pub chord: Option<Chord>,
    /// The context it applies in (`editorTextFocus && !editorReadonly`), empty for everywhere.
    pub when: &'static str,
    pub source: Source,
    /// What the application ships, which Reset goes back to.
    pub default: Option<Chord>,
    pub default_when: &'static str,
}

/// The column the table is sorted by.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum SortKey {
    Command,
    Keybinding,
    When,
    Source,
}

/// What the line under the table says, besides what recording says while it happens.
#[derive(Clone, PartialEq, Debug)]
pub enum Notice {
    Idle,
    /// A keybinding was just saved over others: Replace takes it from them, Keep both leaves it.
    Conflict {
        row: u32,
        chord: Chord,
        others: Vec<u32>,
    },
    /// Something just happened (`Copied …`), shown for a few seconds.
    Done(String),
}
