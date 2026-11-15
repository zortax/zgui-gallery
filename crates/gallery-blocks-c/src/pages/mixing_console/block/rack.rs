//! The insert chain of each channel: adding, bypassing, reordering and removing plug-ins.

use zgui::prelude::*;

use super::data::SLOTS;
use super::mixer::Mixer;
use super::plugin::{Insert, Plugin};

impl Mixer {
    pub fn inserts(self, channel: usize) -> Vec<Insert> {
        self.channels[channel].inserts.get()
    }

    pub fn rack_full(self, channel: usize) -> bool {
        self.channels[channel].inserts.with(Vec::len) >= SLOTS
    }

    /// Where an insert sits in its chain, from the top.
    pub fn slot_of(self, channel: usize, id: u32) -> Option<usize> {
        self.channels[channel]
            .inserts
            .with(|inserts| inserts.iter().position(|insert| insert.id == id))
    }

    /// Puts a plug-in in the first free slot, if there is one.
    pub fn add_insert(self, channel: usize, plugin: Plugin) {
        if self.channels[channel].inserts.with_untracked(Vec::len) >= SLOTS {
            return;
        }
        let id = self.next_id.get_value() + 1;
        self.next_id.set_value(id);
        self.channels[channel].inserts.update(|inserts| {
            inserts.push(Insert {
                id,
                plugin,
                bypassed: false,
            });
        });
    }

    pub fn toggle_bypass(self, channel: usize, id: u32) {
        self.channels[channel].inserts.update(|inserts| {
            if let Some(insert) = inserts.iter_mut().find(|insert| insert.id == id) {
                insert.bypassed = !insert.bypassed;
            }
        });
    }

    /// Moves an insert `by` slots up (negative) or down the chain.
    pub fn move_insert(self, channel: usize, id: u32, by: isize) {
        self.channels[channel].inserts.update(|inserts| {
            let Some(from) = inserts.iter().position(|insert| insert.id == id) else {
                return;
            };
            let to = from.saturating_add_signed(by).min(inserts.len() - 1);
            if to != from {
                let insert = inserts.remove(from);
                inserts.insert(to, insert);
            }
        });
    }

    pub fn remove_insert(self, channel: usize, id: u32) {
        self.channels[channel]
            .inserts
            .update(|inserts| inserts.retain(|insert| insert.id != id));
    }

    /// The plug-ins switched on across the desk, which is what the processor is busy with.
    pub fn active_load(self) -> f64 {
        self.channels
            .iter()
            .map(|ch| {
                ch.inserts.with_untracked(|inserts| {
                    inserts
                        .iter()
                        .filter(|insert| !insert.bypassed)
                        .map(|insert| insert.plugin.load())
                        .sum::<f64>()
                })
            })
            .sum()
    }
}
