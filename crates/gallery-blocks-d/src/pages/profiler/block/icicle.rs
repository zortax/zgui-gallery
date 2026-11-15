//! The aggregated flame graph: every call path of one thread merged, widest first, as an icicle
//! with the outermost calls on top.

use std::collections::HashMap;

use super::capture::{Capture, Micros};
use super::data::FuncId;
use super::stats::Frames;

/// One merged call path.
#[derive(Clone, PartialEq, Debug)]
pub struct Node {
    /// The path of function ids, as the key a keyed list needs.
    pub key: String,
    pub func: FuncId,
    pub depth: usize,
    /// Where the node starts and how wide it is, as shares of the thread's time.
    pub left: f64,
    pub width: f64,
    pub total: Micros,
    pub calls: usize,
}

/// The icicle of `thread` over `frames`, and the thread's time in them.
pub fn icicle(capture: &Capture, thread: usize, frames: Frames) -> (Vec<Node>, Micros) {
    let range = frames.0..=frames.1;
    let mut paths: HashMap<Vec<FuncId>, (Micros, usize)> = HashMap::new();
    for (id, span) in capture.spans.iter().enumerate() {
        if usize::from(span.thread) != thread || !range.contains(&usize::from(span.frame)) {
            continue;
        }
        let path = capture
            .stack(id as u32)
            .iter()
            .map(|id| capture.span(*id).func)
            .collect::<Vec<_>>();
        let entry = paths.entry(path).or_default();
        entry.0 += span.duration();
        entry.1 += 1;
    }
    let total: Micros = paths
        .iter()
        .filter(|(path, _)| path.len() == 1)
        .map(|(_, (time, _))| time)
        .sum();
    let mut nodes = Vec::with_capacity(paths.len());
    if total > 0.0 {
        place(&paths, &[], 0.0, total, &mut nodes);
    }
    (nodes, total)
}

/// Lays out the children of `prefix` from `left`, widest first.
fn place(
    paths: &HashMap<Vec<FuncId>, (Micros, usize)>,
    prefix: &[FuncId],
    mut left: f64,
    total: Micros,
    out: &mut Vec<Node>,
) {
    let mut children: Vec<(&Vec<FuncId>, &(Micros, usize))> = paths
        .iter()
        .filter(|(path, _)| path.len() == prefix.len() + 1 && path.starts_with(prefix))
        .collect();
    children.sort_by(|a, b| b.1.0.total_cmp(&a.1.0).then(a.0.cmp(b.0)));
    for (path, (time, calls)) in children {
        let width = time / total;
        out.push(Node {
            key: path
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("/"),
            func: *path.last().unwrap_or(&0),
            depth: prefix.len(),
            left,
            width,
            total: *time,
            calls: *calls,
        });
        place(paths, path, left, total, out);
        left += width;
    }
}
