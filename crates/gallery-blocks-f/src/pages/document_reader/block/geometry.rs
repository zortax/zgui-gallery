//! Where every page is in the scrolling view, as plain arithmetic.
//!
//! The pages are a column of slots in a scroll region, each slot as large as its page at the
//! current zoom and turned by the current rotation, `GAP` apart and `PAD` from the edges, and
//! centred across. The style sheet lays them out exactly so, which is what lets a zoom keep the
//! point under the pointer still: the point is turned into a page and a spot on that page under
//! the old layout, and back into a scroll offset under the new one.

use super::model::{PAGE_H, PAGE_W};

/// Space around the column of pages, and between two pages, in CSS pixels.
pub const PAD: f32 = 24.0;
pub const GAP: f32 = 16.0;

pub const MIN_ZOOM: f32 = 0.5;
pub const MAX_ZOOM: f32 = 4.0;

/// The zoom levels the buttons and Ctrl with plus or minus step through.
pub const STEPS: [f32; 13] = [
    0.5, 0.67, 0.75, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 4.0,
];

/// How the pages are scaled: to the width of the view, to show a whole page, or by a factor.
#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Zoom {
    FitWidth,
    FitPage,
    Scale(f32),
}

/// A point on a page, in points from its top-left corner, whatever the rotation.
pub type Spot = (f32, f32);

/// A rectangle on a page, in points.
#[derive(Copy, Clone, PartialEq, Debug, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn contains(self, (u, v): Spot) -> bool {
        u >= self.x && u <= self.x + self.w && v >= self.y && v <= self.y + self.h
    }
}

/// A page's size once turned `turn` quarter turns clockwise.
pub fn turned(turn: u8) -> (f32, f32) {
    if turn.is_multiple_of(2) {
        (PAGE_W, PAGE_H)
    } else {
        (PAGE_H, PAGE_W)
    }
}

/// The scale a zoom mode comes to in a view of `port` CSS pixels.
pub fn scale_of(zoom: Zoom, turn: u8, port: (f32, f32)) -> f32 {
    let (w, h) = turned(turn);
    let width = (port.0 - 2.0 * PAD) / w;
    let scale = match zoom {
        Zoom::FitWidth => width,
        Zoom::FitPage => width.min((port.1 - 2.0 * PAD) / h),
        Zoom::Scale(scale) => return scale,
    };
    // Before the view has been measured, there is nothing to fit.
    if port.0 <= 0.0 {
        1.0
    } else {
        scale.clamp(0.25, MAX_ZOOM)
    }
}

/// The CSS transform that puts an unturned sheet of paper, drawn at 100% from its top-left
/// corner, into its slot: scaled, turned, and moved back into the slot's box.
pub fn sheet_transform(turn: u8, scale: f32) -> String {
    let (w, h) = (PAGE_W * scale, PAGE_H * scale);
    match turn % 4 {
        0 => format!("scale({scale})"),
        1 => format!("translate({h}px, 0px) rotate(90deg) scale({scale})"),
        2 => format!("translate({w}px, {h}px) rotate(180deg) scale({scale})"),
        _ => format!("translate(0px, {w}px) rotate(270deg) scale({scale})"),
    }
}

/// A spot on the page, as an offset in its slot at `scale`.
pub fn spot_to_slot(turn: u8, scale: f32, (u, v): Spot) -> (f32, f32) {
    match turn % 4 {
        0 => (u * scale, v * scale),
        1 => ((PAGE_H - v) * scale, u * scale),
        2 => ((PAGE_W - u) * scale, (PAGE_H - v) * scale),
        _ => (v * scale, (PAGE_W - u) * scale),
    }
}

/// An offset in a slot at `scale`, as a spot on the page.
pub fn slot_to_spot(turn: u8, scale: f32, (x, y): (f32, f32)) -> Spot {
    let (x, y) = (x / scale, y / scale);
    match turn % 4 {
        0 => (x, y),
        1 => (y, PAGE_H - x),
        2 => (PAGE_W - x, PAGE_H - y),
        _ => (PAGE_W - y, x),
    }
}

/// The scroll region's geometry for one zoom, rotation and view size.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Layout {
    pub scale: f32,
    pub turn: u8,
    /// The visible size of the scroll region, in CSS pixels.
    pub port: (f32, f32),
    pub pages: usize,
}

impl Layout {
    /// One page's slot, in CSS pixels.
    pub fn slot(self) -> (f32, f32) {
        let (w, h) = turned(self.turn);
        (w * self.scale, h * self.scale)
    }

    /// The size of everything that scrolls.
    pub fn content(self) -> (f32, f32) {
        let (w, h) = self.slot();
        let n = self.pages as f32;
        (
            self.port.0.max(w + 2.0 * PAD),
            2.0 * PAD + n * h + (n - 1.0).max(0.0) * GAP,
        )
    }

    /// Where every slot's left edge is, across.
    pub fn left(self) -> f32 {
        (self.content().0 - self.slot().0) / 2.0
    }

    /// Where page `page`'s slot begins, down.
    pub fn top(self, page: usize) -> f32 {
        PAD + page as f32 * (self.slot().1 + GAP)
    }

    /// The page a point of the scrolled content is on (or nearest), and the spot on it.
    pub fn to_page(self, (x, y): (f32, f32)) -> (usize, Spot) {
        let stride = self.slot().1 + GAP;
        let page = ((y - PAD + GAP / 2.0) / stride).floor();
        let page = page.clamp(0.0, (self.pages.max(1) - 1) as f32) as usize;
        let spot = slot_to_spot(self.turn, self.scale, (x - self.left(), y - self.top(page)));
        (page, spot)
    }

    /// A spot on a page, as a point of the scrolled content.
    pub fn to_content(self, page: usize, spot: Spot) -> (f32, f32) {
        let (x, y) = spot_to_slot(self.turn, self.scale, spot);
        (self.left() + x, self.top(page) + y)
    }

    /// The page that counts as the one being read at a scroll offset: the one under a line a
    /// third of the way down the view.
    pub fn page_at(self, scroll_y: f32) -> usize {
        self.to_page((self.left(), scroll_y + self.port.1 / 3.0)).0
    }

    /// A scroll offset brought inside what can be scrolled.
    pub fn clamp(self, (x, y): (f32, f32)) -> (f32, f32) {
        let (w, h) = self.content();
        (
            x.clamp(0.0, (w - self.port.0).max(0.0)),
            y.clamp(0.0, (h - self.port.1).max(0.0)),
        )
    }
}

/// The next zoom step above or below `scale`.
pub fn step(scale: f32, up: bool) -> f32 {
    let next = if up {
        STEPS.iter().copied().find(|s| *s > scale + 0.001)
    } else {
        STEPS.iter().rev().copied().find(|s| *s < scale - 0.001)
    };
    next.unwrap_or(if up { MAX_ZOOM } else { MIN_ZOOM })
}

/// Where a box drawn on a sheet of paper is on the page, in points, from the two boxes as the
/// window has them: the sheet's (the size of its slot) and the box's own, both in device pixels.
pub fn rect_in(
    turn: u8,
    sheet: zgui::geom::Rect<zgui::geom::DevicePx, zgui::geom::Device>,
    item: zgui::geom::Rect<zgui::geom::DevicePx, zgui::geom::Device>,
) -> Rect {
    let scale = sheet.size.width.0 / turned(turn).0;
    let corner =
        |x: f32, y: f32| slot_to_spot(turn, scale, (x - sheet.origin.x.0, y - sheet.origin.y.0));
    let (ax, ay) = corner(item.origin.x.0, item.origin.y.0);
    let (bx, by) = corner(
        item.origin.x.0 + item.size.width.0,
        item.origin.y.0 + item.size.height.0,
    );
    Rect {
        x: ax.min(bx),
        y: ay.min(by),
        w: (ax - bx).abs(),
        h: (ay - by).abs(),
    }
}
