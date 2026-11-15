use std::collections::HashMap;

use zgui::prelude::*;
use zgui::reactive::Memo;
use zgui::view::time::TimeoutHandle;

use super::active_item::ActiveItem;
use super::chord::{Chord, Stroke};
use super::data::{COMMANDS, USER};
use super::listing::{Filter, Listing, Tint, list, mods_of, tint};
use super::model::{Command, Notice, Row, SortKey, Source};

/// Every row of the table is this tall, in CSS pixels. Rows are placed from this number and
/// only the ones on screen are built, so the style sheet is handed it too (`--keymap-row`).
pub const ROW_H: f32 = 36.0;
/// The column headings, which stick to the top of the scrolled table.
pub const HEAD_H: f32 = 32.0;

/// Whether the search field matches names or keystrokes.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum SearchMode {
    Text,
    Keys,
}

/// The keymap and everything the person is doing to it. Every field is a handle, so `Keymap`
/// is `Copy` and travels into every listener; its methods (here and in `edit.rs`, `clash.rs`,
/// `navigate.rs` and `lights.rs`) are the only code that changes it.
#[derive(Copy, Clone)]
pub struct Keymap {
    pub rows: RwSignal<Vec<Row>, LocalStorage>,
    pub query: RwSignal<String, LocalStorage>,
    pub search_mode: RwSignal<SearchMode, LocalStorage>,
    /// The keystrokes searched for, while the search matches keystrokes.
    pub search_keys: RwSignal<Vec<Stroke>, LocalStorage>,
    /// The modifier toggles: `ctrl`, `shift`, `alt`, `super`.
    pub mod_filter: RwSignal<Vec<String>, LocalStorage>,
    pub user_only: RwSignal<bool, LocalStorage>,
    /// The column sorted by, and whether ascending.
    pub sort: RwSignal<(SortKey, bool), LocalStorage>,
    pub listing: Memo<Listing>,
    /// What each key of the drawn keyboard does under the modifiers being looked at.
    pub tints: Memo<HashMap<&'static str, Tint>>,
    /// The row the arrow keys are on.
    pub cursor: RwSignal<Option<u32>, LocalStorage>,
    /// The row whose keybinding is being recorded, and the strokes pressed so far.
    pub editing: RwSignal<Option<u32>, LocalStorage>,
    pub draft: RwSignal<Vec<Stroke>, LocalStorage>,
    pub notice: RwSignal<Notice, LocalStorage>,
    /// How many steps Undo can take.
    pub depth: RwSignal<usize, LocalStorage>,
    /// The keys held down right now, by code, and the modifiers among them.
    pub pressed: RwSignal<Vec<&'static str>, LocalStorage>,
    pub held: RwSignal<Modifiers, LocalStorage>,
    /// The key the panel beside the keyboard describes: the last one hovered or pressed.
    pub inspected: RwSignal<Option<&'static str>, LocalStorage>,
    /// Whether the table has the focus, which is when its active row shows a ring.
    pub table_focused: RwSignal<bool, LocalStorage>,
    /// The table's scroll container and the search field.
    pub port: NodeRef,
    pub search_field: NodeRef,
    pub active_row: ActiveItem,
    pub(super) history: StoredValue<Vec<Vec<Row>>, LocalStorage>,
    pub(super) timers: StoredValue<Option<Timers>, LocalStorage>,
    pub(super) notice_timer: StoredValue<Option<TimeoutHandle>, LocalStorage>,
    pub(super) clipboard: StoredValue<Option<Clipboards>, LocalStorage>,
}

impl Keymap {
    pub fn new() -> Self {
        let rows = RwSignal::new_local(initial_rows());
        let query = RwSignal::new_local(String::new());
        let search_mode = RwSignal::new_local(SearchMode::Text);
        let search_keys = RwSignal::new_local(Vec::new());
        let mod_filter = RwSignal::new_local(Vec::<String>::new());
        let user_only = RwSignal::new_local(false);
        let sort = RwSignal::new_local((SortKey::Command, true));
        let held = RwSignal::new_local(Modifiers::NONE);

        // The table's rows, worked out again whenever the keymap, the search or the sort changes.
        let listing = Memo::new(move |_| {
            let filter = Filter {
                text: (search_mode.get() == SearchMode::Text).then(|| query.get()),
                keys: (search_mode.get() == SearchMode::Keys).then(|| search_keys.get()),
                mods: mods_of(&mod_filter.get()),
                user_only: user_only.get(),
            };
            rows.with(|rows| list(rows, &filter, sort.get()))
        });
        // The keyboard shows the layer of the modifiers held, or else of the modifier toggles.
        let tints = Memo::new(move |_| {
            let layer = match held.get() {
                m if m.is_empty() => mods_of(&mod_filter.get()),
                m => m,
            };
            rows.with(|rows| tint(rows, layer))
        });

        Self {
            rows,
            query,
            search_mode,
            search_keys,
            mod_filter,
            user_only,
            sort,
            listing,
            tints,
            cursor: RwSignal::new_local(None),
            editing: RwSignal::new_local(None),
            draft: RwSignal::new_local(Vec::new()),
            notice: RwSignal::new_local(Notice::Idle),
            depth: RwSignal::new_local(0),
            pressed: RwSignal::new_local(Vec::new()),
            held,
            inspected: RwSignal::new_local(None),
            table_focused: RwSignal::new_local(false),
            port: NodeRef::new(),
            search_field: NodeRef::new(),
            active_row: ActiveItem::new(),
            history: StoredValue::new_local(Vec::new()),
            // Listeners run outside the window's scope, so the clock is taken while it is current.
            timers: StoredValue::new_local(Timers::current()),
            notice_timer: StoredValue::new_local(None),
            clipboard: StoredValue::new_local(try_use_clipboard()),
        }
    }

    pub fn command(row: &Row) -> &'static Command {
        &COMMANDS[row.command]
    }

    /// A copy of one row, tracked.
    pub fn row(self, id: u32) -> Option<Row> {
        self.rows
            .with(|rows| rows.iter().find(|r| r.id == id).cloned())
    }

    pub fn row_untracked(self, id: u32) -> Option<Row> {
        self.rows
            .with_untracked(|rows| rows.iter().find(|r| r.id == id).cloned())
    }

    /// The modifiers the keyboard is showing: those held, or else the toggled ones.
    pub fn layer(self) -> Modifiers {
        match self.held.get() {
            m if m.is_empty() => mods_of(&self.mod_filter.get()),
            m => m,
        }
    }

    /// Where a row is in the table, tracked.
    pub fn position(self, id: u32) -> Option<usize> {
        self.listing.with(|l| l.at.get(&id).copied())
    }

    /// How many rows the table lists, and how many keybindings there are in all.
    pub fn counts(self) -> (usize, usize, bool) {
        let bound = self.listing.with(|l| l.bound);
        let total = self
            .rows
            .with(|rows| rows.iter().filter(|r| r.chord.is_some()).count());
        let filtered = self.listing.with(|l| l.order.len()) != self.rows.with(Vec::len);
        (bound, total, filtered)
    }

    /// Every row whose keybinding uses `key`, those under `layer` first.
    pub fn rows_with_key(self, key: &'static str, layer: Modifiers) -> Vec<Row> {
        let mut out: Vec<Row> = self.rows.with(|rows| {
            rows.iter()
                .filter(|r| r.chord.is_some_and(|c| c.strokes().any(|s| s.key == key)))
                .cloned()
                .collect()
        });
        out.sort_by_key(|r| {
            let chord = r.chord.expect("filtered to bound rows");
            let here = chord.first == Stroke { mods: layer, key };
            (!here, chord.second.is_some(), chord.first.mods.bits(), r.id)
        });
        out
    }
}
/// The rows the application ships, with the person's changes from `USER` laid over them.
fn initial_rows() -> Vec<Row> {
    let mut rows = Vec::new();
    let mut id = 0;
    for (index, command) in COMMANDS.iter().enumerate() {
        let keys: Vec<(Option<Chord>, &'static str)> = if command.keys.is_empty() {
            vec![(None, "")]
        } else {
            command
                .keys
                .iter()
                .map(|(k, when)| (Chord::parse(k), *when))
                .collect()
        };
        for (chord, when) in keys {
            id += 1;
            rows.push(Row {
                id,
                command: index,
                chord,
                when,
                source: Source::Default,
                default: chord,
                default_when: when,
            });
        }
    }
    for (command, keys, when) in USER {
        let Some(row) = rows.iter_mut().find(|r| COMMANDS[r.command].id == *command) else {
            continue;
        };
        row.chord = keys.and_then(Chord::parse);
        if !when.is_empty() {
            row.when = when;
        }
        row.source = Source::User;
    }
    rows
}
