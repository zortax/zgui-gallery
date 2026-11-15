use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;
use zgui::view::time::TimeoutHandle;

use super::data::{CURRENT, DOCUMENTS};
use super::file_row::ROW_HEIGHT;
use super::files::{ENTRIES, FileKind, Place, REPORTS};
use super::fs::{entries_in, item_count, path_of};
use super::list_header::HEADER_HEIGHT;

/// Whether the chooser picks a file to open or a name to save under.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    Open,
    Save,
}

/// The column the list is sorted by.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SortKey {
    Name,
    Size,
    Modified,
}

impl SortKey {
    /// The direction a column sorts in when it is first picked: names A to Z, the largest and
    /// the newest first.
    pub fn first_ascending(self) -> bool {
        self == Self::Name
    }
}

/// The file chooser's state. Its methods, here and in `choosing.rs`, are the only code that
/// changes it.
#[derive(Copy, Clone)]
pub struct Chooser {
    pub mode: RwSignal<Mode, LocalStorage>,
    pub place: RwSignal<Place, LocalStorage>,
    /// The selected entry, by index into `ENTRIES`.
    pub selected: RwSignal<Option<usize>, LocalStorage>,
    /// The sort column, and whether it runs ascending.
    pub sort: RwSignal<(SortKey, bool), LocalStorage>,
    /// The file type filter, as the `Select` names it: `all`, `images` or `documents`.
    pub filter: RwSignal<String, LocalStorage>,
    /// Whether the location field stands in for the path bar.
    pub editing: RwSignal<bool, LocalStorage>,
    pub location: RwSignal<String, LocalStorage>,
    /// The location typed names nothing.
    pub location_error: RwSignal<bool, LocalStorage>,
    /// The name to save under.
    pub name: RwSignal<String, LocalStorage>,
    /// What has been typed into the list to find a file, until the typing pauses.
    pub typed: RwSignal<String, LocalStorage>,
    pub(super) typed_clear: StoredValue<Option<TimeoutHandle>, LocalStorage>,
    /// Whether the overwrite confirmation is up.
    pub confirm: RwSignal<bool, LocalStorage>,
    pub list: NodeRef,
    pub scroller: NodeRef,
    pub location_field: NodeRef,
    pub name_field: NodeRef,
}

impl Chooser {
    pub fn new() -> Self {
        Self {
            mode: RwSignal::new_local(Mode::Open),
            place: RwSignal::new_local(Place::Folder(REPORTS)),
            selected: RwSignal::new_local(None),
            sort: RwSignal::new_local((SortKey::Name, true)),
            filter: RwSignal::new_local("all".to_owned()),
            editing: RwSignal::new_local(false),
            location: RwSignal::new_local(String::new()),
            location_error: RwSignal::new_local(false),
            name: RwSignal::new_local(String::new()),
            typed: RwSignal::new_local(String::new()),
            typed_clear: StoredValue::new_local(None),
            confirm: RwSignal::new_local(false),
            list: NodeRef::new(),
            scroller: NodeRef::new(),
            location_field: NodeRef::new(),
            name_field: NodeRef::new(),
        }
    }

    /// How the chooser opens: in `place`, sorted by name, with every file shown. Opening, the
    /// current document is selected; saving, its name is in the name field.
    pub fn reset(self, mode: Mode, place: Place) {
        self.mode.set(mode);
        self.go(place);
        self.sort.set((SortKey::Name, true));
        self.filter.set("all".to_owned());
        self.typed.set(String::new());
        self.confirm.set(false);
        let current = DOCUMENTS[CURRENT].name;
        self.name.set(if mode == Mode::Save {
            current.to_owned()
        } else {
            String::new()
        });
        if mode == Mode::Open {
            let entry = ENTRIES
                .iter()
                .position(|e| e.parent == REPORTS && e.name == current);
            self.selected.set(entry);
        }
    }

    /// Scrolls the list the least that brings an entry's row wholly into view.
    pub fn reveal(self, entry: usize) {
        let Some(slot) = self.slot_of(entry) else {
            return;
        };
        let (scale, position) = (self.scroller.scale(), self.scroller.scroll_position());
        let top = position.offset.y.0 / scale;
        let height = position.scrollport.height.0 / scale - HEADER_HEIGHT;
        let y = slot as f32 * ROW_HEIGHT;
        let target = if y < top {
            y
        } else if y + ROW_HEIGHT > top + height {
            y + ROW_HEIGHT - height
        } else {
            return;
        };
        let offset = Point::new(DevicePx(0.0), DevicePx(target.max(0.0) * scale));
        self.scroller
            .scroll_to(ScrollTarget::Offset(offset), ScrollBehavior::Smooth);
    }

    /// Whether the filter keeps an entry. Folders always stay, so the user can walk on.
    fn keeps(self, entry: usize) -> bool {
        let kind = ENTRIES[entry].kind;
        self.filter.with(|filter| match filter.as_str() {
            "images" => kind == FileKind::Folder || kind.is_image(),
            "documents" => kind == FileKind::Folder || kind.is_document(),
            _ => true,
        })
    }

    /// The entries the list shows, in the order it shows them: folders first, then by the
    /// sort column, ties broken by name.
    pub fn visible(self) -> Vec<usize> {
        let (key, ascending) = self.sort.get();
        let mut shown: Vec<usize> = entries_in(self.place.get())
            .into_iter()
            .filter(|&i| self.keeps(i))
            .collect();
        let size = |i: usize| match ENTRIES[i].opens {
            Some(folder) => item_count(folder) as u64,
            None => ENTRIES[i].size,
        };
        let name = |i: usize| ENTRIES[i].name.to_lowercase();
        shown.sort_by(|&a, &b| {
            let folders = (ENTRIES[b].opens.is_some()).cmp(&ENTRIES[a].opens.is_some());
            let by = match key {
                SortKey::Name => name(a).cmp(&name(b)),
                SortKey::Size => size(a).cmp(&size(b)),
                SortKey::Modified => ENTRIES[a].modified.cmp(&ENTRIES[b].modified),
            };
            let by = if ascending { by } else { by.reverse() };
            folders.then(by).then_with(|| name(a).cmp(&name(b)))
        });
        shown
    }

    /// Where an entry sits in the list, or `None` while the filter hides it.
    pub fn slot_of(self, entry: usize) -> Option<usize> {
        self.visible().iter().position(|&i| i == entry)
    }

    /// Sorts by a column, or turns the current one around.
    pub fn sort_by(self, key: SortKey) {
        self.sort.update(|(current, ascending)| {
            if *current == key {
                *ascending = !*ascending;
            } else {
                *current = key;
                *ascending = key.first_ascending();
            }
        });
    }

    /// Shows a place, with nothing selected and the path bar back.
    /// The location field always holds the path of the place shown, ready for Ctrl+L.
    pub fn go(self, place: Place) {
        self.place.set(place);
        self.selected.set(None);
        self.editing.set(false);
        self.location.set(path_of(place));
        self.location_error.set(false);
        let top = Point::new(DevicePx(0.0), DevicePx(0.0));
        self.scroller
            .scroll_to(ScrollTarget::Offset(top), ScrollBehavior::Instant);
    }

    /// Selects an entry. Saving, a file's name goes into the name field, as GTK does it.
    pub fn select(self, entry: usize) {
        self.selected.set(Some(entry));
        if self.mode.get_untracked() == Mode::Save && ENTRIES[entry].opens.is_none() {
            self.name.set(ENTRIES[entry].name.to_owned());
        }
    }

    /// Changes the file type filter. A selection the filter hides is let go: it can no longer
    /// be the answer.
    pub fn set_filter(self, filter: String) {
        self.filter.set(filter);
        if let Some(entry) = self.selected.get_untracked()
            && !self.keeps(entry)
        {
            self.selected.set(None);
        }
    }

    /// Opens the location field over the path bar, or closes it.
    pub fn toggle_location(self) {
        if self.editing.get_untracked() {
            self.close_location();
            return;
        }
        self.editing.set(true);
        // As in GTK: the whole path is selected, so typing replaces it.
        self.location_field.focus();
        self.location_field.select_all();
    }

    /// Back to the path bar, with the focus in the list. What was typed is forgotten.
    pub fn close_location(self) {
        self.editing.set(false);
        self.location.set(path_of(self.place.get_untracked()));
        self.location_error.set(false);
        self.list.focus();
    }

    pub fn type_location(self, text: String) {
        self.location.set(text);
        self.location_error.set(false);
    }
}
