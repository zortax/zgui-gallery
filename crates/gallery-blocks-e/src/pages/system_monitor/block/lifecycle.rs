use zgui::prelude::*;

use super::data::PROCESSES;
use super::monitor::Monitor;
use super::ordering::children;
use super::readings::index_of;

/// Stopping, continuing and ending processes.
impl Monitor {
    pub fn is_stopped(self, pid: u32) -> bool {
        self.stopped.with(|s| s.contains(&pid))
    }

    /// Stops a running process, or lets a stopped one continue.
    pub fn toggle_stopped(self, pid: u32) {
        self.stopped
            .update(|s| match s.iter().position(|p| *p == pid) {
                Some(i) => {
                    s.remove(i);
                }
                None => s.push(pid),
            });
    }

    /// Opens the dialog that asks before ending a process.
    pub fn ask_end(self, pid: u32) {
        self.ending.set(Some(pid));
        self.confirming.set(true);
    }

    /// Ends the process the dialog asked about, with everything it started that still runs.
    /// Returns its name and how many processes ended with it.
    pub fn end(self) -> Option<(&'static str, usize)> {
        let pid = self.ending.get_untracked()?;
        let index = index_of(pid)?;
        let ended = self.ended.get_untracked();
        let mut gone = vec![index];
        let mut at = 0;
        while at < gone.len() {
            gone.extend(
                children(gone[at])
                    .into_iter()
                    .filter(|&c| !ended.contains(&PROCESSES[c].pid)),
            );
            at += 1;
        }
        let pids: Vec<u32> = gone.iter().map(|&i| PROCESSES[i].pid).collect();
        self.ended.update(|e| e.extend(pids.iter().copied()));
        self.stopped.update(|s| s.retain(|p| !pids.contains(p)));
        if self
            .selected
            .get_untracked()
            .is_some_and(|s| pids.contains(&s))
        {
            self.selected.set(None);
        }
        self.arrange();
        Some((PROCESSES[index].name, pids.len() - 1))
    }
}

/// How many processes descend from `index` and are still running.
pub fn descendants(index: usize, ended: &[u32]) -> usize {
    children(index)
        .into_iter()
        .filter(|&c| !ended.contains(&PROCESSES[c].pid))
        .map(|c| 1 + descendants(c, ended))
        .sum()
}
