use zgui::prelude::*;

use super::columns::{Column, Sort};
use super::data::PROCESSES;
use super::live::Live;
use super::ordering::{Filter, Slot, arrange};

/// How many readings pass before a live sort may reorder the rows again.
const REORDER_EVERY: u32 = 2;

/// The monitor's state. Every field is a signal handle, so `Monitor` is `Copy`, and its methods
/// are the only code that changes any of it.
#[derive(Copy, Clone)]
pub struct Monitor {
    /// Which view shows: `processes`, `resources` or `filesystems`.
    pub view: RwSignal<String, LocalStorage>,
    /// The latest reading of everything.
    pub live: RwSignal<Live, LocalStorage>,
    pub sort: RwSignal<Sort, LocalStorage>,
    pub query: RwSignal<String, LocalStorage>,
    /// Whether processes sit under their parents.
    pub tree: RwSignal<bool, LocalStorage>,
    /// Process IDs whose children are folded away.
    pub collapsed: RwSignal<Vec<u32>, LocalStorage>,
    pub stopped: RwSignal<Vec<u32>, LocalStorage>,
    pub ended: RwSignal<Vec<u32>, LocalStorage>,
    /// Selection is by process ID, so it follows the process wherever it moves.
    pub selected: RwSignal<Option<u32>, LocalStorage>,
    /// The process the end-process dialog asks about, and whether it is open. The two are
    /// apart so the dialog keeps its text while it closes.
    pub ending: RwSignal<Option<u32>, LocalStorage>,
    pub confirming: RwSignal<bool, LocalStorage>,
    /// The table's rows, in order. Only [`Monitor::arrange`] writes it.
    pub rows: RwSignal<Vec<Slot>, LocalStorage>,
    since_arranged: StoredValue<u32>,
}

impl Monitor {
    pub fn new() -> Self {
        let monitor = Self {
            view: RwSignal::new_local("processes".to_owned()),
            live: RwSignal::new_local(Live::new()),
            sort: RwSignal::new_local(Sort {
                column: Column::Cpu,
                descending: true,
            }),
            query: RwSignal::new_local(String::new()),
            tree: RwSignal::new_local(false),
            collapsed: RwSignal::new_local(Vec::new()),
            stopped: RwSignal::new_local(Vec::new()),
            ended: RwSignal::new_local(Vec::new()),
            selected: RwSignal::new_local(Some(2390)),
            ending: RwSignal::new_local(None),
            confirming: RwSignal::new_local(false),
            rows: RwSignal::new_local(Vec::new()),
            since_arranged: StoredValue::new(0),
        };
        monitor.arrange();
        monitor
    }

    /// One second passes. The values change every time; a live sort reorders the rows only
    /// every other time, so a row stays put long enough to be read and clicked.
    pub fn tick(self) {
        let (stopped, ended) = (self.stopped.get_untracked(), self.ended.get_untracked());
        self.live.update(|live| live.step(&stopped, &ended));
        self.since_arranged.update_value(|n| *n += 1);
        if self.since_arranged.get_value() >= REORDER_EVERY {
            self.arrange();
        }
    }

    /// Puts the rows in order now.
    pub fn arrange(self) {
        let (query, collapsed, ended) = (
            self.query.get_untracked(),
            self.collapsed.get_untracked(),
            self.ended.get_untracked(),
        );
        let filter = Filter {
            query: &query,
            tree: self.tree.get_untracked(),
            collapsed: &collapsed,
            ended: &ended,
        };
        let rows = self
            .live
            .with_untracked(|live| arrange(live, self.sort.get_untracked(), &filter));
        if self.rows.with_untracked(|old| *old != rows) {
            self.rows.set(rows);
        }
        self.since_arranged.set_value(0);
    }

    /// Sorts by a column, or turns the sort around when it already is the one.
    pub fn sort_by(self, column: Column) {
        self.sort.update(|sort| {
            *sort = if sort.column == column {
                Sort {
                    column,
                    descending: !sort.descending,
                }
            } else {
                Sort {
                    column,
                    descending: column.numeric(),
                }
            };
        });
        self.arrange();
    }

    pub fn search(self, query: String) {
        self.query.set(query);
        self.arrange();
    }

    pub fn set_tree(self, tree: bool) {
        self.tree.set(tree);
        self.arrange();
    }

    pub fn toggle_collapsed(self, pid: u32) {
        let folded = self.collapsed.with_untracked(|c| c.contains(&pid));
        self.fold(pid, !folded);
    }

    /// Folds a process's children away under it, or shows them again.
    pub fn fold(self, pid: u32, folded: bool) {
        if self.collapsed.with_untracked(|c| c.contains(&pid)) == folded {
            return;
        }
        self.collapsed.update(|c| {
            if folded {
                c.push(pid);
            } else {
                c.retain(|p| *p != pid);
            }
        });
        self.arrange();
    }

    pub fn select(self, pid: u32) {
        self.selected.set(Some(pid));
    }

    /// Moves the selection `by` rows up or down the table as it is ordered now.
    pub fn step_selection(self, by: isize) {
        let rows = self.rows.get_untracked();
        let at = self
            .selected
            .get_untracked()
            .and_then(|pid| rows.iter().position(|s| PROCESSES[s.index].pid == pid));
        let next = at.map_or(0, |i| {
            i.saturating_add_signed(by)
                .min(rows.len().saturating_sub(1))
        });
        if let Some(slot) = rows.get(next) {
            self.selected.set(Some(PROCESSES[slot.index].pid));
        }
    }
}
