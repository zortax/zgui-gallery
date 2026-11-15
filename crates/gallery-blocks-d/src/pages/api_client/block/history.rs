use std::rc::Rc;

use zgui::prelude::*;

use super::compose::outgoing;
use super::data::{EARLIER, NOW, booking_draft, time_of_day};
use super::request::Snapshot;
use super::response::Response;
use super::server::respond;
use super::workspace::Workspace;

/// One send: what went out, in which environment, and what came back.
#[derive(Clone, PartialEq, Debug)]
pub struct HistoryEntry {
    pub id: u32,
    pub at: String,
    pub request: u32,
    pub env: usize,
    pub url: String,
    pub snapshot: Rc<Snapshot>,
    pub response: Rc<Response>,
}

/// Every request sent in this session, oldest first.
#[derive(Clone, Copy)]
pub struct History {
    pub entries: RwSignal<Vec<HistoryEntry>, LocalStorage>,
    serial: StoredValue<u32, LocalStorage>,
}

impl History {
    pub fn new() -> Self {
        Self {
            entries: RwSignal::new_local(Vec::new()),
            serial: StoredValue::new_local(1),
        }
    }

    pub fn push(
        self,
        at: i64,
        request: u32,
        env: usize,
        url: &str,
        snapshot: Rc<Snapshot>,
        response: Rc<Response>,
    ) {
        let id = self.serial.get_value();
        self.serial.set_value(id + 1);
        self.entries.update(|e| {
            e.push(HistoryEntry {
                id,
                at: time_of_day(at),
                request,
                env,
                url: url.to_owned(),
                snapshot,
                response,
            });
        });
    }
}

impl Workspace {
    /// The sends of the last forty minutes, answered by the same server, so the history opens
    /// with something in it and the first tabs show their last responses.
    pub(super) fn seed_history(self) {
        for (id, env, ago) in EARLIER {
            let request = self.request(id);
            let mut snap = (*request.saved.get_untracked()).clone();
            if id == 10 {
                snap.body = booking_draft();
            }
            let at = NOW - ago;
            let out = outgoing(&snap, env, at);
            // Minutes apart, so each one found its connection closed.
            let server = self.server.get_value();
            server.forget_connections();
            let Ok(response) = respond(&server, &out) else {
                continue;
            };
            let response = Rc::new(response);
            if self.open.with_untracked(|o| o.contains(&id)) {
                request.response.set(Some(Rc::clone(&response)));
            }
            self.history
                .push(at, id, env, &out.url, Rc::new(snap), response);
        }
        self.server.get_value().forget_connections();
    }

    /// Puts a past send back: its request in its tab, as it was sent, with its response. A
    /// request of that tab still out is cancelled, so its answer cannot replace the restored one.
    pub fn restore(self, entry: &HistoryEntry) {
        self.cancel(entry.request);
        self.open_tab(entry.request);
        let request = self.request(entry.request);
        request.apply(&entry.snapshot);
        request.response.set(Some(Rc::clone(&entry.response)));
    }
}
