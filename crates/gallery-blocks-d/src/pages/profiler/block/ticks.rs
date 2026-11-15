//! The ruler's ticks: a round step that keeps labels apart, whatever the zoom.

use super::capture::Micros;
use super::geometry::Window;

/// How far apart, in CSS pixels, labelled ticks are at least.
const SPACING: f64 = 96.0;

/// The step between labelled ticks: 1, 2 or 5 times a power of ten microseconds, the smallest
/// that keeps them `SPACING` apart.
pub fn step(view: Window, width: f64) -> Micros {
    let raw = view.len() / width.max(1.0) * SPACING;
    let magnitude = 10_f64.powf(raw.log10().floor());
    [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .map(|m| m * magnitude)
        .find(|step| *step >= raw)
        .unwrap_or(10.0 * magnitude)
}

/// A labelled tick: its index along the capture at this step, which is its key, and its time.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tick {
    pub index: i64,
    pub at: Micros,
}

/// The labelled ticks inside the view.
pub fn ticks(view: Window, step: Micros) -> Vec<Tick> {
    let first = (view.start / step).ceil() as i64;
    let last = (view.end / step).floor() as i64;
    (first..=last)
        .map(|index| Tick {
            index,
            at: index as f64 * step,
        })
        .filter(|tick| tick.at >= 0.0)
        .collect()
}
