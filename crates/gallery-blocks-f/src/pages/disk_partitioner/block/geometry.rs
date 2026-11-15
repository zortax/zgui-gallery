//! Where each piece of a device bar is drawn, as fractions of the bar's width.

use super::model::{Seg, SegKey};

/// No piece is drawn narrower than this share of the bar, so a 512 MiB EFI partition on a
/// terabyte disk can still be seen and pressed. The rest share what is left in proportion.
pub const FLOOR: f64 = 0.022;

/// A piece's left edge and width, as fractions of the bar.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Span {
    pub left: f64,
    pub width: f64,
}

impl Span {
    pub fn right(self) -> f64 {
        self.left + self.width
    }

    /// `left` and `width` for the style sheet, as percentages.
    pub fn css(self) -> (String, String) {
        (
            format!("{:.4}%", self.left * 100.0),
            format!("{:.4}%", self.width * 100.0),
        )
    }
}

/// Proportional widths with a floor: pieces that would come out under `FLOOR` get exactly
/// that, and the others divide the remainder by size, until no more fall under it.
pub fn layout(segs: &[Seg]) -> Vec<(SegKey, Span)> {
    let mut floored = vec![false; segs.len()];
    let widths = loop {
        let spare = 1.0 - FLOOR * floored.iter().filter(|f| **f).count() as f64;
        let total: u64 = segs
            .iter()
            .zip(&floored)
            .filter(|(_, f)| !**f)
            .map(|(s, _)| s.size)
            .sum();
        let widths: Vec<f64> = segs
            .iter()
            .zip(&floored)
            .map(|(s, f)| match f {
                true => FLOOR,
                false => spare * s.size as f64 / total.max(1) as f64,
            })
            .collect();
        let mut changed = false;
        for (width, f) in widths.iter().zip(floored.iter_mut()) {
            if !*f && *width < FLOOR {
                *f = true;
                changed = true;
            }
        }
        if !changed {
            break widths;
        }
    };
    let mut left = 0.0;
    segs.iter()
        .zip(widths)
        .map(|(seg, width)| {
            let span = Span { left, width };
            left += width;
            (seg.key, span)
        })
        .collect()
}

/// The span of one key in a layout.
pub fn span_of(layout: &[(SegKey, Span)], key: SegKey) -> Option<Span> {
    layout.iter().find(|(k, _)| *k == key).map(|(_, s)| *s)
}
