//! Going places: opening notes in tabs, the graph, and back and forward through where the person
//! has been.

use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;
use zgui_editor::{Command, EditorHandle, Motion, ScrollCmd};

use super::kb::{Entry, Kb, Place};

/// The most tabs the strip holds; opening one more replaces the active tab's note.
const MAX_TABS: usize = 6;

impl Kb {
    /// Shows a note in the editor. A note with a tab is switched to; any other replaces the
    /// note of the active tab, as following a link does in a browser.
    pub fn open(self, id: u32) {
        self.place_tab(id, false);
        self.go(Place::Note(id), true);
    }

    /// Shows a note in a tab of its own, after the active one.
    pub fn open_in_tab(self, id: u32) {
        self.place_tab(id, true);
        self.go(Place::Note(id), true);
    }

    /// Follows a wiki link: to its note, or to a new note of that title when there is none yet.
    pub fn follow(self, target: &str, new_tab: bool) {
        match self.resolve(target) {
            Some(id) if new_tab => self.open_in_tab(id),
            Some(id) => self.open(id),
            None => {
                self.create_from_link(target);
            }
        }
    }

    pub fn show_graph(self) {
        self.go(Place::Graph, true);
    }

    fn place_tab(self, id: u32, new_tab: bool) {
        let active = self.active.get_untracked();
        let editing = matches!(self.place.get_untracked(), Place::Note(_));
        self.tabs.update(|tabs| {
            if tabs.contains(&id) {
                return;
            }
            let at = active.and_then(|a| tabs.iter().position(|&t| t == a));
            match at {
                Some(at) if (editing && !new_tab) || tabs.len() >= MAX_TABS => tabs[at] = id,
                Some(at) => tabs.insert(at + 1, id),
                None => tabs.push(id),
            }
        });
    }

    /// Moves to `place`, remembering where the person came from when `record` says so.
    fn go(self, place: Place, record: bool) {
        let from = self.place.get_untracked();
        if record && from != place {
            self.back.update(|back| back.push(from));
            self.forward.update(Vec::clear);
        }
        if let Place::Note(id) = place {
            self.active.set(Some(id));
            self.expand_to(id);
            self.cursor.set(Some(Entry::Note(id)));
        }
        self.place.set(place);
    }

    /// Whether a place still exists: a deleted or renamed note is still the same note.
    fn reachable(self, place: Place) -> bool {
        match place {
            Place::Note(id) => self.read_untracked(id, |_| ()).is_some(),
            Place::Graph => true,
        }
    }

    pub fn can_go_back(self) -> bool {
        self.back.with(|b| !b.is_empty())
    }

    pub fn can_go_forward(self) -> bool {
        self.forward.with(|f| !f.is_empty())
    }

    /// Back to where the person was before, and on again.
    pub fn go_back(self) {
        self.step_history(true);
    }

    pub fn go_forward(self) {
        self.step_history(false);
    }

    fn step_history(self, back: bool) {
        let (from, to) = if back {
            (self.back, self.forward)
        } else {
            (self.forward, self.back)
        };
        while let Some(place) = from.try_update(Vec::pop).flatten() {
            if self.reachable(place) {
                to.update(|to| to.push(self.place.get_untracked()));
                if let Place::Note(id) = place {
                    self.place_tab(id, false);
                }
                self.go(place, false);
                return;
            }
        }
    }

    /// Switches to the tab of `id` without changing the strip.
    pub fn switch_tab(self, id: u32) {
        self.go(Place::Note(id), true);
    }

    /// The tab before or after the active one, wrapping round.
    pub fn cycle_tab(self, by: i32) {
        let tabs = self.tabs.get_untracked();
        if tabs.is_empty() {
            return;
        }
        let at = self
            .active
            .get_untracked()
            .and_then(|a| tabs.iter().position(|&t| t == a))
            .unwrap_or(0) as i32;
        let next = (at + by).rem_euclid(tabs.len() as i32) as usize;
        self.switch_tab(tabs[next]);
    }

    /// Closes the tab of `id`; closing the active tab shows its neighbour.
    pub fn close_tab(self, id: u32) {
        let mut next = None;
        self.tabs.update(|tabs| {
            if let Some(at) = tabs.iter().position(|&t| t == id) {
                tabs.remove(at);
                next = tabs.get(at.min(tabs.len().saturating_sub(1))).copied();
            }
        });
        if self.active.get_untracked() == Some(id) {
            match next {
                Some(next) => self.go(Place::Note(next), false),
                None => self.active.set(None),
            }
        }
    }

    /// Puts the editor's caret at the start of `line` and scrolls it to the top.
    pub fn reveal_line(self, line: usize) {
        match self.editor.get_untracked() {
            Some(editor) => reveal(&editor, line),
            None => self.reveal.set(Some(line)),
        }
    }

    /// Opens a note and shows `line` in it.
    pub fn open_at(self, id: u32, line: usize) {
        if self.active.get_untracked() == Some(id) && self.editor.get_untracked().is_some() {
            self.go(Place::Note(id), true);
            self.reveal_line(line);
        } else {
            self.reveal.set(Some(line));
            self.open(id);
        }
    }
}

impl Kb {
    /// Scrolls the preview so the block that starts on `line` is at its top.
    pub fn scroll_preview_to(self, line: usize) {
        let key = self
            .parsed
            .with_untracked(|note| note.blocks.iter().find(|b| b.line == line).map(|b| b.key));
        let node = key.and_then(|key| self.blocks.with_value(|blocks| blocks.get(&key).copied()));
        let (Some(node), Some(port)) = (node, self.preview.window_bounds()) else {
            return;
        };
        let Some(at) = node.window_bounds() else {
            return;
        };
        let y = at.origin.y.0 - port.origin.y.0 + self.preview.scroll_offset().y.0;
        let to = Point::new(DevicePx(0.0), DevicePx(y.max(0.0)));
        self.preview
            .scroll_to(ScrollTarget::Offset(to), ScrollBehavior::Smooth);
    }
}

pub fn reveal(editor: &EditorHandle, line: usize) {
    editor.commands([
        Command::Move {
            motion: Motion::GotoLine(line),
            count: 1,
            extend: false,
        },
        Command::Scroll(ScrollCmd::CursorTop),
    ]);
    editor.focus();
}
