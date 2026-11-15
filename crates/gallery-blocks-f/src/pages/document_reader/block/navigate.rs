//! Moving through the document: to a page, to a heading, to an annotation, or to any rectangle
//! of a page.

use zgui::prelude::*;

use super::annotation::{Mark, highlight_rects};
use super::geometry::{GAP, Rect};
use super::model::TextId;
use super::reader::Reader;

/// How far from the edges of the view something brought into view is kept.
const MARGIN: f32 = 32.0;

impl Reader {
    /// Scrolls page `page` (from zero) to the top of the view.
    pub fn go_to_page(self, page: usize) {
        let page = page.min(self.page_count() - 1);
        let layout = self.layout.get_untracked();
        let (x, _) = self.offset();
        self.scroll_to((x, layout.top(page) - GAP / 2.0));
    }

    pub fn step_page(self, by: i32) {
        let page = self.page.get_untracked() as i32 + by;
        self.go_to_page(page.max(0) as usize);
    }

    /// Scrolls the view as little as it takes to show a rectangle of a page, or centres it if
    /// it is not on screen at all.
    pub fn show_rect(self, page: usize, rect: Rect) {
        let layout = self.layout.get_untracked();
        let a = layout.to_content(page, (rect.x, rect.y));
        let b = layout.to_content(page, (rect.x + rect.w, rect.y + rect.h));
        let (left, right) = (a.0.min(b.0), a.0.max(b.0));
        let (top, bottom) = (a.1.min(b.1), a.1.max(b.1));
        let (x, y) = self.offset();
        let (w, h) = layout.port;
        let fits_y = top >= y + MARGIN && bottom <= y + h - MARGIN;
        let fits_x = left >= x && right <= x + w;
        let y = if fits_y { y } else { (top + bottom - h) / 2.0 };
        let x = if fits_x { x } else { (left + right - w) / 2.0 };
        self.scroll_to((x, y));
    }

    /// Scrolls a heading (or any run of text) to near the top of the view.
    pub fn jump_to_text(self, id: TextId) {
        let page = self.doc.with_value(|d| d.text(id).page);
        let Some(rect) = self.rect(id) else {
            self.go_to_page(page);
            return;
        };
        let layout = self.layout.get_untracked();
        let (x, y) = layout.to_content(page, (rect.x, rect.y));
        let (left, _) = self.offset();
        let fits_x = x >= left && x <= left + layout.port.0;
        self.scroll_to((if fits_x { left } else { x - MARGIN }, y - MARGIN));
    }

    /// Selects an annotation and brings it into view; a note's editor opens.
    pub fn jump_to_annotation(self, id: u32) {
        let Some(annotation) = self
            .annotations
            .with_untracked(|all| all.iter().find(|a| a.id == id).cloned())
        else {
            return;
        };
        self.selected.set(Some(id));
        let rect = match &annotation.mark {
            Mark::Highlight { from, to, .. } => {
                let doc = self.doc();
                let rects = self
                    .rects
                    .with_untracked(|r| highlight_rects(&doc, r, *from, *to));
                rects.into_iter().reduce(|a, b| {
                    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
                    Rect {
                        x,
                        y,
                        w: (a.x + a.w).max(b.x + b.w) - x,
                        h: (a.y + a.h).max(b.y + b.h) - y,
                    }
                })
            }
            Mark::Note { at, .. } => Some(Rect {
                x: at.0 - 10.0,
                y: at.1 - 10.0,
                w: 20.0,
                h: 20.0,
            }),
        };
        match rect {
            Some(rect) => self.show_rect(annotation.page, rect),
            None => self.go_to_page(annotation.page),
        }
        if annotation.is_note() {
            self.editing.set(Some(id));
        }
    }

    /// Shows the page being read on its own, filling the window.
    pub fn present(self) {
        self.close_editor();
        self.presenting.set(Some(self.page.get_untracked()));
    }

    pub fn present_step(self, by: i32) {
        if let Some(page) = self.presenting.get_untracked() {
            self.present_at((page as i32 + by).max(0) as usize);
        }
    }

    pub fn present_at(self, page: usize) {
        self.presenting.set(Some(page.min(self.page_count() - 1)));
    }

    /// Back to the pages, at the one that was being presented.
    pub fn stop_presenting(self) {
        if let Some(page) = self.presenting.get_untracked() {
            self.presenting.set(None);
            self.go_to_page(page);
            self.port.focus();
        }
    }
}
