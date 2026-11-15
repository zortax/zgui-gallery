use std::collections::VecDeque;

use zgui::prelude::*;

use super::data::PROCESSES;
use super::live::Live;
use super::monitor::Monitor;

/// What the views read from the monitor.
impl Monitor {
    /// One history of the latest reading, as a signal a graph can draw.
    pub fn history(
        self,
        pick: impl Fn(&Live) -> &VecDeque<f64> + 'static,
    ) -> Signal<Vec<f64>, LocalStorage> {
        Signal::derive_local(move || self.live.with(|live| pick(live).iter().copied().collect()))
    }

    /// Flips with every reading; the graphs restart their scroll on it.
    pub fn phase(self) -> Signal<bool, LocalStorage> {
        Signal::derive_local(move || self.live.with(|live| live.tick % 2 == 0))
    }

    /// The selected process, as an index into [`PROCESSES`].
    pub fn selected_index(self) -> Option<usize> {
        self.selected.get().and_then(index_of)
    }
}

/// Where a process sits in [`PROCESSES`].
pub fn index_of(pid: u32) -> Option<usize> {
    PROCESSES.iter().position(|p| p.pid == pid)
}
