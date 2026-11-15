use core::time::Duration;

use zgui::prelude::*;

use super::repo::{Op, Repo, Tone};

/// How often a running operation reports progress. Progress is periodic state, not animation:
/// the status bar's track glides between reports with a CSS transition.
const TICK_MS: u64 = 60;

/// Running one operation at a time, with the status bar following along.
impl Repo {
    /// Whether an operation is running, untracked.
    pub fn busy_now(self) -> bool {
        self.op.get_untracked().is_some()
    }

    /// Runs `op` for about `ms` milliseconds. `phase` says what is happening at each point of
    /// the way; `done` does the work at the end and says how it went.
    pub(super) fn run(
        self,
        op: Op,
        ms: u64,
        phase: impl Fn(f32) -> String + 'static,
        done: impl FnOnce(Repo) -> Result<String, String> + 'static,
    ) {
        let Some(timers) = self.timers.get_value() else {
            return;
        };
        if self.busy_now() {
            return;
        }
        self.op.set(Some(op));
        self.tone.set(Tone::Quiet);
        self.progress.set(0.0);
        self.phase.set(phase(0.0));

        let mut elapsed = 0;
        let mut done = Some(done);
        // Dropping the handle stops the interval, so the last tick takes it out of its slot.
        self.ticker.set_value(Some(timers.set_interval(
            Duration::from_millis(TICK_MS),
            move || {
                elapsed += TICK_MS;
                let p = (elapsed as f32 / ms as f32).min(1.0);
                self.progress.set(p);
                if p < 1.0 {
                    self.phase.set(phase(p));
                    return;
                }
                let outcome = done.take().map(|done| done(self));
                self.op.set(None);
                match outcome {
                    Some(Ok(message)) => {
                        self.tone.set(Tone::Done);
                        self.phase.set(message);
                    }
                    Some(Err(message)) => {
                        self.tone.set(Tone::Failed);
                        self.announce(&message, true);
                        self.phase.set(message);
                    }
                    None => {}
                }
                self.ticker.set_value(None);
            },
        )));
    }

    /// The time of the next commit this client writes.
    pub(super) fn next_minute(self) -> i64 {
        self.clock.update_value(|now| *now += 3);
        self.clock.get_value()
    }
}
