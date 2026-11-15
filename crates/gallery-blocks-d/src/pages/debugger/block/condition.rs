use zgui::prelude::*;

use super::breakpoints::Breakpoints;
use super::expr_parse::parse;
use super::session::Session;
use super::sources::FileId;

/// The condition being typed for a breakpoint, in the popover at its line.
#[derive(Copy, Clone)]
pub struct Condition {
    pub open: RwSignal<bool, LocalStorage>,
    pub file: RwSignal<FileId, LocalStorage>,
    pub line: RwSignal<usize, LocalStorage>,
    pub draft: RwSignal<String, LocalStorage>,
    /// The line's top and height inside its editor, in CSS pixels: where the anchor sits.
    pub top: RwSignal<f32, LocalStorage>,
    pub height: RwSignal<f32, LocalStorage>,
    pub input: NodeRef,
}

impl Condition {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new_local(false),
            file: RwSignal::new_local(FileId::Main),
            line: RwSignal::new_local(0),
            draft: RwSignal::new_local(String::new()),
            top: RwSignal::new_local(0.0),
            height: RwSignal::new_local(20.0),
            input: NodeRef::new(),
        }
    }

    /// What is wrong with the typed condition, if it does not parse. Tracked.
    pub fn problem(self) -> Option<String> {
        let draft = self.draft.get();
        if draft.trim().is_empty() {
            return None;
        }
        parse(&draft).err()
    }
}

impl Session {
    /// Opens the condition popover at `line`, with the breakpoint's condition when it has one.
    pub fn edit_condition(self, file: FileId, line: usize) {
        let Some(line) = Breakpoints::snap(file, line) else {
            return;
        };
        let current = self
            .breakpoints
            .at(file, line)
            .and_then(|b| b.condition)
            .unwrap_or_default();
        let c = self.condition;
        c.file.set(file);
        c.line.set(line);
        c.draft.set(current);
        self.shown.set(file);
        if let Some(editor) = self.editor_untracked(file) {
            let start = editor.query(|s| s.rope().line_to_byte(line));
            if let Some(at) = editor.local_point_for_byte(start) {
                c.top.set(at.y);
                c.height.set(at.height);
            }
        }
        c.open.set(true);
    }

    /// Sets the typed condition on the breakpoint at the line, adding one if there is none.
    pub fn save_condition(self) {
        let c = self.condition;
        if c.problem().is_some() {
            return;
        }
        let text = c.draft.get_untracked().trim().to_owned();
        let condition = (!text.is_empty()).then_some(text);
        let (file, line) = (c.file.get_untracked(), c.line.get_untracked());
        match self.breakpoints.at(file, line) {
            Some(b) => self.breakpoints.set_condition(b.id, condition),
            None => {
                self.breakpoints.add(file, line, condition);
            }
        }
        self.close_condition();
    }

    pub fn close_condition(self) {
        self.condition.open.set(false);
        if let Some(editor) = self.editor_untracked(self.condition.file.get_untracked()) {
            editor.focus();
        }
    }
}
