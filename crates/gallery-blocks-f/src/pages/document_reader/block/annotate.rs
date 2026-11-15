//! Adding, changing and removing annotations.

use zgui::prelude::*;

use super::annotation::{Annotation, Ink, Mark, Spot, excerpt, highlight_rects};
use super::reader::{Reader, Tool};

/// Who the person reading is, as their annotations are signed.
const YOU: &str = "You";

impl Reader {
    /// Keeps a highlight drawn from one place in the text to another, if it covers anything.
    pub fn add_highlight(self, page: usize, from: Spot, to: Spot) {
        let doc = self.doc();
        if self
            .rects
            .with_untracked(|r| highlight_rects(&doc, r, from, to).is_empty())
        {
            return;
        }
        let id = self.next_id();
        let ink = self.ink.get_untracked();
        self.annotations.update(|all| {
            all.push(Annotation {
                id,
                page,
                mark: Mark::Highlight {
                    from,
                    to,
                    ink,
                    quote: None,
                },
                author: YOU,
                when: "Today".to_owned(),
            });
        });
        self.selected.set(Some(id));
    }

    /// Pins an empty note to a spot of a page and opens its editor. The tool goes back to the
    /// hand, so the next press does not pin another.
    pub fn add_note(self, page: usize, at: (f32, f32)) {
        let id = self.next_id();
        self.annotations.update(|all| {
            all.push(Annotation {
                id,
                page,
                mark: Mark::Note {
                    at,
                    body: String::new(),
                },
                author: YOU,
                when: "Today".to_owned(),
            });
        });
        self.tool.set(Tool::Hand);
        self.selected.set(Some(id));
        self.editing.set(Some(id));
    }

    /// Picks the highlighter's ink, and gives it to the selected highlight.
    pub fn set_ink(self, ink: Ink) {
        self.ink.set(ink);
        let Some(id) = self.selected.get_untracked() else {
            return;
        };
        self.annotations.update(|all| {
            if let Some(Mark::Highlight { ink: old, .. }) =
                all.iter_mut().find(|a| a.id == id).map(|a| &mut a.mark)
            {
                *old = ink;
            }
        });
    }

    pub fn delete_annotation(self, id: u32) {
        self.annotations.update(|all| all.retain(|a| a.id != id));
        if self.selected.get_untracked() == Some(id) {
            self.selected.set(None);
        }
        if self.editing.get_untracked() == Some(id) {
            self.editing.set(None);
        }
    }

    pub fn set_note_body(self, id: u32, text: String) {
        self.annotations.update(|all| {
            if let Some(Mark::Note { body, .. }) =
                all.iter_mut().find(|a| a.id == id).map(|a| &mut a.mark)
            {
                *body = text;
            }
        });
    }

    /// Closes the note editor. A note left empty is not worth keeping.
    pub fn close_editor(self) {
        let Some(id) = self.editing.get_untracked() else {
            return;
        };
        self.editing.set(None);
        let empty = self.annotations.with_untracked(|all| {
            all.iter().any(|a| {
                a.id == id && matches!(&a.mark, Mark::Note { body, .. } if body.trim().is_empty())
            })
        });
        if empty {
            self.delete_annotation(id);
        }
    }

    /// One annotation, tracked.
    pub fn annotation(self, id: u32) -> Option<Annotation> {
        self.annotations
            .with(|all| all.iter().find(|a| a.id == id).cloned())
    }

    /// The annotations' ids in the order the list shows them: by page, then down the page.
    pub fn annotation_order(self) -> Vec<u32> {
        let doc = self.doc();
        self.rects.with(|rects| {
            self.annotations.with(|all| {
                let mut ids: Vec<_> = all.iter().map(|a| (a.order(&doc, rects), a.id)).collect();
                ids.sort();
                ids.into_iter().map(|(_, id)| id).collect()
            })
        })
    }

    /// What the list says an annotation is: a note's text, or the words a highlight covers.
    pub fn summary(self, annotation: &Annotation) -> String {
        match &annotation.mark {
            Mark::Note { body, .. } if body.trim().is_empty() => "Empty note".to_owned(),
            Mark::Note { body, .. } => body.clone(),
            Mark::Highlight {
                quote: Some(quote), ..
            } => (*quote).to_owned(),
            Mark::Highlight { from, to, .. } => {
                let doc = self.doc();
                self.rects.with(|r| excerpt(&doc, r, *from, *to))
            }
        }
    }
}
