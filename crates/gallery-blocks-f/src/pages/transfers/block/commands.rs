use std::rc::Rc;

use super::data::State;
use super::spec::Spec;
use super::swarm::Swarm;
use super::transfer::{FilePriority, Priority, Transfer};

/// What the user can do to transfers. Each command leaves the queue scheduled.
impl Swarm {
    pub fn pause(&mut self, id: u32) {
        if let Some(t) = self.get_mut(id).filter(|t| t.state.running()) {
            t.state = State::Paused;
            t.forced = false;
            t.check = 0.0;
            t.peers.clear();
        }
        self.schedule();
    }

    /// Starts a paused, failed or finished transfer again. A finished torrent seeds; anything
    /// else joins the queue and starts when its turn comes.
    pub fn resume(&mut self, id: u32) {
        let Some(t) = self.transfers.iter_mut().find(|t| t.spec.id == id) else {
            return;
        };
        if !matches!(t.state, State::Paused | State::Error | State::Completed) {
            return;
        }
        t.error = None;
        if !t.complete() {
            t.state = State::Queued;
        } else if !t.spec.http() {
            t.state = State::Seeding;
            t.connect(&mut self.rng);
        }
        self.schedule();
    }

    /// Runs a transfer now, whatever the queue says, or puts it back under the queue.
    pub fn set_forced(&mut self, id: u32, forced: bool) {
        let Some(t) = self
            .transfers
            .iter_mut()
            .find(|t| t.spec.id == id && !(t.spec.http() && t.complete()))
        else {
            return;
        };
        t.forced = forced;
        t.error = None;
        if forced {
            t.state = if t.complete() {
                State::Seeding
            } else {
                State::Downloading
            };
            t.connect(&mut self.rng);
        } else if t.state == State::Downloading {
            t.state = State::Queued;
        }
        self.schedule();
    }

    /// Moves a transfer `by` places up (negative) or down the queue.
    pub fn shift(&mut self, id: u32, by: isize) {
        let Some(at) = self.queue.iter().position(|q| *q == id) else {
            return;
        };
        let to = at
            .saturating_add_signed(by)
            .min(self.queue.len().saturating_sub(1));
        let moved = self.queue.remove(at);
        self.queue.insert(to, moved);
        self.schedule();
    }

    pub fn set_priority(&mut self, id: u32, priority: Priority) {
        if let Some(t) = self.get_mut(id) {
            t.priority = priority;
        }
    }

    /// Sets whether one file is downloaded. A finished transfer that wants a file again goes
    /// back into the queue.
    pub fn set_file(&mut self, id: u32, file: usize, priority: FilePriority) {
        let Some(t) = self.get_mut(id) else {
            return;
        };
        let was_complete = t.complete();
        t.files[file] = priority;
        let mut wanted = vec![false; t.pieces.state.len()];
        for (spec, p) in t.spec.files.iter().zip(&t.files) {
            if *p != FilePriority::Skip {
                wanted[spec.first..=spec.last].fill(true);
            }
        }
        t.pieces.set_wanted(wanted);
        if was_complete && !t.complete() && matches!(t.state, State::Seeding | State::Completed) {
            t.state = State::Queued;
            t.peers.clear();
            self.queue.push(id);
        }
        self.schedule();
    }

    /// Takes a transfer off the list, and its files off the disk when `delete` is set.
    pub fn remove(&mut self, id: u32, delete: bool) {
        let Some(t) = self.get_mut(id) else {
            return;
        };
        t.removed = true;
        t.down = 0.0;
        t.up = 0.0;
        t.peers.clear();
        let freed = t.done_bytes();
        if delete {
            self.free += freed;
        }
        self.queue.retain(|q| *q != id);
        self.schedule();
    }

    /// Adds a new transfer at the end of the queue, started or paused, and returns its ID.
    pub fn add(&mut self, mut spec: Spec, start: bool) -> u32 {
        let id = self.transfers.iter().map(|t| t.spec.id).max().unwrap_or(0) + 1;
        spec.id = id;
        let reach = if spec.http() { 0 } else { 12 };
        let state = if start { State::Queued } else { State::Paused };
        let transfer = Transfer::new(Rc::new(spec), state, reach, &mut self.rng);
        self.transfers.push(transfer);
        self.queue.push(id);
        self.schedule();
        id
    }
}
