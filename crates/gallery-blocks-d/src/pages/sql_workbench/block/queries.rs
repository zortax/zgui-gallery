use zgui::prelude::*;
use zgui_editor::{Document, EditorHandle};

use super::data::QUERY_FILES;

/// One query console: its file name, its text and the revision last saved.
#[derive(Clone)]
pub struct QueryTab {
    pub id: u32,
    pub title: String,
    pub document: Document,
    pub saved: RwSignal<u64, LocalStorage>,
}

/// The open consoles and the editors over them.
///
/// Each console owns a `Document`, which keeps its text and its undo history. An editor
/// registers its handle here when it is ready, so a run, an insert from the explorer and the
/// status bar's caret all reach the editor of the active console.
#[derive(Copy, Clone)]
pub struct Queries {
    pub tabs: RwSignal<Vec<QueryTab>, LocalStorage>,
    pub active: RwSignal<u32, LocalStorage>,
    editors: RwSignal<Vec<(u32, EditorHandle)>, LocalStorage>,
    /// Bumped by every edit and every save, for whatever shows unsaved changes.
    pub edits: RwSignal<u64, LocalStorage>,
    next: StoredValue<u32, LocalStorage>,
}

impl Queries {
    pub fn new() -> Self {
        let tabs = QUERY_FILES
            .iter()
            .enumerate()
            .map(|(i, (title, text, dirty))| {
                let document = Document::new(text);
                let saved = if *dirty {
                    u64::MAX
                } else {
                    document.revision()
                };
                QueryTab {
                    id: i as u32 + 1,
                    title: (*title).to_owned(),
                    document,
                    saved: RwSignal::new_local(saved),
                }
            })
            .collect::<Vec<_>>();
        Self {
            next: StoredValue::new_local(tabs.len() as u32 + 1),
            tabs: RwSignal::new_local(tabs),
            active: RwSignal::new_local(1),
            editors: RwSignal::new_local(Vec::new()),
            edits: RwSignal::new_local(0),
        }
    }

    pub fn tab(self, id: u32) -> Option<QueryTab> {
        self.tabs
            .with(|tabs| tabs.iter().find(|t| t.id == id).cloned())
    }

    /// The editor over console `id`, while one is mounted. Tracked.
    pub fn editor(self, id: u32) -> Option<EditorHandle> {
        self.editors
            .with(|e| e.iter().find(|(tab, _)| *tab == id).map(|(_, h)| h.clone()))
    }

    /// The editor over console `id`, untracked.
    pub fn editor_untracked(self, id: u32) -> Option<EditorHandle> {
        self.editors
            .with_untracked(|e| e.iter().find(|(tab, _)| *tab == id).map(|(_, h)| h.clone()))
    }

    /// The editor of the active console, untracked.
    pub fn active_editor(self) -> Option<EditorHandle> {
        self.editor_untracked(self.active.get_untracked())
    }

    pub fn register(self, id: u32, editor: EditorHandle) {
        self.editors.update(|e| {
            e.retain(|(tab, _)| *tab != id);
            e.push((id, editor));
        });
    }

    pub fn unregister(self, id: u32) {
        self.editors.update(|e| e.retain(|(tab, _)| *tab != id));
    }

    /// Whether console `id` has unsaved changes. Tracks edits and saves.
    pub fn is_dirty(self, id: u32) -> bool {
        self.edits.get();
        self.tab(id)
            .is_some_and(|t| t.document.revision() != t.saved.get())
    }

    pub fn save(self, id: u32) {
        if let Some(tab) = self.tab(id) {
            tab.saved.set(tab.document.revision());
            self.edits.update(|n| *n += 1);
        }
    }

    /// Opens a new console with `text` and makes it the active one.
    pub fn open(self, title: String, text: &str) -> u32 {
        let id = self.next.get_value();
        self.next.set_value(id + 1);
        let document = Document::new(text);
        let saved = RwSignal::new_local(document.revision());
        self.tabs.update(|tabs| {
            tabs.push(QueryTab {
                id,
                title,
                document,
                saved,
            });
        });
        self.active.set(id);
        id
    }

    /// The console with this title, if one is open.
    pub fn find(self, title: &str) -> Option<u32> {
        self.tabs
            .with_untracked(|tabs| tabs.iter().find(|t| t.title == title).map(|t| t.id))
    }

    /// A new, empty console, named after the first free number.
    pub fn new_console(self) {
        let taken = |n: u32| self.find(&format!("console_{n}.sql")).is_some();
        let n = (1..).find(|n| !taken(*n)).unwrap_or(1);
        self.open(format!("console_{n}.sql"), "");
    }

    /// Closes console `id`; the last console stays open.
    pub fn close(self, id: u32) {
        let mut next = None;
        self.tabs.update(|tabs| {
            if tabs.len() < 2 {
                return;
            }
            if let Some(at) = tabs.iter().position(|t| t.id == id) {
                tabs.remove(at);
                next = tabs.get(at.min(tabs.len() - 1)).map(|t| t.id);
            }
        });
        if let Some(next) = next.filter(|_| self.active.get_untracked() == id) {
            self.active.set(next);
        }
    }
}
