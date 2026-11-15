use zgui::prelude::*;

use super::expr_eval::{Scope, holds};
use super::sources::FileId;
use super::trace::Stop;

#[derive(Clone, PartialEq, Debug)]
pub struct Breakpoint {
    pub id: u32,
    pub file: FileId,
    /// The line, counting from zero.
    pub line: usize,
    pub enabled: bool,
    pub condition: Option<String>,
    /// How many times the program stopped here in this session.
    pub hits: u32,
}

/// The breakpoints, kept in file and line order, and the two switches over all of them.
#[derive(Copy, Clone)]
pub struct Breakpoints {
    pub list: RwSignal<Vec<Breakpoint>, LocalStorage>,
    /// Whether a panic stops the program, before it unwinds.
    pub panics: RwSignal<bool, LocalStorage>,
    /// Off, no breakpoint is hit, though each keeps its own enabled state.
    pub active: RwSignal<bool, LocalStorage>,
    pub selected: RwSignal<Option<u32>, LocalStorage>,
    next: StoredValue<u32, LocalStorage>,
}

/// The line containing `marker` in `file`, from zero.
fn line_of(file: FileId, marker: &str) -> usize {
    file.source()
        .lines()
        .position(|l| l.contains(marker))
        .unwrap_or(0)
}

impl Breakpoints {
    pub fn new() -> Self {
        let preset = |id, file, marker, enabled, condition: Option<&str>| Breakpoint {
            id,
            file,
            line: line_of(file, marker),
            enabled,
            condition: condition.map(str::to_owned),
            hits: 0,
        };
        let mut list = vec![
            preset(1, FileId::Eval, "let b = eval(rhs, env);", true, None),
            preset(2, FileId::Main, "println!(\"[{n}]", true, None),
            preset(3, FileId::Lexer, "'+' | '-' | '*'", true, Some("c == '/'")),
            preset(4, FileId::Parser, "Some(Token::LParen) => {", false, None),
        ];
        list.sort_by_key(|b| (b.file.index(), b.line));
        Self {
            list: RwSignal::new_local(list),
            panics: RwSignal::new_local(true),
            active: RwSignal::new_local(true),
            selected: RwSignal::new_local(Some(1)),
            next: StoredValue::new_local(5),
        }
    }

    /// The breakpoint on `line` of `file`, tracked.
    pub fn at(self, file: FileId, line: usize) -> Option<Breakpoint> {
        self.list
            .with(|l| l.iter().find(|b| b.file == file && b.line == line).cloned())
    }

    pub fn get(self, id: u32) -> Option<Breakpoint> {
        self.list.with(|l| l.iter().find(|b| b.id == id).cloned())
    }

    /// Where a breakpoint asked for on `line` goes: that line when it has code, or the next one
    /// that does, two lines down at most.
    pub fn snap(file: FileId, line: usize) -> Option<usize> {
        (line..line + 3).find(|&l| file.is_code(l))
    }

    /// Adds a breakpoint on `line`, or removes the one there.
    pub fn toggle(self, file: FileId, line: usize) {
        let Some(line) = Self::snap(file, line) else {
            return;
        };
        match self.at(file, line) {
            Some(b) => self.remove(b.id),
            None => {
                self.add(file, line, None);
            }
        }
    }

    pub fn add(self, file: FileId, line: usize, condition: Option<String>) -> Option<u32> {
        let line = Self::snap(file, line)?;
        if let Some(b) = self.at(file, line) {
            return Some(b.id);
        }
        let id = self.next.get_value();
        self.next.set_value(id + 1);
        self.list.update(|l| {
            l.push(Breakpoint {
                id,
                file,
                line,
                enabled: true,
                condition,
                hits: 0,
            });
            l.sort_by_key(|b| (b.file.index(), b.line));
        });
        self.selected.set(Some(id));
        Some(id)
    }

    pub fn remove(self, id: u32) {
        self.list.update(|l| l.retain(|b| b.id != id));
        if self.selected.get_untracked() == Some(id) {
            self.selected.set(None);
        }
    }

    pub fn remove_all(self) {
        self.list.set(Vec::new());
        self.selected.set(None);
    }

    fn change(self, id: u32, f: impl FnOnce(&mut Breakpoint)) {
        self.list.update(|l| {
            if let Some(b) = l.iter_mut().find(|b| b.id == id) {
                f(b);
            }
        });
    }

    pub fn set_enabled(self, id: u32, enabled: bool) {
        self.change(id, |b| b.enabled = enabled);
    }

    pub fn set_condition(self, id: u32, condition: Option<String>) {
        self.change(id, |b| b.condition = condition);
    }

    pub fn reset_hits(self) {
        self.list.update(|l| l.iter_mut().for_each(|b| b.hits = 0));
    }

    /// Whether the program stops at `stop` for a breakpoint: which one, and the error its
    /// condition gave, if it could not be evaluated (the program stops then, so it can be fixed).
    pub fn hit(self, stop: &Stop) -> Option<(u32, Option<String>)> {
        if stop.resumed || stop.panic || !self.active.get_untracked() {
            return None;
        }
        let (file, line) = stop.location()?;
        let found = self.list.with_untracked(|l| {
            l.iter()
                .find(|b| b.enabled && b.file == file && b.line == line)
                .cloned()
        })?;
        let frame = stop.frames.first()?;
        let scope = Scope {
            locals: &frame.locals,
            statics: &stop.statics,
        };
        let error = match found.condition.as_deref().map(|c| holds(c, &scope)) {
            Some(Ok(false)) => return None,
            Some(Err(error)) => Some(error),
            _ => None,
        };
        self.change(found.id, |b| b.hits += 1);
        Some((found.id, error))
    }
}
