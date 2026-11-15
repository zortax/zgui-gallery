use zgui::prelude::*;

use super::console::Console;

/// How often the journal is read for new lines, in microseconds.
pub const TICK_US: u64 = 250_000;
/// How many ticks the rate is averaged over: two seconds.
const WINDOW: usize = 8;

/// New lines arriving from the journal.
impl Console {
    /// Reads whatever arrived since the last tick. While the stream is paused the lines wait
    /// in a buffer, so pausing loses nothing.
    pub fn tick(self) {
        let from = self.clock.get_value();
        let arrived = self
            .generator
            .try_update_value(|g| g.tick(from, TICK_US))
            .unwrap_or_default();
        self.clock.set_value(from + TICK_US);

        let ticks = self
            .recent
            .try_update_value(|recent| {
                recent.push_back(arrived.len());
                if recent.len() > WINDOW {
                    recent.pop_front();
                }
                recent.len()
            })
            .unwrap_or_default();
        // The rate is written once a second rather than every tick, so it reads as a number
        // rather than a flicker.
        if ticks >= 4 && (from / TICK_US).is_multiple_of(4) {
            let sum: usize = self.recent.with_value(|recent| recent.iter().sum());
            self.rate
                .set(sum as f32 / (ticks as f32 * TICK_US as f32 / 1e6));
        }

        if self.streaming.get_untracked() {
            self.ingest(arrived);
        } else if !arrived.is_empty() {
            let waiting = self
                .pending
                .try_update_value(|pending| {
                    pending.extend(arrived);
                    pending.len()
                })
                .unwrap_or_default();
            self.buffered.set(waiting);
        }
    }

    /// Pauses the stream, or resumes it and lets in everything that waited.
    pub fn toggle_stream(self) {
        if self.streaming.get_untracked() {
            self.streaming.set(false);
            return;
        }
        let waiting = self
            .pending
            .try_update_value(std::mem::take)
            .unwrap_or_default();
        self.streaming.set(true);
        self.buffered.set(0);
        self.ingest(waiting);
    }
}
