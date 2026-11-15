//! The preview's animation: a `request_frame` loop that runs while the preview plays and
//! stops asking for frames when it is paused.

use zgui::prelude::*;
use zgui::vocab::Timestamp;

use super::studio::Studio;

impl Studio {
    pub fn toggle_play(self) {
        if self.play.playing.get_untracked() {
            self.play.playing.set(false);
            // Dropping the pending callback is what stops the loop.
            self.play.handle.set_value(None);
        } else {
            Studio::put(self.play.at, self.frame.get_untracked());
            self.play.elapsed.set_value(0.0);
            self.play.playing.set(true);
            self.next_tick(None);
        }
    }

    pub fn set_fps(self, fps: f64) {
        Studio::put(self.play.fps, fps.round().clamp(1.0, 30.0));
    }

    fn next_tick(self, last: Option<Timestamp>) {
        let Some(timers) = self.timers.with_value(Clone::clone) else {
            return;
        };
        let handle = timers.request_frame(move |now| {
            if !self.play.playing.get_untracked() {
                return;
            }
            // A slow frame is one larger step, not a slower animation.
            let dt = last.map_or(0.0, |last| {
                now.saturating_since(last).as_secs_f64().min(0.25)
            });
            self.advance(dt);
            self.next_tick(Some(now));
        });
        self.play.handle.set_value(Some(handle));
    }

    /// Moves the preview on by as many frames as `dt` seconds hold at the set speed. The shown
    /// frame is written only when it changes, so most ticks wake nothing.
    fn advance(self, dt: f64) {
        let period = 1.0 / self.play.fps.get_untracked().max(1.0);
        let mut elapsed = self.play.elapsed.get_value() + dt;
        let count = self.frames.with_untracked(Vec::len).max(1);
        let mut at = self.play.at.get_untracked() % count;
        while elapsed >= period {
            elapsed -= period;
            at = (at + 1) % count;
        }
        self.play.elapsed.set_value(elapsed);
        Studio::put(self.play.at, at);
    }
}
