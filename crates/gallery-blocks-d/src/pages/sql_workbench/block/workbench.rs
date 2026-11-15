use zgui::prelude::*;
use zgui_editor::{Command, Motion, ScrollCmd, Selection};

use super::grid::Grid;
use super::queries::Queries;
use super::runner::Runner;
use super::tree::Tree;

/// The whole workbench: the consoles, the runner, the result grid and the explorer. Every part
/// is `Copy`, so every component gets the same one, and the methods here and in `run.rs` are
/// the only code that acts across parts.
#[derive(Copy, Clone)]
pub struct Workbench {
    pub queries: Queries,
    pub runner: Runner,
    pub grid: Grid,
    pub tree: Tree,
}

impl Workbench {
    pub fn new() -> Self {
        let bench = Self {
            queries: Queries::new(),
            runner: Runner::new(),
            grid: Grid::new(),
            tree: Tree::new(),
        };
        bench.run_at_start();
        bench
    }

    /// Types `text` at the caret of the active console and gives it the focus.
    pub fn insert(self, text: &str) {
        if let Some(editor) = self.queries.active_editor() {
            editor.command(Command::Insert(text.to_owned()));
            editor.focus();
        }
    }

    /// "Select top 100": a console of its own for the relation, run at once.
    pub fn select_top(self, relation: &str) {
        let title = format!("{}.sql", relation.rsplit('.').next().unwrap_or(relation));
        let text = format!("SELECT *\nFROM {relation}\nLIMIT 100;\n");
        let id = match self.queries.find(&title) {
            Some(id) => {
                self.queries.active.set(id);
                id
            }
            None => self.queries.open(title, &text),
        };
        self.run_text(id, &text, 0, false);
    }

    /// Adds a statement from the history to the end of the active console and selects it, so
    /// Ctrl+Enter runs exactly it.
    pub fn reuse(self, sql: &str) {
        let Some(editor) = self.queries.active_editor() else {
            return;
        };
        let len = editor.query(|s| s.rope().len_bytes());
        let lead = if len == 0 { "" } else { "\n\n" };
        let text = format!("{lead}{sql};");
        editor.commands([
            Command::Move {
                motion: Motion::DocumentEnd,
                count: 1,
                extend: false,
            },
            Command::Insert(text.clone()),
        ]);
        let end = len + text.len();
        editor.command(Command::SetSelections {
            selections: vec![Selection::new(len + lead.len(), end - 1)],
            primary: 0,
        });
        editor.command(Command::Scroll(ScrollCmd::EnsureCursorVisible));
        editor.focus();
    }

    /// Puts the caret where a message points, in its console.
    pub fn go_to(self, tab: u32, at: usize) {
        self.queries.active.set(tab);
        if let Some(editor) = self.queries.editor_untracked(tab) {
            editor.commands([
                Command::Move {
                    motion: Motion::To(at),
                    count: 1,
                    extend: false,
                },
                Command::Scroll(ScrollCmd::CursorCenter),
            ]);
            editor.focus();
        }
    }
}
