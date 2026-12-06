use std::rc::Rc;
use zgui::time::Instant;

use zgui::prelude::*;
use zgui_ui::prelude::*;

use super::data::{NOW, OPEN_AT_START, REQUESTS, booking_draft};
use super::env::Env;
use super::history::History;
use super::request::Request;
use super::sender::Sender;
use super::server::Server;
use super::tree::Tree;

/// The whole client: the environment, every request of the collection, the open tabs, the
/// tree, what is in flight and what came back. Every part is `Copy`, so every component gets
/// the same one, and the methods here, in `send.rs` and in `history.rs` are the only code
/// that acts across parts.
#[derive(Clone, Copy)]
pub struct Workspace {
    pub env: Env,
    requests: StoredValue<Rc<Vec<Request>>, LocalStorage>,
    /// The requests with a tab, in tab order, and the one showing.
    pub open: RwSignal<Vec<u32>, LocalStorage>,
    pub active: RwSignal<u32, LocalStorage>,
    pub tree: Tree,
    pub sender: Sender,
    pub history: History,
    pub server: StoredValue<Server, LocalStorage>,
    pub toasts: Option<ToastQueue>,
    born: StoredValue<Instant, LocalStorage>,
}

impl Workspace {
    pub fn new() -> Self {
        let env = Env::new();
        let requests: Vec<Request> = REQUESTS.iter().map(|def| Request::new(def, env)).collect();
        let ws = Self {
            env,
            requests: StoredValue::new_local(Rc::new(requests)),
            open: RwSignal::new_local(OPEN_AT_START.to_vec()),
            active: RwSignal::new_local(OPEN_AT_START[0]),
            tree: Tree::new(OPEN_AT_START[0]),
            sender: Sender::new(),
            history: History::new(),
            server: StoredValue::new_local(Server::default()),
            toasts: use_toaster(),
            born: StoredValue::new_local(Instant::now()),
        };
        // The booking tab holds an edit that was never saved.
        ws.request(10).set_body(&booking_draft());
        ws.seed_history();
        ws
    }

    pub fn request(self, id: u32) -> Request {
        self.requests
            .with_value(|all| all.iter().find(|r| r.id == id).copied())
            .unwrap_or_else(|| self.requests.with_value(|all| all[0]))
    }

    /// The request of the tab showing. Tracked.
    pub fn current(self) -> Request {
        self.request(self.active.get())
    }

    pub fn current_untracked(self) -> Request {
        self.request(self.active.get_untracked())
    }

    /// The wall clock, in seconds since the epoch, moving on from when the client opened.
    pub fn now(self) -> i64 {
        NOW + self.born.get_value().elapsed().as_secs() as i64
    }

    /// Shows request `id`, opening a tab for it after the active one if it has none.
    pub fn open_tab(self, id: u32) {
        if !self.open.with_untracked(|o| o.contains(&id)) {
            let after = self.active.get_untracked();
            self.open.update(|open| {
                let at = open
                    .iter()
                    .position(|t| *t == after)
                    .map_or(open.len(), |i| i + 1);
                open.insert(at, id);
            });
        }
        self.active.set(id);
        self.tree.reveal_request(id);
    }

    /// Closes the tab of `id`. The last tab stays; a request in flight is cancelled.
    pub fn close_tab(self, id: u32) {
        if self.open.with_untracked(Vec::len) < 2 {
            return;
        }
        self.cancel(id);
        let mut next = None;
        self.open.update(|open| {
            if let Some(at) = open.iter().position(|t| *t == id) {
                open.remove(at);
                next = open.get(at.min(open.len() - 1)).copied();
            }
        });
        if let Some(next) = next.filter(|_| self.active.get_untracked() == id) {
            self.active.set(next);
            self.tree.selected.set(super::tree::Node::Request(next));
        }
    }

    /// Saves the active request back into the collection.
    pub fn save(self) {
        let request = self.current_untracked();
        if !request.is_dirty() {
            return;
        }
        request.save();
        if let Some(toasts) = self.toasts {
            let folder = super::data::FOLDERS[request.def().folder];
            toasts.push(
                Toast::new(format!("Saved “{}”", request.name()))
                    .description(format!("Harbor API / {folder}"))
                    .kind(ToastKind::Success),
            );
        }
    }

    pub fn say_error(self, title: String, detail: String) {
        if let Some(toasts) = self.toasts {
            toasts.push(Toast::new(title).description(detail).kind(ToastKind::Error));
        }
    }
}
