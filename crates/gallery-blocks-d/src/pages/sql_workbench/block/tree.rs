use std::collections::BTreeSet;
use std::rc::Rc;

use zgui::prelude::*;

use super::schema::{Entry, entries};

/// The height of one explorer row, in CSS pixels. Rows are placed at `index × ROW`.
pub const TREE_ROW: f32 = 26.0;

/// One shown row: which entry, and whether it shows as open.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Shown {
    pub entry: usize,
    pub open: bool,
}

/// The database explorer: which nodes are open, the filter, and the selected node.
///
/// The rows shown are a memo over those three, so opening a node, typing in the filter or
/// clearing it recomputes one list, and each row reads its own position from it.
#[derive(Copy, Clone)]
pub struct Tree {
    pub entries: StoredValue<Rc<Vec<Entry>>, LocalStorage>,
    pub open: RwSignal<BTreeSet<usize>, LocalStorage>,
    pub filter: RwSignal<String, LocalStorage>,
    pub selected: RwSignal<Option<usize>, LocalStorage>,
    pub rows: Memo<Vec<Shown>>,
    /// The mounted row of the selected node, which the list names as its active descendant.
    pub current: RwSignal<Option<NodeRef>, LocalStorage>,
    pub list: NodeRef,
    pub port: NodeRef,
}

impl Tree {
    pub fn new() -> Self {
        let all = Rc::new(entries());
        // The database, `public`, its tables and `users` start open, with `users` selected.
        let users = all.iter().position(|e| e.label == "users" && e.depth == 3);
        let tables = users.and_then(|u| all[u].parent);
        let open: BTreeSet<usize> = (0..all.len())
            .filter(|&i| all[i].depth <= 1 || Some(i) == tables || Some(i) == users)
            .collect();
        let entries = StoredValue::new_local(all);
        let open = RwSignal::new_local(open);
        let filter = RwSignal::new_local(String::new());
        let rows = Memo::new(move |_| {
            let query = filter.get().trim().to_lowercase();
            entries.with_value(|all| open.with(|open| shown(all, open, &query)))
        });
        Self {
            entries,
            open,
            filter,
            selected: RwSignal::new_local(users),
            rows,
            current: RwSignal::new_local(None),
            list: NodeRef::new(),
            port: NodeRef::new(),
        }
    }

    pub fn entry(self, index: usize) -> Entry {
        self.entries.with_value(|all| all[index].clone())
    }

    /// Where the entry sits in the shown rows, tracked.
    pub fn position(self, entry: usize) -> Option<usize> {
        self.rows
            .with(|rows| rows.iter().position(|r| r.entry == entry))
    }

    /// Records whether the mounted row `node` shows the selected node.
    pub fn mark_row(self, node: NodeRef, selected: bool) {
        let named = self.current.get_untracked() == Some(node);
        if selected && !named {
            self.current.set(Some(node));
        } else if !selected && named {
            self.current.set(None);
        }
    }

    pub fn filtering(self) -> bool {
        !self.filter.with(|f| f.trim().is_empty())
    }

    pub fn set_open(self, entry: usize, yes: bool) {
        if !self.entries.with_value(|all| all[entry].has_children) {
            return;
        }
        self.open.update(|open| {
            if yes {
                open.insert(entry);
            } else {
                open.remove(&entry);
            }
        });
    }

    pub fn toggle(self, entry: usize) {
        let open = self.open.with_untracked(|o| o.contains(&entry));
        self.set_open(entry, !open);
    }

    /// Closes everything below the schemas.
    pub fn collapse_all(self) {
        let keep: BTreeSet<usize> = self.entries.with_value(|all| {
            all.iter()
                .enumerate()
                .filter(|(_, e)| e.depth == 0)
                .map(|(i, _)| i)
                .collect()
        });
        self.open.set(keep);
        if let Some(sel) = self.selected.get_untracked() {
            let depth = self.entries.with_value(|all| all[sel].depth);
            if depth > 1 {
                self.selected.set(Some(self.ancestor_at(sel, 1)));
            }
        }
    }

    fn ancestor_at(self, mut entry: usize, depth: usize) -> usize {
        self.entries.with_value(|all| {
            while all[entry].depth > depth {
                entry = all[entry].parent.unwrap_or(0);
            }
        });
        entry
    }
}

/// The rows to show: under open nodes, or, while filtering, every match with its ancestors.
fn shown(all: &[Entry], open: &BTreeSet<usize>, query: &str) -> Vec<Shown> {
    if query.is_empty() {
        let mut visible = vec![false; all.len()];
        let mut out = Vec::new();
        for (i, e) in all.iter().enumerate() {
            visible[i] = e.parent.is_none_or(|p| visible[p] && open.contains(&p));
            if visible[i] {
                out.push(Shown {
                    entry: i,
                    open: e.has_children && open.contains(&i),
                });
            }
        }
        return out;
    }
    let hit: Vec<bool> = all
        .iter()
        .map(|e| e.label.to_lowercase().contains(query))
        .collect();
    let mut below = vec![false; all.len()];
    for i in (0..all.len()).rev() {
        if let Some(p) = all[i].parent {
            below[p] |= hit[i] || below[i];
        }
    }
    // A match the user opens shows all of its children, whether they match or not.
    let mut whole = vec![false; all.len()];
    let mut out = Vec::new();
    for (i, e) in all.iter().enumerate() {
        let opened = |p: usize, whole: &[bool]| open.contains(&p) && (hit[p] || whole[p]);
        whole[i] = !hit[i] && !below[i] && e.parent.is_some_and(|p| opened(p, &whole));
        if hit[i] || below[i] || whole[i] {
            let open = below[i] || (e.has_children && opened(i, &whole));
            out.push(Shown { entry: i, open });
        }
    }
    out
}
