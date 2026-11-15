//! Smart guides: a box being dragged pulls its edges and centre onto the edges and centres of
//! the shapes around it, and the gaps to its neighbours are measured.

use super::geometry::Rect;

/// A line in world units: a guide where two boxes line up, or a gap measured between them. A
/// vertical line runs at `x = at`, from `y = from` to `y = to`.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Line {
    pub vertical: bool,
    pub at: f64,
    pub from: f64,
    pub to: f64,
}

impl Line {
    /// Its two ends, as points.
    pub fn ends(self) -> ((f64, f64), (f64, f64)) {
        if self.vertical {
            ((self.at, self.from), (self.at, self.to))
        } else {
            ((self.from, self.at), (self.to, self.at))
        }
    }

    pub fn length(self) -> String {
        format!("{:.0}", (self.to - self.from).abs())
    }
}

/// The smallest shift, at most `threshold`, that puts one of `values` on one of `lines`.
pub fn nearest(values: &[f64], lines: &[f64], threshold: f64) -> Option<f64> {
    let mut best: Option<f64> = None;
    for &value in values {
        for &line in lines {
            let d = line - value;
            if d.abs() <= threshold && best.is_none_or(|b| d.abs() < b.abs()) {
                best = Some(d);
            }
        }
    }
    best
}

/// The lines every target offers on one axis: its two edges and its centre.
pub fn lines(targets: &[Rect], vertical: bool) -> Vec<f64> {
    targets
        .iter()
        .flat_map(|t| if vertical { t.xs() } else { t.ys() })
        .collect()
}

/// How far a box dragged to `moving` should shift to line up with `targets`.
pub fn snap_move(moving: Rect, targets: &[Rect], threshold: f64) -> (f64, f64) {
    let dx = nearest(&moving.xs(), &lines(targets, true), threshold).unwrap_or(0.0);
    let dy = nearest(&moving.ys(), &lines(targets, false), threshold).unwrap_or(0.0);
    (dx, dy)
}

/// Every line `rect` shares with a target, each drawn from the far end of one box to the far
/// end of the other.
pub fn guides(rect: Rect, targets: &[Rect]) -> Vec<Line> {
    let mut out: Vec<Line> = Vec::new();
    let mut add = |vertical: bool, at: f64, from: f64, to: f64| match out
        .iter_mut()
        .find(|g| g.vertical == vertical && (g.at - at).abs() < 0.01)
    {
        Some(g) => {
            g.from = g.from.min(from);
            g.to = g.to.max(to);
        }
        None => out.push(Line {
            vertical,
            at,
            from,
            to,
        }),
    };
    for t in targets {
        for m in rect.xs() {
            if t.xs().iter().any(|v| (v - m).abs() < 0.01) {
                add(true, m, rect.y.min(t.y), rect.bottom().max(t.bottom()));
            }
        }
        for m in rect.ys() {
            if t.ys().iter().any(|v| (v - m).abs() < 0.01) {
                add(false, m, rect.x.min(t.x), rect.right().max(t.right()));
            }
        }
    }
    out
}

/// The gap from `rect` to the nearest neighbour on each side, or to the inside of the frame it
/// sits in where no neighbour faces it.
pub fn measures(rect: Rect, neighbours: &[Rect], frame: Option<Rect>) -> Vec<Line> {
    let overlap = |a0: f64, a1: f64, b0: f64, b1: f64| {
        let (lo, hi) = (a0.max(b0), a1.min(b1));
        (lo < hi).then_some((lo + hi) / 2.0)
    };
    let mut out = Vec::new();
    // Right, left, down, up.
    for side in 0..4 {
        let horizontal = side < 2;
        let mut best: Option<Line> = None;
        for n in neighbours {
            let along = if horizontal {
                overlap(rect.y, rect.bottom(), n.y, n.bottom())
            } else {
                overlap(rect.x, rect.right(), n.x, n.right())
            };
            let Some(at) = along else { continue };
            let (from, to) = match side {
                0 => (rect.right(), n.x),
                1 => (n.right(), rect.x),
                2 => (rect.bottom(), n.y),
                _ => (n.bottom(), rect.y),
            };
            if to - from > 0.5 && best.is_none_or(|b| to - from < b.to - b.from) {
                best = Some(Line {
                    vertical: !horizontal,
                    at,
                    from,
                    to,
                });
            }
        }
        if best.is_none()
            && let Some(f) = frame
        {
            let (cx, cy) = rect.centre();
            let (from, to, at) = match side {
                0 => (rect.right(), f.right(), cy),
                1 => (f.x, rect.x, cy),
                2 => (rect.bottom(), f.bottom(), cx),
                _ => (f.y, rect.y, cx),
            };
            if to - from > 0.5 {
                best = Some(Line {
                    vertical: !horizontal,
                    at,
                    from,
                    to,
                });
            }
        }
        out.extend(best);
    }
    out
}
