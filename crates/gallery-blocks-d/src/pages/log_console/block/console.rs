use std::collections::VecDeque;

use zgui::prelude::*;

use super::data::{SOURCES, UPTIME_US};
use super::generate::Generator;
use super::line::Line;
use super::scope::{DEFAULT_LEVELS, Range, Scope};

/// The height of one log row, in CSS pixels. `VirtualList` is told this rather than measuring.
pub const ROW: f32 = 22.0;

/// The journal and everything about how it is being read. Every field is a signal, a stored
/// value or a node handle, so `Console` is `Copy` and every pane gets the same one. Its methods
/// (in `filter.rs`, `follow.rs`, `search.rs` and `stream.rs`) are the only code that changes it.
#[derive(Copy, Clone)]
pub struct Console {
    /// Every line, oldest first; a line's id is its index. Lines are only ever appended, so the
    /// list is a stored value and `total` is the signal that says it grew.
    pub(super) lines: StoredValue<Vec<Line>, LocalStorage>,
    pub total: RwSignal<usize, LocalStorage>,

    pub scope: RwSignal<Scope, LocalStorage>,
    /// One bit per `Level`, in `Level::ALL` order.
    pub levels: RwSignal<u8, LocalStorage>,
    pub range: RwSignal<Range, LocalStorage>,
    /// The earliest time the range admits, fixed when the range is chosen so that a sliding
    /// window never drops lines off the top of the list while somebody reads it.
    pub since: RwSignal<u64, LocalStorage>,
    pub query: RwSignal<String, LocalStorage>,

    /// The ids of the lines that pass the filters, in order: what the list shows.
    pub visible: RwSignal<Vec<u32>, LocalStorage>,
    /// Positions in `visible` whose message contains the query.
    pub matches: RwSignal<Vec<u32>, LocalStorage>,
    /// The match Enter last moved to, as an index into `matches`.
    pub found: RwSignal<Option<usize>, LocalStorage>,
    /// Lines per source within the time range, and per level within the range and the scope.
    pub source_counts: RwSignal<Vec<usize>, LocalStorage>,
    pub level_counts: RwSignal<[usize; 6], LocalStorage>,

    pub selected: RwSignal<Option<u32>, LocalStorage>,
    /// The row that shows the selected line, while it is mounted: the list keeps the focus and
    /// names this row to a screen reader as its active descendant.
    pub current_row: RwSignal<Option<NodeRef>, LocalStorage>,
    /// Whether the view sticks to the newest line, and how many lines came in since it stopped.
    pub following: RwSignal<bool, LocalStorage>,
    pub unseen: RwSignal<usize, LocalStorage>,

    /// Whether arriving lines go into the list or wait in `pending` until the stream resumes.
    pub streaming: RwSignal<bool, LocalStorage>,
    pub(super) pending: StoredValue<Vec<Line>, LocalStorage>,
    pub buffered: RwSignal<usize, LocalStorage>,
    /// Lines per second over the last two seconds.
    pub rate: RwSignal<f32, LocalStorage>,
    pub(super) recent: StoredValue<VecDeque<usize>, LocalStorage>,
    /// The journal's present, in microseconds since boot.
    pub(super) clock: StoredValue<u64, LocalStorage>,
    pub(super) generator: StoredValue<Generator, LocalStorage>,

    /// The list's scroll container, the element that holds the keyboard, and the search field.
    pub port: NodeRef,
    pub list: NodeRef,
    pub search: NodeRef,
}

impl Console {
    pub fn new() -> Self {
        let mut generator = Generator::new(0x10C0_0017);
        let lines = generator.seed();
        // Until the stream has run for a second, the rate is the journal's own over its last minute.
        let minute = lines.len() - lines.partition_point(|line| line.us + 60_000_000 < UPTIME_US);
        let console = Self {
            total: RwSignal::new_local(lines.len()),
            lines: StoredValue::new_local(lines),
            scope: RwSignal::new_local(Scope::All),
            levels: RwSignal::new_local(DEFAULT_LEVELS),
            range: RwSignal::new_local(Range::Boot),
            since: RwSignal::new_local(0),
            query: RwSignal::new_local(String::new()),
            visible: RwSignal::new_local(Vec::new()),
            matches: RwSignal::new_local(Vec::new()),
            found: RwSignal::new_local(None),
            source_counts: RwSignal::new_local(vec![0; SOURCES.len()]),
            level_counts: RwSignal::new_local([0; 6]),
            selected: RwSignal::new_local(None),
            current_row: RwSignal::new_local(None),
            following: RwSignal::new_local(true),
            unseen: RwSignal::new_local(0),
            streaming: RwSignal::new_local(true),
            pending: StoredValue::new_local(Vec::new()),
            buffered: RwSignal::new_local(0),
            rate: RwSignal::new_local(minute as f32 / 60.0),
            recent: StoredValue::new_local(VecDeque::new()),
            clock: StoredValue::new_local(UPTIME_US),
            generator: StoredValue::new_local(generator),
            port: NodeRef::new(),
            list: NodeRef::new(),
            search: NodeRef::new(),
        };
        console.rebuild();
        console
    }

    /// A copy of the line with this id.
    pub fn line(self, id: u32) -> Option<Line> {
        self.lines
            .with_value(|lines| lines.get(id as usize).cloned())
    }

    /// The selected line, tracked.
    pub fn selected_line(self) -> Option<Line> {
        self.selected.get().and_then(|id| self.line(id))
    }

    /// Records whether the mounted row `node` shows the selected line.
    pub fn mark_row(self, node: NodeRef, selected: bool) {
        let named = self.current_row.get_untracked() == Some(node);
        if selected && !named {
            self.current_row.set(Some(node));
        } else if !selected && named {
            self.current_row.set(None);
        }
    }

    /// How many lines the list shows, tracked.
    pub fn shown(self) -> usize {
        self.visible.with(Vec::len)
    }
}
