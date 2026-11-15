//! The vault tree: which rows it shows, the keys that walk it, and new notes, new folders and
//! renames.

use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;
use zgui_editor::Document;

use super::kb::{Entry, Folder, Kb, Note};
use super::scan;

/// The height of one tree row, in CSS pixels. Rows are placed at multiples of it, so a row that
/// is inserted, removed or re-sorted slides to its place.
pub const ROW: f32 = 28.0;

/// One row of the tree as it is shown.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Row {
    pub entry: Entry,
    pub depth: usize,
}

fn by_name(a: &str, b: &str) -> core::cmp::Ordering {
    a.to_lowercase().cmp(&b.to_lowercase())
}

/// The rows of the tree: the folders by name, each followed by its notes while it is unfolded,
/// then the notes at the top of the vault.
pub fn visible_rows(folders: &[Folder], notes: &[Note], open: &[u32]) -> Vec<Row> {
    let in_folder = |folder: Option<u32>| {
        let mut inside: Vec<&Note> = notes.iter().filter(|n| n.folder == folder).collect();
        inside.sort_by(|a, b| by_name(&a.title, &b.title));
        inside
    };
    let mut sorted: Vec<&Folder> = folders.iter().collect();
    sorted.sort_by(|a, b| by_name(&a.name, &b.name));
    let mut rows = Vec::new();
    for folder in sorted {
        rows.push(Row {
            entry: Entry::Folder(folder.id),
            depth: 0,
        });
        if open.contains(&folder.id) {
            rows.extend(in_folder(Some(folder.id)).into_iter().map(|n| Row {
                entry: Entry::Note(n.id),
                depth: 1,
            }));
        }
    }
    rows.extend(in_folder(None).into_iter().map(|n| Row {
        entry: Entry::Note(n.id),
        depth: 0,
    }));
    rows
}

impl Kb {
    /// Where a row is in the tree, tracked; `None` while its folder is folded.
    pub fn row_index(self, entry: Entry) -> Option<usize> {
        self.rows
            .with(|rows| rows.iter().position(|row| row.entry == entry))
    }

    pub fn is_open(self, folder: u32) -> bool {
        self.expanded.with(|open| open.contains(&folder))
    }

    pub fn set_open(self, folder: u32, open: bool) {
        if self.expanded.with_untracked(|o| o.contains(&folder)) != open {
            self.expanded.update(|o| {
                o.retain(|&f| f != folder);
                if open {
                    o.push(folder);
                }
            });
        }
    }

    pub fn toggle_folder(self, folder: u32) {
        let open = self.expanded.with_untracked(|o| o.contains(&folder));
        self.set_open(folder, !open);
    }

    pub fn collapse_all(self) {
        self.expanded.set(Vec::new());
        if let Some(Entry::Note(id)) = self.cursor.get_untracked()
            && let Some(folder) = self.read_untracked(id, |n| n.folder).flatten()
        {
            self.cursor.set(Some(Entry::Folder(folder)));
        }
    }

    /// Unfolds the folder a note is in, so its row can be seen.
    pub fn expand_to(self, id: u32) {
        if let Some(folder) = self.read_untracked(id, |n| n.folder).flatten() {
            self.set_open(folder, true);
        }
    }

    // ---- the keys --------------------------------------------------------------------------

    /// Moves the tree's cursor by `by` rows, or to the first or last with `i32::MIN` and `MAX`.
    pub fn step_cursor(self, by: i32) {
        let rows = self.rows.get_untracked();
        if rows.is_empty() {
            return;
        }
        let at = self
            .cursor
            .get_untracked()
            .and_then(|c| rows.iter().position(|r| r.entry == c));
        let last = rows.len() as i32 - 1;
        let next = match (at, by) {
            (_, i32::MIN) => 0,
            (_, i32::MAX) => last,
            (Some(at), by) => (at as i32 + by).clamp(0, last),
            (None, _) => 0,
        };
        self.cursor.set(Some(rows[next as usize].entry));
        self.scroll_tree_to(next as usize);
    }

    /// Left folds the folder the cursor is on, or goes up to the folder of its note.
    pub fn cursor_out(self) {
        match self.cursor.get_untracked() {
            Some(Entry::Folder(f)) if self.expanded.with_untracked(|o| o.contains(&f)) => {
                self.set_open(f, false);
            }
            Some(Entry::Note(id)) => {
                if let Some(folder) = self.read_untracked(id, |n| n.folder).flatten() {
                    self.cursor.set(Some(Entry::Folder(folder)));
                }
            }
            _ => {}
        }
    }

    /// Right unfolds the folder the cursor is on, or steps into it once it is open.
    pub fn cursor_in(self) {
        if let Some(Entry::Folder(f)) = self.cursor.get_untracked() {
            if self.expanded.with_untracked(|o| o.contains(&f)) {
                self.step_cursor(1);
            } else {
                self.set_open(f, true);
            }
        }
    }

    /// Enter on a row: a folder folds or unfolds, a note opens.
    pub fn activate(self, entry: Entry, new_tab: bool) {
        self.cursor.set(Some(entry));
        match entry {
            Entry::Folder(f) => self.toggle_folder(f),
            Entry::Note(id) if new_tab => self.open_in_tab(id),
            Entry::Note(id) => self.open(id),
        }
    }

    /// Keeps the cursor's row inside the tree's scroll region.
    fn scroll_tree_to(self, index: usize) {
        let (Some(port), Some(offset)) = (self.tree.bounds(), Some(self.tree.scroll_offset()))
        else {
            return;
        };
        let scale = self.tree.scale();
        let top = index as f32 * ROW * scale;
        let height = port.size.height.0;
        let y = offset.y.0;
        let to = if top < y {
            top
        } else if top + ROW * scale > y + height {
            top + ROW * scale - height
        } else {
            return;
        };
        let to = Point::new(DevicePx(0.0), DevicePx(to));
        self.tree
            .scroll_to(ScrollTarget::Offset(to), ScrollBehavior::Instant);
    }

    // ---- new notes, new folders, renames ---------------------------------------------------

    /// The folder new things go in: the one the cursor is on, or the one its note is in.
    fn target_folder(self) -> Option<u32> {
        match self.cursor.get_untracked() {
            Some(Entry::Folder(f)) => Some(f),
            Some(Entry::Note(id)) => self.read_untracked(id, |n| n.folder).flatten(),
            None => None,
        }
    }

    fn take_id(self) -> u32 {
        let id = self.next_id.get_value();
        self.next_id.set_value(id + 1);
        id
    }

    /// A new, empty note, opened and named in the tree.
    pub fn new_note(self) {
        self.new_note_in(self.target_folder());
    }

    pub fn new_note_in(self, folder: Option<u32>) {
        let title = self.free_title("Untitled", None);
        let id = self.create(folder, &title, "");
        self.renaming.set(Some(Entry::Note(id)));
        self.tree.focus();
    }

    /// A note made from a link to a title nobody had yet, as clicking one does.
    pub fn create_from_link(self, title: &str) -> u32 {
        let id = self.create(None, title, "---\ncreated: 2026-10-17\n---\n");
        self.open(id);
        id
    }

    fn create(self, folder: Option<u32>, title: &str, text: &str) -> u32 {
        let id = self.take_id();
        self.notes.update(|notes| {
            notes.push(Note {
                id,
                title: title.to_owned(),
                folder,
                doc: Document::new(text),
            });
        });
        self.open(id);
        id
    }

    pub fn new_folder(self) {
        let id = self.take_id();
        let mut name = "New folder".to_owned();
        let mut n = 1;
        while self
            .folders
            .with_untracked(|f| f.iter().any(|f| f.name.eq_ignore_ascii_case(&name)))
        {
            name = format!("New folder {n}");
            n += 1;
        }
        self.folders.update(|f| f.push(Folder { id, name }));
        self.cursor.set(Some(Entry::Folder(id)));
        self.renaming.set(Some(Entry::Folder(id)));
        self.tree.focus();
    }

    /// `base`, or `base 1`, `base 2`… whichever no other note (than `except`) is called.
    fn free_title(self, base: &str, except: Option<u32>) -> String {
        let taken = |title: &str| {
            self.notes.with_untracked(|notes| {
                notes
                    .iter()
                    .any(|n| Some(n.id) != except && n.title.eq_ignore_ascii_case(title))
            })
        };
        let mut title = base.to_owned();
        let mut n = 1;
        while taken(&title) {
            title = format!("{base} {n}");
            n += 1;
        }
        title
    }

    /// Gives a row a new name. A note's links follow it: every `[[Old]]` in the vault becomes
    /// `[[New]]`, each through its note's document, so each can be undone there.
    pub fn rename(self, entry: Entry, name: &str) {
        self.renaming.set(None);
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        match entry {
            Entry::Folder(id) => self.folders.update(|folders| {
                if let Some(f) = folders.iter_mut().find(|f| f.id == id) {
                    f.name = name.to_owned();
                }
            }),
            Entry::Note(id) => {
                let Some(old) = self.read_untracked(id, |n| n.title.clone()) else {
                    return;
                };
                if old == name {
                    return;
                }
                let new = self.free_title(name, Some(id));
                let docs: Vec<Document> = self
                    .notes
                    .with_untracked(|n| n.iter().map(|n| n.doc.clone()).collect());
                for doc in docs {
                    let edits: Vec<_> = scan::wiki_refs(&doc.text())
                        .into_iter()
                        .filter(|link| link.target.eq_ignore_ascii_case(&old))
                        .map(|link| (link.target_range, new.clone()))
                        .collect();
                    if !edits.is_empty() {
                        doc.apply(edits);
                    }
                }
                self.notes.update(|notes| {
                    if let Some(n) = notes.iter_mut().find(|n| n.id == id) {
                        n.title = new;
                    }
                });
                self.edited();
            }
        }
        self.tree.focus();
    }
}
