use core::time::Duration;

use zgui::prelude::*;
use zgui::view::time::IntervalHandle;

use super::data::{CONFLICTS, COPY_AVERAGE, COPY_NAMES, COPY_START, COPY_TO, COPY_TOTAL};
use super::dialogs::Dialogs;
use super::format::{thousands, time_left};

/// How often the copy reports its progress.
const TICK: Duration = Duration::from_millis(250);

/// What to do with a file the destination already has.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Resolution {
    Replace,
    Skip,
    KeepBoth,
}

/// A backup of the Pictures folder to the USB drive, in progress. A timer moves it on; it
/// stops for a pause and for every file the destination already has, until the user says
/// what to do with it.
#[derive(Copy, Clone)]
pub struct Backup {
    /// Files copied, with the fraction of the one under way.
    pub done: RwSignal<f64, LocalStorage>,
    /// Megabytes a second, over the last moment.
    pub rate: RwSignal<f64, LocalStorage>,
    pub paused: RwSignal<bool, LocalStorage>,
    /// The file the destination already has, by index into `CONFLICTS`, while it waits.
    pub conflict: RwSignal<Option<usize>, LocalStorage>,
    /// Whether the next answer is the answer for every file after it.
    pub apply_all: RwSignal<bool, LocalStorage>,
    /// The answer given for every file, once there is one.
    remembered: StoredValue<Option<Resolution>, LocalStorage>,
    /// The next conflict the copy will reach.
    next_conflict: StoredValue<usize, LocalStorage>,
    pub(super) skipped: RwSignal<u64, LocalStorage>,
    ticks: RwSignal<u64, LocalStorage>,
    ticker: StoredValue<Option<IntervalHandle>, LocalStorage>,
}

impl Backup {
    pub fn new() -> Self {
        Self {
            done: RwSignal::new_local(COPY_START as f64),
            rate: RwSignal::new_local(18.4),
            paused: RwSignal::new_local(false),
            conflict: RwSignal::new_local(None),
            apply_all: RwSignal::new_local(false),
            remembered: StoredValue::new_local(None),
            next_conflict: StoredValue::new_local(0),
            skipped: RwSignal::new_local(0),
            ticks: RwSignal::new_local(0),
            ticker: StoredValue::new_local(None),
        }
    }

    /// Starts the backup from where the dialog picks it up, and the timer that moves it.
    pub fn start(self, dialogs: Dialogs) {
        self.done.set(COPY_START as f64);
        self.rate.set(18.4);
        self.paused.set(false);
        self.conflict.set(None);
        self.apply_all.set(false);
        self.remembered.set_value(None);
        self.next_conflict.set_value(0);
        self.skipped.set(0);
        self.ticks.set(0);
        let handle = dialogs.timers.with_value(|timers| {
            timers
                .as_ref()
                .map(|timers| timers.set_interval(TICK, move || self.tick(dialogs)))
        });
        self.ticker.set_value(handle);
    }

    pub fn stop(self) {
        self.ticker.set_value(None);
    }

    fn tick(self, dialogs: Dialogs) {
        if self.paused.get_untracked() || self.conflict.get_untracked().is_some() {
            return;
        }
        let ticks = self.ticks.get_untracked() + 1;
        self.ticks.set(ticks);
        // The rate wanders a little, as a real one does.
        let rate = 18.4 + (ticks as f64 * 0.7).sin() * 0.9 + (ticks as f64 * 0.23).cos() * 0.4;
        self.rate.set(rate);
        let mut done = self.done.get_untracked() + rate * 1e6 * TICK.as_secs_f64() / COPY_AVERAGE;
        if let Some(&(at, ..)) = CONFLICTS.get(self.next_conflict.get_value())
            && done >= at as f64
        {
            done = at as f64;
            let index = self.next_conflict.get_value();
            self.next_conflict.set_value(index + 1);
            match self.remembered.get_value() {
                Some(answer) => self.count(answer),
                None => self.conflict.set(Some(index)),
            }
        }
        if done >= COPY_TOTAL as f64 {
            let copied = thousands(COPY_TOTAL - self.skipped.get_untracked());
            dialogs.finish(format!("Backed up {copied} files to {COPY_TO}"));
            return;
        }
        self.done.set(done);
    }

    fn count(self, answer: Resolution) {
        if answer == Resolution::Skip {
            self.skipped.update(|n| *n += 1);
        }
    }

    /// An answer to the file that waits; with Apply to All, to every one after it too.
    pub fn resolve(self, answer: Resolution) {
        if self.apply_all.get_untracked() {
            self.remembered.set_value(Some(answer));
        }
        self.count(answer);
        self.conflict.set(None);
    }

    pub fn toggle_pause(self) {
        self.paused.update(|paused| *paused = !*paused);
    }

    pub fn files_done(self) -> u64 {
        self.done.get().floor() as u64
    }

    /// The file being copied: one of the names, a different one at every step.
    pub fn current_name(self) -> &'static str {
        COPY_NAMES[(self.files_done() as usize) % COPY_NAMES.len()]
    }

    /// The time left at the last rate. While the copy is paused the rate's slot says so, and
    /// this keeps the estimate it had.
    pub fn left(self) -> String {
        let files = COPY_TOTAL as f64 - self.done.get();
        time_left(files * COPY_AVERAGE / (self.rate.get() * 1e6))
    }

    pub fn cancelled_message(self) -> String {
        let done = thousands(self.files_done());
        format!(
            "Backup cancelled after {done} of {} files",
            thousands(COPY_TOTAL)
        )
    }
}
