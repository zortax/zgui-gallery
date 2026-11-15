use zgui::prelude::*;
use zgui_ui::prelude::*;

use super::client::Client;
use super::data::State;
use super::transfer::{FilePriority, Priority, Transfer};

/// Starting, stopping, queueing and removing transfers, and what may be done to one now.
impl Client {
    /// Reads one transfer, tracked.
    pub fn with<R>(self, id: u32, read: impl FnOnce(&Transfer) -> R) -> Option<R> {
        self.swarm.with(|s| s.get(id).map(read))
    }

    /// Reads the selected transfer, tracked.
    pub fn with_selected<R>(self, read: impl FnOnce(&Transfer) -> R) -> Option<R> {
        let id = self.selected.get()?;
        self.with(id, read)
    }

    /// Whether the transfer is still in the list.
    pub fn listed(self, id: u32) -> bool {
        self.with(id, |t| !t.removed).unwrap_or(false)
    }

    pub fn can_pause(self, id: u32) -> bool {
        self.with(id, |t| t.state.running()).unwrap_or(false)
    }

    /// Whether Resume does anything: a finished plain download has nothing left to do.
    pub fn can_resume(self, id: u32) -> bool {
        self.with(id, |t| match t.state {
            State::Paused | State::Error => true,
            State::Completed => !t.spec.http(),
            _ => false,
        })
        .unwrap_or(false)
    }

    pub fn can_force(self, id: u32) -> bool {
        self.with(id, |t| !(t.spec.http() && t.complete()))
            .unwrap_or(false)
    }

    /// Whether the transfer can move `by` places in the queue.
    pub fn can_shift(self, id: u32, by: isize) -> bool {
        self.swarm.with(|s| {
            s.position(id).is_some_and(|at| {
                (at as isize + by) >= 1 && (at as isize + by) <= s.queue.len() as isize
            })
        })
    }

    pub fn pause(self, id: u32) {
        self.act(|s| s.pause(id));
    }

    pub fn resume(self, id: u32) {
        self.act(|s| s.resume(id));
    }

    /// The row's own button: pauses what runs, starts what does not.
    pub fn toggle(self, id: u32) {
        if self
            .swarm
            .with_untracked(|s| s.get(id).is_some_and(|t| t.state.running()))
        {
            self.pause(id);
        } else {
            self.resume(id);
        }
    }

    pub fn set_forced(self, id: u32, forced: bool) {
        self.act(|s| s.set_forced(id, forced));
    }

    pub fn shift(self, id: u32, by: isize) {
        self.act(|s| s.shift(id, by));
    }

    pub fn set_priority(self, id: u32, priority: Priority) {
        self.act(|s| s.set_priority(id, priority));
    }

    pub fn set_file(self, id: u32, file: usize, priority: FilePriority) {
        self.act(|s| s.set_file(id, file, priority));
    }

    /// Opens the dialog that asks before removing a transfer.
    pub fn ask_remove(self, id: u32) {
        self.removing.set(Some(id));
        self.delete_files.set(Checked::No);
        self.remove_open.set(true);
    }

    /// Removes the transfer the dialog asked about, moving the selection to the row after it.
    /// Returns its name and what was deleted with it, in bytes.
    pub fn remove(self) -> Option<(String, Option<f64>)> {
        let id = self.removing.get_untracked()?;
        let delete = self.delete_files.get_untracked() == Checked::Yes;
        let (name, bytes) = self
            .swarm
            .with_untracked(|s| s.get(id).map(|t| (t.spec.name.clone(), t.done_bytes())))?;
        if self.selected.get_untracked() == Some(id) {
            let rows = self.rows.get_untracked();
            let at = rows.iter().position(|r| *r == id);
            let next = at.and_then(|i| {
                rows.get(i + 1)
                    .or_else(|| i.checked_sub(1).and_then(|p| rows.get(p)))
            });
            self.selected.set(next.copied());
        }
        self.act(|s| s.remove(id, delete));
        Some((name, delete.then_some(bytes)))
    }
}
