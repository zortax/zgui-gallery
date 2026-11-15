//! What the capture adds up to: per-function statistics over a range of frames, and the
//! capture's own summary.

use std::cmp::Ordering;

use super::capture::{Capture, Micros};
use super::data::{BUDGET_60, FUNCS, FuncId};

/// The frames a statistic covers, inclusive.
pub type Frames = (usize, usize);

/// One function's row of the statistics table.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct FuncStats {
    pub func: FuncId,
    pub count: usize,
    pub total: Micros,
    pub self_time: Micros,
    pub max: Micros,
}

impl FuncStats {
    pub fn mean(&self) -> Micros {
        if self.count == 0 {
            0.0
        } else {
            self.total / self.count as f64
        }
    }
}

/// Every function's statistics over the spans of `frames`, in function order.
pub fn function_stats(capture: &Capture, frames: Frames) -> Vec<FuncStats> {
    let mut rows: Vec<FuncStats> = (0..FUNCS.len())
        .map(|func| FuncStats {
            func: func as FuncId,
            count: 0,
            total: 0.0,
            self_time: 0.0,
            max: 0.0,
        })
        .collect();
    let range = frames.0..=frames.1;
    for span in capture
        .spans
        .iter()
        .filter(|s| range.contains(&usize::from(s.frame)))
    {
        let row = &mut rows[usize::from(span.func)];
        row.count += 1;
        row.total += span.duration();
        row.self_time += span.self_time;
        row.max = row.max.max(span.duration());
    }
    rows
}

/// What the statistics table can be sorted by.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SortKey {
    Name,
    Count,
    Total,
    SelfTime,
    Mean,
    Max,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Sort {
    pub key: SortKey,
    pub descending: bool,
}

/// The order of the rows under `sort`. Functions that did not run in the range go last, so the
/// rows that matter stay at the top whatever the direction.
pub fn order(rows: &[FuncStats], sort: Sort) -> Vec<FuncId> {
    let mut sorted = rows.to_vec();
    sorted.sort_by(|a, b| {
        let ran = (b.count > 0).cmp(&(a.count > 0));
        let by = match sort.key {
            SortKey::Name => FUNCS[usize::from(a.func)]
                .name
                .cmp(FUNCS[usize::from(b.func)].name),
            SortKey::Count => a.count.cmp(&b.count),
            SortKey::Total => a.total.total_cmp(&b.total),
            SortKey::SelfTime => a.self_time.total_cmp(&b.self_time),
            SortKey::Mean => a.mean().total_cmp(&b.mean()),
            SortKey::Max => a.max.total_cmp(&b.max),
        };
        let by = if sort.descending { by.reverse() } else { by };
        ran.then(by).then(a.func.cmp(&b.func))
    });
    sorted.into_iter().map(|row| row.func).collect()
}

/// The capture's summary, as the status bar shows it.
pub struct Summary {
    pub frames: usize,
    pub duration: Micros,
    pub mean: Micros,
    pub p99: Micros,
    pub slow: usize,
    pub spans: usize,
}

pub fn summary(capture: &Capture) -> Summary {
    let mut times: Vec<Micros> = capture.frames.iter().map(|f| f.time()).collect();
    times.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    let n = times.len().max(1);
    let p99 = times[((n as f64 * 0.99).ceil() as usize).clamp(1, n) - 1];
    Summary {
        frames: capture.frames.len(),
        duration: capture.duration,
        mean: times.iter().sum::<f64>() / n as f64,
        p99,
        slow: times.iter().filter(|t| **t > BUDGET_60).count(),
        spans: capture.spans.len(),
    }
}
