use std::collections::HashMap;

use zgui::prelude::*;
use zgui::reactive::Memo;
use zgui::view::time::TimeoutHandle;
use zgui_editor::{Document, EditorHandle};
use zgui_flow::prelude::FlowHandle;

use super::active_item::ActiveItem;
use super::data;
use super::index::Index;
use super::markdown::{self, Note as Parsed};
use super::vault::{Row, visible_rows};

/// One note of the vault. Its text lives in a `Document`, which keeps the text and its undo
/// history while no editor shows it, and which every editor of the note shares.
#[derive(Clone)]
pub struct Note {
    pub id: u32,
    pub title: String,
    pub folder: Option<u32>,
    pub doc: Document,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Folder {
    pub id: u32,
    pub name: String,
}

/// A row of the vault tree.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Entry {
    Folder(u32),
    Note(u32),
}

/// What the main pane shows: a note in the editor, or the graph.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Place {
    Note(u32),
    Graph,
}

/// The pane of the right sidebar.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Side {
    Outline,
    Backlinks,
    Tags,
}

impl Side {
    pub fn key(self) -> &'static str {
        match self {
            Side::Outline => "outline",
            Side::Backlinks => "backlinks",
            Side::Tags => "tags",
        }
    }
}

/// The vault and everything the person is doing in it. Every field is a handle, so `Kb` is
/// `Copy` and travels into every listener. Its methods (here, in `nav.rs` and in `vault.rs`) are
/// the only code that changes it.
#[derive(Copy, Clone)]
pub struct Kb {
    pub notes: RwSignal<Vec<Note>, LocalStorage>,
    pub folders: RwSignal<Vec<Folder>, LocalStorage>,
    /// The folders that are unfolded in the tree.
    pub expanded: RwSignal<Vec<u32>, LocalStorage>,
    /// The tree row the keys are on.
    pub cursor: RwSignal<Option<Entry>, LocalStorage>,
    /// The tree row whose name is being edited.
    pub renaming: RwSignal<Option<Entry>, LocalStorage>,
    /// The notes with a tab, in tab order.
    pub tabs: RwSignal<Vec<u32>, LocalStorage>,
    pub place: RwSignal<Place, LocalStorage>,
    /// The note in the editor; it stays set while the graph is in front.
    pub active: RwSignal<Option<u32>, LocalStorage>,
    pub back: RwSignal<Vec<Place>, LocalStorage>,
    pub forward: RwSignal<Vec<Place>, LocalStorage>,
    /// Whether the preview is shown beside the editor.
    pub split: RwSignal<bool, LocalStorage>,
    pub side: RwSignal<Side, LocalStorage>,
    pub switcher: RwSignal<bool, LocalStorage>,
    /// What the quick switcher opens with.
    pub query: RwSignal<String, LocalStorage>,
    /// Bumped by every change to any note's text.
    pub edits: RwSignal<u64, LocalStorage>,
    /// Whether the latest change has been written; it is a moment after typing stops.
    pub saved: RwSignal<bool, LocalStorage>,
    /// The editor while one is mounted.
    pub editor: RwSignal<Option<EditorHandle>, LocalStorage>,
    /// A line the next editor to mount should scroll to.
    pub reveal: RwSignal<Option<usize>, LocalStorage>,
    /// Who links to whom, and which tags each note has.
    pub index: Memo<Index>,
    /// The tree's rows as they are shown, folders unfolded or not.
    pub rows: Memo<Vec<Row>>,
    /// The open note, read for the preview and the outline.
    pub parsed: Memo<Parsed>,
    /// The note under the pointer in the graph.
    pub hovered: RwSignal<Option<u32>, LocalStorage>,
    pub graph: StoredValue<Option<FlowHandle<u32, ()>>, LocalStorage>,
    /// The tree, and the row it names to a screen reader while it keeps the focus.
    pub tree: NodeRef,
    pub tree_item: ActiveItem,
    /// The preview's scroll region, and its blocks by key, for scrolling to a heading.
    pub preview: NodeRef,
    pub blocks: StoredValue<HashMap<u64, NodeRef>, LocalStorage>,
    pub(super) next_id: StoredValue<u32, LocalStorage>,
    pub(super) save_timer: StoredValue<Option<TimeoutHandle>, LocalStorage>,
    pub(super) timers: StoredValue<Option<Timers>, LocalStorage>,
}

impl Kb {
    pub fn new() -> Self {
        let notes = RwSignal::new_local(
            data::NOTES
                .iter()
                .map(|&(id, folder, title, text)| Note {
                    id,
                    title: title.to_owned(),
                    folder,
                    doc: Document::new(text),
                })
                .collect::<Vec<_>>(),
        );
        let folders = RwSignal::new_local(
            data::FOLDERS
                .iter()
                .map(|&(id, name)| Folder {
                    id,
                    name: name.to_owned(),
                })
                .collect::<Vec<_>>(),
        );
        let edits = RwSignal::new_local(0_u64);
        let index = Memo::new(move |_| {
            edits.get();
            notes.with(|notes| Index::build(notes))
        });
        let expanded = RwSignal::new_local(vec![data::PROJECTS, data::TECHNIQUES]);
        let rows = Memo::new(move |_| {
            folders.with(|folders| {
                notes.with(|notes| expanded.with(|open| visible_rows(folders, notes, open)))
            })
        });
        let active = RwSignal::new_local(Some(data::OPENING));
        let parsed = Memo::new(move |_| {
            edits.get();
            let text = active
                .get()
                .and_then(|id| notes.with(|n| n.iter().find(|n| n.id == id).map(|n| n.doc.text())));
            text.map(|text| markdown::parse(&text)).unwrap_or_default()
        });
        let next_id = data::NOTES.iter().map(|n| n.0).max().unwrap_or(0) + 100;
        Self {
            notes,
            folders,
            expanded,
            cursor: RwSignal::new_local(Some(Entry::Note(data::OPENING))),
            renaming: RwSignal::new_local(None),
            tabs: RwSignal::new_local(data::OPEN_TABS.to_vec()),
            place: RwSignal::new_local(Place::Note(data::OPENING)),
            active,
            back: RwSignal::new_local(Vec::new()),
            forward: RwSignal::new_local(Vec::new()),
            split: RwSignal::new_local(true),
            side: RwSignal::new_local(Side::Outline),
            switcher: RwSignal::new_local(false),
            query: RwSignal::new_local(String::new()),
            edits,
            saved: RwSignal::new_local(true),
            editor: RwSignal::new_local(None),
            reveal: RwSignal::new_local(None),
            index,
            rows,
            parsed,
            hovered: RwSignal::new_local(None),
            graph: StoredValue::new_local(None),
            tree: NodeRef::new(),
            tree_item: ActiveItem::new(),
            preview: NodeRef::new(),
            blocks: StoredValue::new_local(HashMap::new()),
            next_id: StoredValue::new_local(next_id),
            save_timer: StoredValue::new_local(None),
            // Listeners run outside the window's scope, so the clock is taken while it is current.
            timers: StoredValue::new_local(Timers::current()),
        }
    }

    // ---- reading ---------------------------------------------------------------------------

    /// One field of a note, tracked.
    pub fn read<T>(self, id: u32, pick: impl Fn(&Note) -> T) -> Option<T> {
        self.notes
            .with(|notes| notes.iter().find(|n| n.id == id).map(pick))
    }

    pub fn read_untracked<T>(self, id: u32, pick: impl Fn(&Note) -> T) -> Option<T> {
        self.notes
            .with_untracked(|notes| notes.iter().find(|n| n.id == id).map(pick))
    }

    pub fn title(self, id: u32) -> String {
        self.read(id, |n| n.title.clone()).unwrap_or_default()
    }

    /// A note's text, tracked: it changes with every edit.
    pub fn text(self, id: u32) -> String {
        self.edits.get();
        self.read(id, |n| n.doc.text()).unwrap_or_default()
    }

    pub fn doc(self, id: u32) -> Option<Document> {
        self.read_untracked(id, |n| n.doc.clone())
    }

    /// The note a wiki link names, by title, ignoring case.
    pub fn resolve(self, title: &str) -> Option<u32> {
        self.notes.with(|notes| {
            notes
                .iter()
                .find(|n| n.title.eq_ignore_ascii_case(title))
                .map(|n| n.id)
        })
    }

    pub fn folder_name(self, id: u32) -> String {
        self.folders
            .with(|folders| folders.iter().find(|f| f.id == id).map(|f| f.name.clone()))
            .unwrap_or_default()
    }

    /// Where a note is, as the breadcrumb and the switcher say it: its folder's name, or none.
    pub fn location(self, id: u32) -> Option<String> {
        self.read(id, |n| n.folder)
            .flatten()
            .map(|f| self.folder_name(f))
    }

    pub fn note_count(self) -> usize {
        self.notes.with(Vec::len)
    }

    // ---- writing ---------------------------------------------------------------------------

    /// Hears that a note's text changed: everything that reads the text follows, and the
    /// "Saved" mark comes back a moment after the typing stops.
    pub fn edited(self) {
        self.edits.update(|n| *n += 1);
        self.saved.set(false);
        let Some(timers) = self.timers.with_value(Clone::clone) else {
            return;
        };
        let handle = timers.set_timeout(core::time::Duration::from_millis(900), move || {
            self.saved.set(true);
        });
        self.save_timer.set_value(Some(handle));
    }

    /// Ticks or unticks the task whose box has `at` between its brackets. The change goes into
    /// the note's own history, so Ctrl+Z in the editor takes it back.
    pub fn toggle_task(self, id: u32, at: usize, done: bool) {
        if let Some(doc) = self.doc(id) {
            let mark = if done { " " } else { "x" };
            if doc.apply(vec![(at..at + 1, mark.to_owned())]) {
                self.edited();
            }
        }
    }

    /// Opens the quick switcher, searching for `query`.
    pub fn open_switcher(self, query: &str) {
        self.query.set(query.to_owned());
        self.switcher.set(true);
    }

    pub fn toggle_split(self) {
        self.split.update(|on| *on = !*on);
    }
}
