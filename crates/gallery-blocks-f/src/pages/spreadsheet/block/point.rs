//! Pointing: while a formula is being typed and the caret sits where a reference can go, a
//! pressed cell writes its address into the formula, a drag makes it a range, and the arrow keys
//! move it.

use core::ops::Range;

use zgui::prelude::*;

use super::addr::{Addr, Area};
use super::book::{Book, Editing};

/// The reference being pointed: where it is in the draft, and the cells it names.
#[derive(Clone, PartialEq, Debug)]
pub struct Pointing {
    pub span: Range<usize>,
    pub anchor: Addr,
    pub to: Addr,
}

impl Pointing {
    pub fn area(&self) -> Area {
        Area::spanning(self.anchor, self.to)
    }
}

impl Book {
    /// A press on `at`: written into the formula, when the formula has room for a reference
    /// where its caret is. With `extend`, the reference pointed at already grows to `at`.
    pub fn point_at(self, at: Addr, extend: bool) -> bool {
        let Some(span) = self.reference_span() else {
            return false;
        };
        let anchor = match self.pointing.get_untracked() {
            Some(pointing) if extend => pointing.anchor,
            _ => at,
        };
        self.write_reference(span, anchor, at);
        true
    }

    /// The pointer dragged on to `at`: the reference becomes the range from where it started.
    pub fn point_to(self, at: Addr) {
        if let Some(pointing) = self.pointing.get_untracked() {
            self.write_reference(pointing.span, pointing.anchor, at);
        }
    }

    /// An arrow key while typing a formula: moves the reference, from the cell being edited
    /// when there is none yet. With `extend`, it grows instead.
    pub fn point_by(self, dc: i32, dr: i32, extend: bool) -> bool {
        let Some(span) = self.reference_span() else {
            return false;
        };
        let current = self.pointing.get_untracked();
        let from = current
            .as_ref()
            .map_or_else(|| self.cursor.get_untracked(), |p| p.to);
        let to = from.step(dc, dr);
        let anchor = match current {
            Some(pointing) if extend => pointing.anchor,
            _ => to,
        };
        self.write_reference(span, anchor, to);
        self.reveal(to);
        true
    }

    /// Typing anything else ends the pointing. The address stays in the formula.
    pub fn stop_pointing(self) {
        if self.pointing.get_untracked().is_some() {
            self.pointing.set(None);
        }
    }

    /// The field the formula is being typed in.
    fn field(self) -> NodeRef {
        if self.editing.get_untracked() == Some(Editing::Bar) {
            self.bar
        } else {
            self.editor
        }
    }

    /// Where in the draft a pointed reference goes: over the one pointed at last, when the caret
    /// is still at its end, or at the caret, after `=`, `(`, `,` or an operator.
    fn reference_span(self) -> Option<Range<usize>> {
        self.editing.get_untracked()?;
        let draft = self.draft.get_untracked();
        if !draft.starts_with('=') {
            return None;
        }
        let caret = self
            .field()
            .selection()
            .map_or(draft.len(), |selection| selection.end)
            .min(draft.len());
        if let Some(pointing) = self.pointing.get_untracked()
            && pointing.span.end == caret
        {
            return Some(pointing.span);
        }
        let before = draft.get(..caret)?.trim_end();
        let opens = before.ends_with(['=', '(', ',', ':', '+', '-', '*', '/', '^', '×', '÷', '−']);
        opens.then_some(caret..caret)
    }

    /// Writes `B4` or `B4:D9` over `span` and puts the caret after it.
    fn write_reference(self, span: Range<usize>, anchor: Addr, to: Addr) {
        let area = Area::spanning(anchor, to);
        let name = if area.is_cell() {
            area.from.name()
        } else {
            format!("{}:{}", area.from.name(), area.to.name())
        };
        let end = span.start + name.len();
        let mut draft = self.draft.get_untracked();
        draft.replace_range(span.clone(), &name);
        // `draft` reaches the field only once this listener has returned, and a caret placed
        // before then is placed in the old text. So the field is handed the text first.
        let field = self.field();
        field.set_value(&draft);
        field.set_selection(end..end);
        self.draft.set(draft);
        self.pointing.set(Some(Pointing {
            span: span.start..end,
            anchor,
            to,
        }));
    }
}
