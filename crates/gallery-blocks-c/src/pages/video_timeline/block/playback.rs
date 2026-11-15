//! The transport: a `request_frame` loop moves the playhead while playing and stops asking for
//! frames when it stops. J, K and L shuttle as in every editor.

use zgui::prelude::*;
use zgui::vocab::Timestamp;

use super::clip::Clip;
use super::data::FPS;
use super::editor::Editor;

/// The fastest shuttle, in times real time.
const TOP_SPEED: f64 = 8.0;

impl Editor {
    pub fn playing(self) -> bool {
        self.rate.get() != 0.0
    }

    /// Space: plays at normal speed, or stops.
    pub fn toggle_play(self) {
        if self.rate.get_untracked() == 0.0 {
            self.play(1.0);
        } else {
            self.stop();
        }
    }

    /// L plays forwards and doubles the speed each press; J does the same backwards.
    pub fn shuttle(self, forward: bool) {
        let rate = self.rate.get_untracked();
        let next = match (forward, rate) {
            (true, r) if r > 0.0 => (r * 2.0).min(TOP_SPEED),
            (false, r) if r < 0.0 => (r * 2.0).max(-TOP_SPEED),
            (true, _) => 1.0,
            (false, _) => -1.0,
        };
        self.play(next);
    }

    pub fn play(self, rate: f64) {
        let at = self.playhead.get_untracked();
        // Playing on from the end starts again from the beginning.
        if rate > 0.0 && at >= self.duration.get_untracked() {
            self.playhead.set(0);
        }
        let was = self.rate.get_untracked();
        Editor::put(self.rate, rate);
        if was == 0.0 {
            self.carry.set_value(0.0);
            self.tick(None);
        }
    }

    pub fn stop(self) {
        Editor::put(self.rate, 0.0);
        // Dropping the pending callback is what stops the loop.
        self.frame.set_value(None);
    }

    fn tick(self, last: Option<Timestamp>) {
        let Some(timers) = self.timers.with_value(Clone::clone) else {
            return;
        };
        let handle = timers.request_frame(move |now| {
            let rate = self.rate.get_untracked();
            if rate == 0.0 {
                return;
            }
            // A slow frame is one larger step, not a slower clock.
            let dt = last.map_or(0.0, |last| {
                now.saturating_since(last).as_secs_f64().min(0.25)
            });
            let travel = self.carry.get_value() + dt * rate * FPS as f64;
            let whole = travel.trunc();
            self.carry.set_value(travel - whole);
            if whole != 0.0 {
                self.advance(whole as i64);
            }
            if self.rate.get_untracked() != 0.0 {
                self.tick(Some(now));
            }
        });
        self.frame.set_value(Some(handle));
    }

    /// Moves the playhead on by `frames`, stopping at either end of the timeline. The frames
    /// it passes are drawn, so they go in the render cache.
    fn advance(self, frames: i64) {
        let from = self.playhead.get_untracked();
        let end = self.duration.get_untracked();
        let to = (from + frames).clamp(0, end);
        for frame in from.min(to)..from.max(to) {
            self.cache_frame(frame);
        }
        self.playhead.set(to);
        self.follow();
        if to == end || to == 0 {
            self.stop();
        }
    }

    /// Puts the playhead on a frame, within the timeline.
    pub fn seek(self, frame: i64) {
        Editor::put(self.playhead, frame.clamp(0, self.duration.get_untracked()));
    }

    /// The arrow keys: a frame, or with Shift a second, either way. Stepping stops playback.
    pub fn step(self, frames: i64) {
        self.stop();
        self.seek(self.playhead.get_untracked() + frames);
        self.follow();
    }

    /// Up and down: the previous or the next cut on any track.
    pub fn seek_edit(self, forward: bool) {
        self.stop();
        let at = self.playhead.get_untracked();
        let cuts = self.clips.with_untracked(|clips| {
            clips
                .iter()
                .flat_map(|c: &Clip| [c.start, c.end()])
                .collect::<Vec<_>>()
        });
        let to = if forward {
            cuts.into_iter().filter(|f| *f > at).min()
        } else {
            cuts.into_iter().filter(|f| *f < at).max()
        };
        if let Some(to) = to {
            self.seek(to);
            self.follow();
        }
    }

    pub fn go_to_start(self) {
        self.stop();
        self.seek(0);
        self.scroll_to(0.0);
    }

    pub fn go_to_end(self) {
        self.stop();
        self.seek(self.duration.get_untracked());
        self.follow();
    }
}
