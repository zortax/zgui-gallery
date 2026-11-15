use zgui::prelude::*;

use super::data::{ORIGINAL, ROW_BYTES};
use super::decode;
use super::editing::Edit;

/// The height of one grid row, in CSS pixels. `VirtualList` is told this rather than measuring.
pub const ROW: f32 = 22.0;

/// Which column the keyboard types into.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Side {
    Hex,
    Text,
}

/// The open file and everything about how it is being looked at. Every field is a signal handle
/// or a node handle, so `HexDoc` is `Copy` and every pane gets the same one.
#[derive(Copy, Clone)]
pub struct HexDoc {
    pub bytes: RwSignal<Vec<u8>, LocalStorage>,
    /// Where the caret is, and where the selection started. The selection is everything between.
    pub cursor: RwSignal<usize, LocalStorage>,
    pub anchor: RwSignal<usize, LocalStorage>,
    /// Which half of the byte the next hex digit overwrites: 0 for the high nibble, 1 for the low.
    pub nibble: RwSignal<u8, LocalStorage>,
    pub side: RwSignal<Side, LocalStorage>,
    pub focused: RwSignal<bool, LocalStorage>,
    pub little_endian: RwSignal<bool, LocalStorage>,
    pub read_only: RwSignal<bool, LocalStorage>,
    pub bands: RwSignal<bool, LocalStorage>,
    pub query: RwSignal<String, LocalStorage>,
    /// The match the find field last moved to, counted from zero.
    pub found: RwSignal<Option<usize>, LocalStorage>,
    pub goto_open: RwSignal<bool, LocalStorage>,
    /// Whether a press in the grid is being dragged to extend the selection.
    pub dragging: RwSignal<bool, LocalStorage>,
    /// Every match of the find field, as start offsets. Shared by every row, so it is a memo.
    pub matches: Memo<Vec<usize>>,
    /// Overwrites to take back, and overwrites taken back. Only `editing.rs` touches them.
    pub(super) undo: RwSignal<Vec<Edit>, LocalStorage>,
    pub(super) redo: RwSignal<Vec<Edit>, LocalStorage>,
    /// The grid's scroll container, and the element that holds the keyboard.
    pub port: NodeRef,
    pub grid: NodeRef,
    pub find_field: NodeRef,
}

impl HexDoc {
    pub fn new() -> Self {
        let bytes = RwSignal::new_local(ORIGINAL.clone());
        let query = RwSignal::new_local(String::new());
        let matches = Memo::new(move |_| {
            let Some((needle, _)) = decode::pattern(&query.get()) else {
                return Vec::new();
            };
            bytes.with(|hay| {
                hay.windows(needle.len())
                    .enumerate()
                    .filter(|(_, w)| *w == needle.as_slice())
                    .map(|(i, _)| i)
                    .collect()
            })
        });
        Self {
            bytes,
            cursor: RwSignal::new_local(16),
            anchor: RwSignal::new_local(16),
            nibble: RwSignal::new_local(0),
            side: RwSignal::new_local(Side::Hex),
            focused: RwSignal::new_local(false),
            little_endian: RwSignal::new_local(false),
            read_only: RwSignal::new_local(false),
            bands: RwSignal::new_local(true),
            query,
            found: RwSignal::new_local(None),
            goto_open: RwSignal::new_local(false),
            dragging: RwSignal::new_local(false),
            matches,
            undo: RwSignal::new_local(Vec::new()),
            redo: RwSignal::new_local(Vec::new()),
            port: NodeRef::new(),
            grid: NodeRef::new(),
            find_field: NodeRef::new(),
        }
    }

    pub fn len(self) -> usize {
        ORIGINAL.len()
    }

    pub fn rows(self) -> usize {
        self.len().div_ceil(ROW_BYTES)
    }

    /// The selection as an inclusive range of offsets.
    pub fn selection(self) -> (usize, usize) {
        let (a, b) = (self.anchor.get(), self.cursor.get());
        (a.min(b), a.max(b))
    }

    pub fn selected_len(self) -> usize {
        let (lo, hi) = self.selection();
        hi - lo + 1
    }

    /// Moves to the next match after the caret, or the one before it, wrapping round.
    pub fn find(self, forward: bool) {
        let Some((needle, _)) = decode::pattern(&self.query.get_untracked()) else {
            return;
        };
        let starts = self.matches.get_untracked();
        if starts.is_empty() {
            self.found.set(None);
            return;
        }
        let lo = self.anchor.get_untracked().min(self.cursor.get_untracked());
        let index = if forward {
            starts.iter().position(|s| *s > lo).unwrap_or(0)
        } else {
            starts
                .iter()
                .rposition(|s| *s < lo)
                .unwrap_or(starts.len() - 1)
        };
        self.found.set(Some(index));
        self.select_range(starts[index], needle.len());
    }
}
