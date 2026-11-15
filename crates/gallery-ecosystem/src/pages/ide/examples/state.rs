//! What every part of the IDE shares: the files, the open tabs and the live handles.

use zgui::prelude::*;
use zgui_editor::{Command, EditorHandle, Motion, ScrollCmd};
use zgui_terminal::TerminalHandle;

use super::workspace::{self, WorkspaceFile};

/// The IDE's state. Every field is an arena handle, so the whole thing is `Copy`.
#[derive(Clone, Copy)]
pub struct Ide {
    /// Every file of the project.
    pub files: StoredValue<Vec<WorkspaceFile>, LocalStorage>,
    /// The paths with a tab, in tab order.
    pub open: RwSignal<Vec<&'static str>, LocalStorage>,
    /// The path in the editor.
    pub active: RwSignal<Option<&'static str>, LocalStorage>,
    /// Bumped by every edit and every save, for what shows unsaved changes.
    pub edits: RwSignal<u64, LocalStorage>,
    /// The editor of the active file, while one is mounted.
    pub editor: RwSignal<Option<EditorHandle>, LocalStorage>,
    /// The terminal of the bottom panel.
    pub terminal: RwSignal<Option<TerminalHandle>, LocalStorage>,
    /// A line the next editor to mount should put its caret on.
    pub goto: RwSignal<Option<usize>, LocalStorage>,
}

impl Ide {
    /// A workspace with a few tabs open.
    pub fn new() -> Self {
        Self {
            files: StoredValue::new_local(workspace::files()),
            open: RwSignal::new_local(vec!["src/main.rs", "src/lexer.rs", "Cargo.toml"]),
            active: RwSignal::new_local(Some("src/lexer.rs")),
            edits: RwSignal::new_local(0),
            editor: RwSignal::new_local(None),
            terminal: RwSignal::new_local(None),
            goto: RwSignal::new_local(None),
        }
    }

    /// The file at `path`.
    pub fn file(self, path: &str) -> Option<WorkspaceFile> {
        self.files
            .with_value(|files| files.iter().find(|file| file.path == path).cloned())
    }

    /// The file in the editor.
    pub fn active_file(self) -> Option<WorkspaceFile> {
        self.active.get().and_then(|path| self.file(path))
    }

    /// Shows `path` in the editor, opening a tab for it when it has none.
    pub fn open_file(self, path: &'static str) {
        self.open.update(|open| {
            if !open.contains(&path) {
                open.push(path);
            }
        });
        self.active.set(Some(path));
    }

    /// Shows `path` with the caret on `line`, counting from one.
    pub fn open_at(self, path: &'static str, line: usize) {
        let showing = self.active.get_untracked() == Some(path);
        match self.editor.get_untracked() {
            Some(editor) if showing => Self::reveal(&editor, line - 1),
            _ => {
                self.goto.set(Some(line - 1));
                self.open_file(path);
            }
        }
    }

    /// Puts the caret of `editor` on `line`, counting from zero, and scrolls to it.
    pub fn reveal(editor: &EditorHandle, line: usize) {
        editor.commands([
            Command::Move {
                motion: Motion::GotoLine(line),
                count: 1,
                extend: false,
            },
            Command::Scroll(ScrollCmd::CursorCenter),
        ]);
        editor.focus();
    }

    /// Closes the tab of `path`; closing the active tab activates its neighbour.
    pub fn close(self, path: &'static str) {
        let mut next = None;
        self.open.update(|open| {
            if let Some(index) = open.iter().position(|p| *p == path) {
                open.remove(index);
                next = open.get(index.min(open.len().saturating_sub(1))).copied();
            }
        });
        if self.active.get_untracked() == Some(path) {
            self.active.set(next);
        }
    }

    /// Whether `path` has unsaved changes. Tracks edits and saves.
    pub fn is_dirty(self, path: &str) -> bool {
        self.edits.get();
        self.file(path).is_some_and(|file| file.is_dirty())
    }

    /// How many files have unsaved changes. Tracks edits and saves.
    pub fn dirty_count(self) -> usize {
        self.edits.get();
        self.files
            .with_value(|files| files.iter().filter(|file| file.is_dirty()).count())
    }

    /// Saves the active file.
    pub fn save_active(self) {
        if let Some(file) = self.active.get_untracked().and_then(|path| self.file(path)) {
            file.save();
            self.edits.update(|n| *n += 1);
        }
    }

    /// Types a command into the terminal, as if somebody had.
    pub fn run(self, command: &str) {
        if let Some(terminal) = self.terminal.get_untracked() {
            terminal.write(format!("{command}\r"));
        }
    }
}
