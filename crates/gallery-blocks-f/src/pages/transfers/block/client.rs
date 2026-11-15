use core::time::Duration;

use zgui::prelude::*;
use zgui::reactive::Memo;
use zgui::view::time::{IntervalHandle, Timers};
use zgui_ui::prelude::*;

use super::adding::Adding;
use super::data::Kind;
use super::limits::Limits;
use super::ordering::{Column, Filter, Sort, Status, arrange};
use super::swarm::Swarm;

/// How many seconds pass before a live sort may reorder the rows again.
const REORDER_EVERY: u32 = 2;

/// The client's state. Every field is a signal or a handle, so `Client` is `Copy`, and its
/// methods are the only code that changes any of it.
#[derive(Copy, Clone)]
pub struct Client {
    /// Every transfer and the simulation that moves them.
    pub swarm: RwSignal<Swarm, LocalStorage>,
    pub limits: RwSignal<Limits, LocalStorage>,
    pub sort: RwSignal<Sort, LocalStorage>,
    pub status: RwSignal<Status, LocalStorage>,
    pub category: RwSignal<Option<Kind>, LocalStorage>,
    pub tracker: RwSignal<Option<usize>, LocalStorage>,
    pub query: RwSignal<String, LocalStorage>,
    /// The listed transfers, in order. Only [`Client::arrange`] writes it.
    pub rows: RwSignal<Vec<u32>, LocalStorage>,
    /// Every transfer ever added, so each keeps its row while it fades out.
    pub ids: Memo<Vec<u32>>,
    /// Selection is by ID, so it follows the transfer wherever it moves.
    pub selected: RwSignal<Option<u32>, LocalStorage>,
    /// Which tab of the detail pane shows.
    pub tab: RwSignal<String, LocalStorage>,
    /// Folders folded away in the Files tab, by path.
    pub folded: RwSignal<Vec<String>, LocalStorage>,
    /// The transfer the remove dialog asks about, and whether it is open. The two are apart
    /// so the dialog keeps its text while it closes.
    pub removing: RwSignal<Option<u32>, LocalStorage>,
    pub remove_open: RwSignal<bool, LocalStorage>,
    pub delete_files: RwSignal<Checked, LocalStorage>,
    pub adding: Adding,
    /// The list's scroll port, which the keys scroll to keep the selection in view.
    pub port: NodeRef,
    /// The simulation's clock. Dropping the handle stops it, and the state is dropped with
    /// the block, so the clock stops when the block goes away.
    clock: StoredValue<Option<IntervalHandle>, LocalStorage>,
    since_arranged: StoredValue<u32>,
}

impl Client {
    pub fn new() -> Self {
        let limits = Limits::default();
        let swarm = RwSignal::new_local(Swarm::new(limits));
        let client = Self {
            swarm,
            limits: RwSignal::new_local(limits),
            sort: RwSignal::new_local(Sort {
                column: Column::Queue,
                descending: false,
            }),
            status: RwSignal::new_local(Status::All),
            category: RwSignal::new_local(None),
            tracker: RwSignal::new_local(None),
            query: RwSignal::new_local(String::new()),
            rows: RwSignal::new_local(Vec::new()),
            ids: Memo::new(move |_| {
                swarm.with(|s| s.transfers.iter().map(|t| t.spec.id).collect())
            }),
            selected: RwSignal::new_local(Some(1)),
            tab: RwSignal::new_local("general".to_owned()),
            folded: RwSignal::new_local(Vec::new()),
            removing: RwSignal::new_local(None),
            remove_open: RwSignal::new_local(false),
            delete_files: RwSignal::new_local(Checked::No),
            adding: Adding::new(),
            port: NodeRef::new(),
            clock: StoredValue::new_local(None),
            since_arranged: StoredValue::new(0),
        };
        client.arrange();
        client.start();
        client
    }

    /// Starts the simulation's clock: one step a second. That is periodic behaviour, not
    /// animation: the timer only changes data, and everything it moves on screen moves by a CSS
    /// transition. `Timers::current()` is the window's clock, read while the block is built.
    fn start(self) {
        let handle = Timers::current()
            .map(|timers| timers.set_interval(Duration::from_secs(1), move || self.tick()));
        self.clock.set_value(handle);
    }

    /// One second passes. The numbers change every time; a live sort reorders the rows only
    /// every other time, so a row stays put long enough to be read and clicked.
    pub fn tick(self) {
        let limits = self.limits.get_untracked();
        self.swarm.update(|s| s.step(limits));
        self.since_arranged.update_value(|n| *n += 1);
        if self.since_arranged.get_value() >= REORDER_EVERY {
            self.arrange();
        }
    }

    /// Puts the rows in order now.
    pub fn arrange(self) {
        let query = self.query.get_untracked();
        let filter = Filter {
            status: self.status.get_untracked(),
            category: self.category.get_untracked(),
            tracker: self.tracker.get_untracked(),
            query: &query,
        };
        let sort = self.sort.get_untracked();
        let rows = self.swarm.with_untracked(|s| arrange(s, sort, &filter));
        if self.rows.with_untracked(|old| *old != rows) {
            self.rows.set(rows);
        }
        self.since_arranged.set_value(0);
    }

    /// Changes the transfers and puts the rows in order at once, since the user did it.
    pub fn act(self, change: impl FnOnce(&mut Swarm)) {
        self.swarm.update(change);
        self.arrange();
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
                    descending: column.descending_first(),
                }
            };
        });
        self.arrange();
    }

    pub fn show_status(self, status: Status) {
        self.status.set(status);
        self.arrange();
    }

    pub fn show_category(self, category: Option<Kind>) {
        self.category.set(category);
        self.arrange();
    }

    pub fn show_tracker(self, tracker: Option<usize>) {
        self.tracker.set(tracker);
        self.arrange();
    }

    pub fn search(self, query: String) {
        self.query.set(query);
        self.arrange();
    }

    pub fn select(self, id: u32) {
        self.selected.set(Some(id));
    }

    /// Does something to the selected transfer, if there is one.
    pub fn for_selected(self, act: impl FnOnce(Client, u32)) {
        if let Some(id) = self.selected.get_untracked() {
            act(self, id);
        }
    }

    /// Whether an action does not apply to the selection, for a button or menu item to
    /// disable itself by.
    pub fn unless(self, can: fn(Client, u32) -> bool) -> Signal<bool, LocalStorage> {
        Signal::derive_local(move || !self.selected.get().is_some_and(|id| can(self, id)))
    }

    /// Where a transfer sits in the list as it is ordered now.
    pub fn slot_of(self, id: u32) -> Option<usize> {
        self.rows.with(|rows| rows.iter().position(|r| *r == id))
    }

    /// Moves the selection `by` rows up or down the list.
    pub fn step_selection(self, by: isize) {
        let rows = self.rows.get_untracked();
        let at = self
            .selected
            .get_untracked()
            .and_then(|id| rows.iter().position(|r| *r == id));
        let next = at.map_or(0, |i| {
            i.saturating_add_signed(by)
                .min(rows.len().saturating_sub(1))
        });
        if let Some(id) = rows.get(next) {
            self.selected.set(Some(*id));
        }
    }
}
