//! Choosing what to look at: spans, functions, frames, slow frames and find matches.

use zgui::prelude::*;

use super::capture::capture;
use super::data::{BUDGET_60, FuncId};
use super::geometry::{Window, lane_at};
use super::session::{Hover, Session};
use super::stats::Frames;

/// How close, in pixels, the pointer has to be to a span narrower than a pixel to point at it.
const SLACK_PX: f64 = 2.0;

impl Session {
    /// The span at `x, y` pixels inside the tracks.
    pub fn span_at(self, x: f64, y: f64) -> Option<u32> {
        let (thread, depth) = lane_at(y)?;
        let (view, width) = (self.view.get_untracked(), self.width.get_untracked());
        let slack = SLACK_PX / width.max(1.0) * view.len();
        capture().hit(thread, depth, view.t(x, width), slack)
    }

    pub fn hover_at(self, x: f64, y: f64) {
        let hover = self.span_at(x, y).map(|span| Hover { span, x, y });
        if self.hover.get_untracked() != hover {
            self.hover.set(hover);
        }
    }

    pub fn unhover(self) {
        if self.hover.get_untracked().is_some() {
            self.hover.set(None);
        }
    }

    /// Selects a span, and outlines every span of its function.
    pub fn select(self, span: Option<u32>) {
        self.selected.set(span);
        self.focus.set(span.map(|id| capture().span(id).func));
    }

    /// Outlines a function's spans, or stops outlining them when it already is.
    pub fn toggle_focus(self, func: FuncId) {
        let next = (self.focus.get_untracked() != Some(func)).then_some(func);
        self.focus.set(next);
    }

    /// Glides to a span, so that it fills the middle third of the timeline.
    pub fn zoom_to_span(self, id: u32) {
        let span = capture().span(id);
        self.show(span.start, span.end, 1.0);
    }

    /// Picks a range of frames: the bottom panel covers them and the timeline glides to them.
    pub fn pick(self, frames: Frames) {
        let (first, last) = (frames.0.min(frames.1), frames.0.max(frames.1));
        let all = capture().frames.len() - 1;
        self.frames
            .set(((first, last) != (0, all)).then_some((first, last)));
        let (from, to) = (capture().frames[first].start, capture().frames[last].end);
        self.show(from, to, 0.04);
    }

    pub fn clear_pick(self) {
        self.frames.set(None);
    }

    /// The next slow frame after the picked frame or the middle of the view, or the one before
    /// it. Read in a reactive scope, it tracks the pick and the view.
    pub fn slow_frame(self, forward: bool) -> Option<usize> {
        let frames = &capture().frames;
        let here = match self.frames.get() {
            Some((first, _)) => first,
            None => {
                let view = self.view.get();
                capture().frame_at((view.start + view.end) / 2.0)
            }
        };
        let slow = |i: &usize| frames[*i].time() > BUDGET_60;
        if forward {
            (here + 1..frames.len()).find(slow)
        } else {
            (0..here).rev().find(slow)
        }
    }

    /// Picks the next slow frame, or the one before.
    pub fn step_slow(self, forward: bool) {
        if let Some(frame) = self.slow_frame(forward) {
            self.pick((frame, frame));
        }
    }

    /// Selects the next span of a matching function after the selected one, or before it, and
    /// glides to it at the current zoom.
    pub fn find(self, forward: bool) {
        let Some(hit) = self.matches.get_untracked() else {
            return;
        };
        let capture = capture();
        let view = self.view.get_untracked();
        let from = self
            .selected
            .get_untracked()
            .map_or((view.start + view.end) / 2.0, |id| capture.span(id).start);
        let candidates = capture
            .spans
            .iter()
            .enumerate()
            .filter(|(_, s)| hit[usize::from(s.func)]);
        let found = if forward {
            candidates
                .filter(|(_, s)| s.start > from)
                .min_by(|a, b| a.1.start.total_cmp(&b.1.start))
        } else {
            candidates
                .filter(|(_, s)| s.start < from)
                .max_by(|a, b| a.1.start.total_cmp(&b.1.start))
        };
        let Some((id, span)) = found else { return };
        self.select(Some(id as u32));
        let len = view.len().max(span.duration() * 3.0);
        let mid = (span.start + span.end) / 2.0;
        self.glide_to(Window {
            start: mid - len / 2.0,
            end: mid + len / 2.0,
        });
    }
}
