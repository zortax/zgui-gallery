use core::time::Duration;

use zgui::prelude::*;

use super::format;
use super::usage::{Phase, Usage};

/// How often the simulated scan reports, and how many steps a whole scan takes.
const STEP: Duration = Duration::from_millis(40);
const STEPS: usize = 80;

impl Usage {
    /// Starts scanning a volume from the top. What was deleted there stays deleted.
    pub fn scan(self, volume: usize) {
        self.scan_clock.set_value(None);
        self.volume.set(volume);
        self.scanned.set(0);
        self.ticks.set(0);
        self.folder.set(0);
        self.history.set(Vec::new());
        self.hovered.set(None);
        self.collected.set(Vec::new());
        self.zoom.set(None);
        self.jump();
        self.phase.set(Phase::Scanning);
        // The scan reports every 40 ms. That is periodic behaviour, not animation: the timer
        // only adds what was found, and the map eases into each new layout on frames of its
        // own. Dropping the handle stops the scan.
        let clock = self
            .timers
            .get_value()
            .map(|timers| timers.set_interval(STEP, move || self.step()));
        self.scan_clock.set_value(clock);
    }

    pub fn rescan(self) {
        self.scan(self.volume.get_untracked());
    }

    /// One report of the scan: the next run of entries, depth first, as a disk is walked.
    fn step(self) {
        let len = self.tree_untracked().len();
        let ticks = self.ticks.get_untracked() + 1;
        // Folders full of small files go slower than a few large ones; a little unevenness
        // makes the counters read like a real walk.
        let wobble = [1.0, 0.6, 1.3, 0.8, 1.1, 1.4, 0.7][ticks as usize % 7];
        let step = ((len as f64 / STEPS as f64) * wobble).ceil() as usize;
        let reached = (self.scanned.get_untracked() + step).min(len);
        self.ticks.set(ticks);
        self.scanned.set(reached);
        if reached >= len {
            self.finish_scan();
        }
    }

    /// Stops the scan where it is; what was found so far stays on the map.
    pub fn stop_scan(self) {
        if self.phase.get_untracked() == Phase::Scanning {
            self.finish_scan();
        }
    }

    /// Whether the last scan was stopped before it reached the end. Tracks the scan.
    pub fn stopped(self) -> bool {
        self.phase.get() == Phase::Ready && self.scanned.get() < self.tree().len()
    }

    fn finish_scan(self) {
        self.scan_clock.set_value(None);
        self.phase.set(Phase::Ready);
    }

    /// Back to the list of volumes. The map stays as it is underneath.
    pub fn choose(self) {
        self.stop_scan();
        self.hovered.set(None);
        self.phase.set(Phase::Choose);
    }

    /// The path the scan has reached, for the status line.
    pub fn scanning_path(self) -> String {
        let tree = self.tree();
        let at = self.scanned.get().saturating_sub(1);
        tree.path(at as u32)
    }

    /// How long the scan has taken, as `2.8 s`.
    pub fn scan_time(self) -> String {
        let seconds = self.ticks.get() as f64 * STEP.as_secs_f64();
        format!("{seconds:.1} s")
    }

    /// "412,385 files · 528.6 GB" for everything counted so far.
    pub fn counted(self) -> String {
        self.sizes.with(|s| {
            format!(
                "{} files · {}",
                format::count(u64::from(s.files(0))),
                format::bytes(s.bytes(0))
            )
        })
    }
}
