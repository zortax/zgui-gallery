use core::time::Duration;

use zgui::prelude::*;

use super::chooser::Mode;
use super::data::CURRENT;
use super::dialogs::Dialogs;
use super::files::{ENTRIES, Place};
use super::fs::{Found, entries_in, find, location_of, path_of};

/// How long a pause in typing ends a type-ahead search.
const TYPING_PAUSE: Duration = Duration::from_millis(1_000);

/// What the file chooser does with its answer. These close the dialog, so they live on
/// `Dialogs`, which reports the result in the editor's status bar.
impl Dialogs {
    /// A double-click or Enter on a row: a folder opens in place, a file is the answer.
    pub fn activate(self, entry: usize) {
        let chooser = self.chooser;
        if let Some(folder) = ENTRIES[entry].opens {
            chooser.go(Place::Folder(folder));
            return;
        }
        chooser.select(entry);
        match chooser.mode.get_untracked() {
            Mode::Open => self.open_file(entry),
            Mode::Save => self.save(),
        }
    }

    /// The Open or Save button.
    pub fn accept(self) {
        let chooser = self.chooser;
        match chooser.mode.get_untracked() {
            Mode::Open => {
                if let Some(entry) = chooser.selected.get_untracked() {
                    self.activate(entry);
                }
            }
            Mode::Save => self.save(),
        }
    }

    fn open_file(self, entry: usize) {
        let path = format!("{}/{}", location_of(entry), ENTRIES[entry].name);
        self.finish(format!("Opened {path}"));
    }

    /// Saves under the typed name, asking first when the folder already has a file by it.
    pub fn save(self) {
        let chooser = self.chooser;
        let Place::Folder(_) = chooser.place.get_untracked() else {
            return;
        };
        let name = chooser.name.get_untracked().trim().to_owned();
        if name.is_empty() {
            return;
        }
        let taken = entries_in(chooser.place.get_untracked())
            .into_iter()
            .any(|i| ENTRIES[i].opens.is_none() && ENTRIES[i].name.eq_ignore_ascii_case(&name));
        if taken {
            chooser.confirm.set(true);
        } else {
            self.saved(&name);
        }
    }

    /// The overwrite confirmation's Replace.
    pub fn replace(self) {
        let name = self.chooser.name.get_untracked().trim().to_owned();
        self.saved(&name);
    }

    fn saved(self, name: &str) {
        let folder = path_of(self.chooser.place.get_untracked());
        self.dirty.update(|dirty| dirty[CURRENT] = false);
        self.finish(format!("Saved {folder}{name}"));
    }

    /// Enter in the location field: a folder opens, a file is selected (and, opening, is the
    /// answer); saving, a new name in a known folder becomes the name to save under.
    pub fn submit_location(self) {
        let chooser = self.chooser;
        let typed = chooser.location.get_untracked();
        match find(&typed) {
            Some(Found::Folder(folder)) => {
                chooser.go(Place::Folder(folder));
                chooser.list.focus();
            }
            Some(Found::File(folder, entry)) => {
                chooser.go(Place::Folder(folder));
                chooser.select(entry);
                chooser.list.focus();
                if chooser.mode.get_untracked() == Mode::Open {
                    self.open_file(entry);
                }
            }
            None => self.new_name(&typed),
        }
    }

    /// A path whose folder exists but whose file does not: saving, that is a new file there.
    fn new_name(self, typed: &str) {
        let chooser = self.chooser;
        let found = typed.trim().rsplit_once('/').and_then(|(dir, name)| {
            let folder = match find(dir)? {
                Found::Folder(folder) => folder,
                Found::File(..) => return None,
            };
            (!name.is_empty()).then(|| (folder, name.to_owned()))
        });
        match found {
            Some((folder, name)) if chooser.mode.get_untracked() == Mode::Save => {
                chooser.go(Place::Folder(folder));
                chooser.name.set(name);
                chooser.name_field.focus();
            }
            _ => chooser.location_error.set(true),
        }
    }

    /// A printable key in the list: adds to the search and selects the first entry, in list
    /// order, whose name starts with what has been typed. A pause starts a new search.
    pub fn type_ahead(self, text: &str) {
        let chooser = self.chooser;
        chooser.typed.update(|typed| typed.push_str(text));
        let typed = chooser.typed.get_untracked().to_lowercase();
        let found = chooser
            .visible()
            .into_iter()
            .find(|&i| ENTRIES[i].name.to_lowercase().starts_with(&typed));
        if let Some(entry) = found {
            self.pick(entry);
        }
        let clear = self.timers.with_value(|timers| {
            timers.as_ref().map(|timers| {
                timers.set_timeout(TYPING_PAUSE, move || chooser.typed.set(String::new()))
            })
        });
        chooser.typed_clear.set_value(clear);
    }

    /// The arrows and the page keys: moves the selection through the list in the order it
    /// shows. With nothing selected, Down starts at the top and Up at the bottom.
    pub fn step(self, by: isize) {
        let shown = self.chooser.visible();
        let Some(last) = shown.len().checked_sub(1) else {
            return;
        };
        let at = self
            .chooser
            .selected
            .get_untracked()
            .and_then(|entry| shown.iter().position(|&i| i == entry));
        let next = match at {
            Some(at) => at.saturating_add_signed(by).min(last),
            None if by < 0 => last,
            None => 0,
        };
        self.pick(shown[next]);
    }

    /// Home and End: the first or the last entry the list shows.
    pub fn select_end(self, last: bool) {
        let shown = self.chooser.visible();
        let end = if last { shown.last() } else { shown.first() };
        if let Some(&entry) = end {
            self.pick(entry);
        }
    }

    fn pick(self, entry: usize) {
        self.chooser.select(entry);
        self.chooser.reveal(entry);
    }
}
