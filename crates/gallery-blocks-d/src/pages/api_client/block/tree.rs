use std::collections::BTreeSet;

use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;

use super::data::{FOLDERS, REQUESTS};

/// The height of one collection row, in CSS pixels. Rows are placed at `index × TREE_ROW`.
pub const TREE_ROW: f32 = 28.0;

/// A node of the collection: a folder, or a request in one.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Node {
    Folder(usize),
    Request(u32),
}

/// The collection tree: which folders are open and which node is selected.
///
/// The rows shown are a memo over the open folders, so opening one recomputes one list and
/// each row reads its own position from it.
#[derive(Clone, Copy)]
pub struct Tree {
    pub open: RwSignal<BTreeSet<usize>, LocalStorage>,
    pub selected: RwSignal<Node, LocalStorage>,
    pub rows: Memo<Vec<Node>>,
    pub list: NodeRef,
    pub port: NodeRef,
}

impl Tree {
    pub fn new(selected: u32) -> Self {
        let folder = REQUESTS
            .iter()
            .find(|r| r.id == selected)
            .map_or(0, |r| r.folder);
        let open = RwSignal::new_local(BTreeSet::from([folder, 2]));
        let rows = Memo::new(move |_| open.with(shown));
        Self {
            open,
            selected: RwSignal::new_local(Node::Request(selected)),
            rows,
            list: NodeRef::new(),
            port: NodeRef::new(),
        }
    }

    /// Where `node` sits in the shown rows. Tracked.
    pub fn position(self, node: Node) -> Option<usize> {
        self.rows.with(|rows| rows.iter().position(|r| *r == node))
    }

    pub fn is_open(self, folder: usize) -> bool {
        self.open.with(|o| o.contains(&folder))
    }

    pub fn set_open(self, folder: usize, yes: bool) {
        self.open.update(|open| {
            if yes {
                open.insert(folder);
            } else {
                open.remove(&folder);
            }
        });
    }

    pub fn toggle(self, folder: usize) {
        let open = self.open.with_untracked(|o| o.contains(&folder));
        self.set_open(folder, !open);
    }

    /// Selects request `id` and opens its folder, as opening its tab does.
    pub fn reveal_request(self, id: u32) {
        if let Some(def) = REQUESTS.iter().find(|r| r.id == id) {
            self.set_open(def.folder, true);
        }
        self.selected.set(Node::Request(id));
    }

    /// Moves the selection by `by` shown rows and returns the node it lands on.
    pub fn step(self, by: isize) -> Node {
        let rows = self.rows.get_untracked();
        let now = self.selected.get_untracked();
        let at = rows.iter().position(|r| *r == now).unwrap_or(0);
        let to = at
            .saturating_add_signed(by)
            .min(rows.len().saturating_sub(1));
        let node = rows.get(to).copied().unwrap_or(now);
        self.selected.set(node);
        self.scroll_to(to);
        node
    }

    /// Right opens a closed folder, then walks into it; Left closes an open one, or walks out
    /// of a request to its folder.
    pub fn sideways(self, right: bool) {
        match (self.selected.get_untracked(), right) {
            (Node::Folder(f), true) if !self.open.with_untracked(|o| o.contains(&f)) => {
                self.set_open(f, true);
            }
            (Node::Folder(_), true) => {
                self.step(1);
            }
            (Node::Folder(f), false) => self.set_open(f, false),
            (Node::Request(id), false) => {
                let folder = REQUESTS.iter().find(|r| r.id == id).map_or(0, |r| r.folder);
                self.selected.set(Node::Folder(folder));
            }
            (Node::Request(_), true) => {}
        }
    }

    fn scroll_to(self, at: usize) {
        let scale = self.port.scale().max(0.01);
        let position = self.port.scroll_position();
        let (now, port) = (
            position.offset.y.0 / scale,
            position.scrollport.height.0 / scale,
        );
        let top = at as f32 * TREE_ROW;
        let to = if top < now {
            top
        } else if top + TREE_ROW > now + port {
            top + TREE_ROW - port
        } else {
            return;
        };
        let to = Point::new(DevicePx(0.0), DevicePx(to * scale));
        self.port
            .scroll_to(ScrollTarget::Offset(to), ScrollBehavior::Instant);
    }
}

/// Every folder, and the requests of the open ones.
fn shown(open: &BTreeSet<usize>) -> Vec<Node> {
    let mut rows = Vec::new();
    for folder in 0..FOLDERS.len() {
        rows.push(Node::Folder(folder));
        if open.contains(&folder) {
            rows.extend(
                REQUESTS
                    .iter()
                    .filter(|r| r.folder == folder)
                    .map(|r| Node::Request(r.id)),
            );
        }
    }
    rows
}
