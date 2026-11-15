//! Highlights and sticky notes, and how a highlight becomes rectangles on its page.

use std::collections::HashMap;

use super::geometry::Rect;
use super::model::{Doc, TextId};

/// A place in the text: a run, a line of it, and a position across that line in points.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Spot {
    pub text: TextId,
    pub line: u16,
    pub x: f32,
}

impl Spot {
    /// Reading order: by run, then by line, then across.
    pub fn before(self, other: Spot) -> bool {
        (self.text, self.line) < (other.text, other.line)
            || ((self.text, self.line) == (other.text, other.line) && self.x <= other.x)
    }
}

/// The colours a highlight can have.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Ink {
    Yellow,
    Green,
    Pink,
}

impl Ink {
    pub const ALL: [Ink; 3] = [Ink::Yellow, Ink::Green, Ink::Pink];

    pub fn key(self) -> &'static str {
        match self {
            Ink::Yellow => "yellow",
            Ink::Green => "green",
            Ink::Pink => "pink",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Ink::Yellow => "Yellow",
            Ink::Green => "Green",
            Ink::Pink => "Pink",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Mark {
    /// Text from one spot to another, line by line, and the words it covers when they are
    /// known exactly (otherwise the list estimates them from the lines).
    Highlight {
        from: Spot,
        to: Spot,
        ink: Ink,
        quote: Option<&'static str>,
    },
    /// A note pinned to a point of the page.
    Note { at: (f32, f32), body: String },
}

#[derive(Clone, PartialEq, Debug)]
pub struct Annotation {
    pub id: u32,
    pub page: usize,
    pub mark: Mark,
    pub author: &'static str,
    pub when: String,
}

impl Annotation {
    pub fn is_note(&self) -> bool {
        matches!(self.mark, Mark::Note { .. })
    }

    /// Where it sorts in the list: by page, then from the top of the page down.
    pub fn order(&self, doc: &Doc, rects: &HashMap<TextId, Rect>) -> (usize, i32, i32) {
        let (x, y) = match &self.mark {
            Mark::Highlight { from, .. } => rects.get(&from.text).map_or((0.0, 0.0), |r| {
                let line = doc.text(from.text).kind.line();
                (from.x, r.y + f32::from(from.line) * line)
            }),
            Mark::Note { at, .. } => *at,
        };
        (self.page, y as i32, x as i32)
    }
}

/// How many lines a run of `kind` takes in a rectangle of height `h`.
pub fn lines_in(h: f32, line: f32) -> u16 {
    (h / line).round().max(1.0) as u16
}

/// The rectangles a highlight covers on its page, one per line, from the measured boxes of the
/// runs it spans. Runs not yet measured are left out until they are.
pub fn highlight_rects(
    doc: &Doc,
    rects: &HashMap<TextId, Rect>,
    from: Spot,
    to: Spot,
) -> Vec<Rect> {
    let (from, to) = if from.before(to) {
        (from, to)
    } else {
        (to, from)
    };
    let mut out = Vec::new();
    for id in from.text.0..=to.text.0 {
        let id = TextId(id);
        let Some(rect) = rects.get(&id) else { continue };
        let line = doc.text(id).kind.line();
        let last = lines_in(rect.h, line) - 1;
        let first_line = if id == from.text {
            from.line.min(last)
        } else {
            0
        };
        let last_line = if id == to.text {
            to.line.min(last)
        } else {
            last
        };
        for k in first_line..=last_line {
            let x0 = if id == from.text && k == from.line {
                from.x
            } else {
                rect.x
            };
            let x1 = if id == to.text && k == to.line {
                to.x
            } else {
                rect.x + rect.w
            };
            let (x0, x1) = (
                x0.clamp(rect.x, rect.x + rect.w),
                x1.clamp(rect.x, rect.x + rect.w),
            );
            if x1 - x0 > 1.0 {
                out.push(Rect {
                    x: x0,
                    y: rect.y + f32::from(k) * line,
                    w: x1 - x0,
                    h: line,
                });
            }
        }
    }
    out
}

/// The words a highlight covers, as near as the line-by-line geometry can tell: each line is
/// taken to hold an equal share of its run's characters.
pub fn excerpt(doc: &Doc, rects: &HashMap<TextId, Rect>, from: Spot, to: Spot) -> String {
    let (from, to) = if from.before(to) {
        (from, to)
    } else {
        (to, from)
    };
    let mut words: Vec<&str> = Vec::new();
    for id in from.text.0..=to.text.0 {
        let id = TextId(id);
        let Some(rect) = rects.get(&id) else { continue };
        let text = doc.text(id);
        let lines = f32::from(lines_in(rect.h, text.kind.line()));
        let at = |spot: Spot| {
            let across = ((spot.x - rect.x) / rect.w).clamp(0.0, 1.0);
            ((f32::from(spot.line) + across) / lines * text.text.chars().count() as f32) as usize
        };
        let start = if id == from.text { at(from) } else { 0 };
        let end = if id == to.text { at(to) } else { usize::MAX };
        let mut count = 0;
        for word in text.text.split_whitespace() {
            let middle = count + word.chars().count() / 2;
            if middle >= start && middle <= end {
                words.push(word);
            }
            count += word.chars().count() + 1;
        }
    }
    let mut out = words.join(" ");
    if out.chars().count() > 160 {
        out = out.chars().take(157).collect::<String>() + "…";
    }
    out
}
