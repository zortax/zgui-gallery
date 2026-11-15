//! The loaded capture: every span and frame, and the queries the views ask of them.

use std::sync::LazyLock;

use super::data::{FUNCS, FuncId, Stage, THREADS};
use super::generate;

/// Times are microseconds from the start of the capture.
pub type Micros = f64;

/// One timed region of one thread.
#[derive(Clone, Copy, Debug)]
pub struct Span {
    pub start: Micros,
    pub end: Micros,
    pub func: FuncId,
    pub thread: u8,
    pub depth: u8,
    /// The frame the span belongs to: the one it ran in, or for the render thread the one it drew.
    pub frame: u16,
    pub parent: Option<u32>,
    /// The span's time minus the time of its children.
    pub self_time: Micros,
}

impl Span {
    pub fn duration(&self) -> Micros {
        self.end - self.start
    }
}

/// One frame of the main thread, from its frame mark to the next.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub start: Micros,
    pub end: Micros,
    /// The function that took the most time of its own on the main thread.
    pub heaviest: FuncId,
}

impl Frame {
    pub fn time(&self) -> Micros {
        self.end - self.start
    }
}

pub struct Capture {
    pub spans: Vec<Span>,
    pub frames: Vec<Frame>,
    /// Span ids per thread and depth, in time order. Spans of one lane never overlap, so a lane is
    /// sorted by start and by end at once, which is what makes every query a binary search.
    pub lanes: Vec<Vec<Vec<u32>>>,
    /// The same lanes split by stage, so the canvas of one stage visits only its own spans.
    pub staged: Vec<Vec<Vec<Vec<u32>>>>,
    /// Each span's children, in time order.
    pub children: Vec<Vec<u32>>,
    pub duration: Micros,
}

/// The capture, generated once on first use.
pub fn capture() -> &'static Capture {
    static CAPTURE: LazyLock<Capture> = LazyLock::new(generate::generate);
    &CAPTURE
}

impl Capture {
    /// Indexes recorded spans and frames into lanes and child lists.
    pub fn new(spans: Vec<Span>, frames: Vec<Frame>) -> Self {
        let mut lanes: Vec<Vec<Vec<u32>>> = THREADS
            .iter()
            .map(|thread| vec![Vec::new(); thread.depth])
            .collect();
        let mut children = vec![Vec::new(); spans.len()];
        for (id, span) in spans.iter().enumerate() {
            lanes[usize::from(span.thread)][usize::from(span.depth)].push(id as u32);
            if let Some(parent) = span.parent {
                children[parent as usize].push(id as u32);
            }
        }
        for lane in lanes.iter_mut().flatten() {
            lane.sort_by(|a, b| {
                spans[*a as usize]
                    .start
                    .total_cmp(&spans[*b as usize].start)
            });
        }
        let staged = Stage::ALL
            .iter()
            .map(|stage| {
                lanes
                    .iter()
                    .map(|thread| {
                        thread
                            .iter()
                            .map(|lane| {
                                lane.iter()
                                    .copied()
                                    .filter(|id| {
                                        let func = spans[*id as usize].func;
                                        FUNCS[usize::from(func)].stage == *stage
                                    })
                                    .collect()
                            })
                            .collect()
                    })
                    .collect()
            })
            .collect();
        let duration = frames.last().map_or(0.0, |f| f.end);
        Self {
            spans,
            frames,
            lanes,
            staged,
            children,
            duration,
        }
    }

    pub fn span(&self, id: u32) -> &Span {
        &self.spans[id as usize]
    }

    /// The spans of one lane that overlap `from..to`.
    pub fn visible(&self, thread: usize, depth: usize, from: Micros, to: Micros) -> &[u32] {
        self.overlapping(&self.lanes[thread][depth], from, to)
    }

    /// The spans of one stage in one lane that overlap `from..to`.
    pub fn visible_of(
        &self,
        stage: Stage,
        (thread, depth): (usize, usize),
        from: Micros,
        to: Micros,
    ) -> &[u32] {
        self.overlapping(&self.staged[stage as usize][thread][depth], from, to)
    }

    fn overlapping<'a>(&self, lane: &'a [u32], from: Micros, to: Micros) -> &'a [u32] {
        let first = lane.partition_point(|&id| self.span(id).end <= from);
        let last = lane.partition_point(|&id| self.span(id).start < to);
        &lane[first..last.max(first)]
    }

    /// The span of a lane under time `at`, or the nearest one within `slack` of it, so that a
    /// span narrower than a pixel can still be pointed at.
    pub fn hit(&self, thread: usize, depth: usize, at: Micros, slack: Micros) -> Option<u32> {
        self.visible(thread, depth, at - slack, at + slack)
            .iter()
            .copied()
            .min_by(|a, b| distance(self.span(*a), at).total_cmp(&distance(self.span(*b), at)))
    }

    /// The frame that time `at` falls in.
    pub fn frame_at(&self, at: Micros) -> usize {
        self.frames
            .partition_point(|f| f.end <= at)
            .min(self.frames.len() - 1)
    }

    /// The span and every span it is nested in, outermost first.
    pub fn stack(&self, id: u32) -> Vec<u32> {
        let mut stack = vec![id];
        while let Some(parent) = self.span(*stack.last().unwrap_or(&id)).parent {
            stack.push(parent);
        }
        stack.reverse();
        stack
    }
}

fn distance(span: &Span, at: Micros) -> f64 {
    if at < span.start {
        span.start - at
    } else if at > span.end {
        at - span.end
    } else {
        0.0
    }
}
