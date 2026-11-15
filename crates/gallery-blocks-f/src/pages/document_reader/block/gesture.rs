//! Presses on the pages. The column of pages captures the pointer for every press, so a drag
//! that leaves a page or the view still reaches it; what the press does depends on the tool.

use zgui::prelude::*;

use super::annotation::{Mark, Spot, highlight_rects, lines_in};
use super::geometry::slot_to_spot;
use super::model::{PAGE_H, PAGE_W};
use super::reader::{Reader, Tool};

/// How far the pointer must travel before a press is a drag rather than a click.
const SLOP: f32 = 3.0;

/// A press in progress.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Press {
    pub tool: Tool,
    /// Where it began, in window CSS pixels, and where the view was scrolled to then.
    pub x: f32,
    pub y: f32,
    pub scroll: (f32, f32),
    pub moved: bool,
}

impl Reader {
    /// The page under a window position and the spot on it.
    pub fn spot_at(self, x: f32, y: f32) -> Option<(usize, (f32, f32))> {
        let port = self.port.window_bounds()?;
        let px = self.port.scale();
        let (sx, sy) = self.offset();
        let content = (x - port.origin.x.0 / px + sx, y - port.origin.y.0 / px + sy);
        Some(self.layout.get_untracked().to_page(content))
    }

    /// Where a window position is relative to page `page`, even off its edges.
    fn spot_on(self, page: usize, x: f32, y: f32) -> Option<(f32, f32)> {
        let port = self.port.window_bounds()?;
        let px = self.port.scale();
        let (sx, sy) = self.offset();
        let layout = self.layout.get_untracked();
        let (cx, cy) = (x - port.origin.x.0 / px + sx, y - port.origin.y.0 / px + sy);
        Some(slot_to_spot(
            layout.turn,
            layout.scale,
            (cx - layout.left(), cy - layout.top(page)),
        ))
    }

    /// The place in the text a spot of a page is at: the run under it, or with `nearest`, the
    /// closest run in the same column when the spot is between runs.
    fn text_spot(self, page: usize, (u, v): (f32, f32), nearest: bool) -> Option<Spot> {
        let doc = self.doc();
        self.rects.with_untracked(|rects| {
            let on_page = doc
                .texts
                .iter()
                .filter(|t| t.page == page)
                .filter_map(|t| rects.get(&t.id).map(|r| (t, *r)));
            let distance = |r: super::geometry::Rect| {
                let dx = (r.x - u).max(u - (r.x + r.w)).max(0.0);
                let dy = (r.y - v).max(v - (r.y + r.h)).max(0.0);
                dx * 4.0 + dy
            };
            let (text, rect) = on_page
                .filter(|(_, r)| nearest || r.contains((u, v)))
                .min_by(|a, b| distance(a.1).total_cmp(&distance(b.1)))?;
            let line = text.kind.line();
            let last = lines_in(rect.h, line) - 1;
            let row = ((v - rect.y) / line).floor().clamp(0.0, f32::from(last)) as u16;
            Some(Spot {
                text: text.id,
                line: row,
                x: u.clamp(rect.x, rect.x + rect.w),
            })
        })
    }

    pub fn press(self, x: f32, y: f32) {
        let tool = self.tool.get_untracked();
        self.press.set_value(Some(Press {
            tool,
            x,
            y,
            scroll: self.offset(),
            moved: false,
        }));
        let Some((page, spot)) = self.spot_at(x, y) else {
            return;
        };
        let on_paper = spot.0 >= 0.0 && spot.0 <= PAGE_W && spot.1 >= 0.0 && spot.1 <= PAGE_H;
        match tool {
            Tool::Highlight => {
                if self.rects.with_untracked(|r| r.is_empty()) {
                    self.measure();
                }
                if let Some(at) = self.text_spot(page, spot, false) {
                    self.live.set(Some((page, at, at)));
                }
            }
            Tool::Note if on_paper => {
                self.press.set_value(None);
                self.add_note(page, spot);
            }
            _ => {}
        }
    }

    pub fn drag(self, x: f32, y: f32) {
        let Some(mut press) = self.press.get_value() else {
            return;
        };
        if !press.moved && (x - press.x).hypot(y - press.y) < SLOP {
            return;
        }
        press.moved = true;
        self.press.set_value(Some(press));
        match press.tool {
            Tool::Hand => {
                self.scroll_to((
                    press.scroll.0 - (x - press.x),
                    press.scroll.1 - (y - press.y),
                ));
            }
            Tool::Highlight => {
                let Some((page, from, _)) = self.live.get_untracked() else {
                    return;
                };
                // A highlight stays on the page it began on, wherever the pointer goes.
                let Some(spot) = self.spot_on(page, x, y) else {
                    return;
                };
                if let Some(to) = self.text_spot(page, spot, true) {
                    self.live.set(Some((page, from, to)));
                }
            }
            Tool::Note => {}
        }
    }

    /// The pointer was let go: a drawn highlight is kept, and a press with the hand that never
    /// moved selects the highlight under it, or nothing.
    pub fn release(self, x: f32, y: f32) {
        let press = self.press.get_value();
        self.press.set_value(None);
        let Some(press) = press else { return };
        match press.tool {
            Tool::Highlight => {
                if let Some((page, from, to)) = self.live.get_untracked() {
                    self.live.set(None);
                    if press.moved {
                        self.add_highlight(page, from, to);
                    }
                }
            }
            Tool::Hand if !press.moved => {
                let hit = self
                    .spot_at(x, y)
                    .and_then(|(page, spot)| self.highlight_at(page, spot));
                self.selected.set(hit);
            }
            _ => {}
        }
    }

    /// The highlight drawn over a spot of a page, if any.
    fn highlight_at(self, page: usize, spot: (f32, f32)) -> Option<u32> {
        let doc = self.doc();
        let rects = self.rects;
        self.annotations.with_untracked(|all| {
            all.iter()
                .filter(|a| a.page == page)
                .find(|a| match &a.mark {
                    Mark::Highlight { from, to, .. } => rects.with_untracked(|r| {
                        highlight_rects(&doc, r, *from, *to)
                            .iter()
                            .any(|rect| rect.contains(spot))
                    }),
                    Mark::Note { .. } => false,
                })
                .map(|a| a.id)
        })
    }

    pub fn is_pressed(self) -> bool {
        self.press.get_value().is_some()
    }
}
