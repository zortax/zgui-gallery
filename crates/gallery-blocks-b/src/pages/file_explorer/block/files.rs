use zgui::prelude::*;

use super::data::{Entry, Kind};

/// How the open folder is shown.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Layout {
    Grid,
    List,
}

/// The explorer's state: every entry, where we are, what is selected and how it is shown.
/// Every field is a signal handle, so `Files` is `Copy` and travels into listeners and menus.
#[derive(Copy, Clone)]
pub struct Files {
    pub entries: RwSignal<Vec<Entry>, LocalStorage>,
    pub current: RwSignal<u32, LocalStorage>,
    pub selected: RwSignal<Option<u32>, LocalStorage>,
    pub renaming: RwSignal<Option<u32>, LocalStorage>,
    pub layout: RwSignal<Layout, LocalStorage>,
    pub query: RwSignal<String, LocalStorage>,
    /// Folders visited, and where in that list we are, for back and forward.
    history: RwSignal<(Vec<u32>, usize), LocalStorage>,
}

impl Files {
    pub fn new(entries: Vec<Entry>, start: u32) -> Self {
        Self {
            entries: RwSignal::new_local(entries),
            current: RwSignal::new_local(start),
            selected: RwSignal::new_local(None),
            renaming: RwSignal::new_local(None),
            layout: RwSignal::new_local(Layout::Grid),
            query: RwSignal::new_local(String::new()),
            history: RwSignal::new_local((vec![start], 0)),
        }
    }

    pub fn entry(self, id: u32) -> Option<Entry> {
        self.entries
            .with(|all| all.iter().find(|e| e.id == id).cloned())
    }

    /// What a folder holds, folders first, then by name.
    pub fn children(self, folder: u32) -> Vec<Entry> {
        self.entries.with(|all| {
            let mut out: Vec<Entry> = all
                .iter()
                .filter(|e| e.parent == Some(folder))
                .cloned()
                .collect();
            out.sort_by(|a, b| {
                b.is_folder()
                    .cmp(&a.is_folder())
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            });
            out
        })
    }

    pub fn subfolders(self, folder: u32) -> Vec<Entry> {
        self.children(folder)
            .into_iter()
            .filter(Entry::is_folder)
            .collect()
    }

    /// What the open folder shows: its children that match the search.
    pub fn visible(self) -> Vec<Entry> {
        let query = self.query.get().trim().to_lowercase();
        self.children(self.current.get())
            .into_iter()
            .filter(|e| query.is_empty() || e.name.to_lowercase().contains(&query))
            .collect()
    }

    /// The folders from the root down to `id`.
    pub fn path(self, id: u32) -> Vec<Entry> {
        let mut path = Vec::new();
        let mut next = Some(id);
        while let Some(id) = next {
            let Some(entry) = self.entry(id) else { break };
            next = entry.parent;
            path.push(entry);
        }
        path.reverse();
        path
    }

    /// A file's size, or everything a folder holds added up.
    pub fn size_of(self, id: u32) -> u64 {
        self.entries.with(|all| total(all, id))
    }

    /// Opens a folder, remembering it for back and forward.
    pub fn open(self, folder: u32) {
        if self.current.get_untracked() == folder {
            return;
        }
        self.history.update(|(visited, at)| {
            visited.truncate(*at + 1);
            visited.push(folder);
            *at = visited.len() - 1;
        });
        self.go(folder);
    }

    /// Opens a folder, or selects a file.
    pub fn activate(self, id: u32) {
        match self.entry(id) {
            Some(entry) if entry.is_folder() => self.open(id),
            Some(_) => self.selected.set(Some(id)),
            None => {}
        }
    }

    pub fn can_go(self, by: isize) -> bool {
        self.history.with(|(visited, at)| {
            at.checked_add_signed(by)
                .is_some_and(|to| to < visited.len())
        })
    }

    /// Steps back (`-1`) or forward (`1`) through the visited folders.
    pub fn step(self, by: isize) {
        let target = self.history.with_untracked(|(visited, at)| {
            at.checked_add_signed(by)
                .and_then(|to| visited.get(to).map(|id| (to, *id)))
        });
        if let Some((to, id)) = target {
            self.history.update(|(_, at)| *at = to);
            self.go(id);
        }
    }

    pub fn up(self) {
        if let Some(parent) = self
            .entry(self.current.get_untracked())
            .and_then(|e| e.parent)
        {
            self.open(parent);
        }
    }

    pub fn rename(self, id: u32, name: String) {
        let name = name.trim().to_owned();
        if !name.is_empty() {
            self.entries.update(|all| {
                if let Some(entry) = all.iter_mut().find(|e| e.id == id) {
                    entry.name = name;
                }
            });
        }
        self.renaming.set(None);
    }

    /// Copies an entry next to itself as "name copy.ext". Folders are copied empty.
    pub fn duplicate(self, id: u32) {
        self.entries.update(|all| {
            let Some(source) = all.iter().find(|e| e.id == id).cloned() else {
                return;
            };
            let next = all.iter().map(|e| e.id).max().unwrap_or(0) + 1;
            let name = match source.name.rsplit_once('.') {
                Some((stem, ext)) if source.kind != Kind::Folder => format!("{stem} copy.{ext}"),
                _ => format!("{} copy", source.name),
            };
            all.push(Entry {
                id: next,
                name,
                modified: "Just now",
                ..source
            });
            self.selected.set(Some(next));
        });
    }

    /// Deletes an entry and everything inside it.
    pub fn delete(self, id: u32) {
        self.entries.update(|all| {
            let mut doomed = vec![id];
            let mut index = 0;
            while index < doomed.len() {
                let parent = doomed[index];
                doomed.extend(
                    all.iter()
                        .filter(|e| e.parent == Some(parent))
                        .map(|e| e.id),
                );
                index += 1;
            }
            all.retain(|e| !doomed.contains(&e.id));
        });
        if self.selected.get_untracked() == Some(id) {
            self.selected.set(None);
        }
    }

    fn go(self, folder: u32) {
        self.current.set(folder);
        self.selected.set(None);
        self.renaming.set(None);
        self.query.set(String::new());
    }
}

fn total(all: &[Entry], id: u32) -> u64 {
    let own = all.iter().find(|e| e.id == id).map_or(0, |e| e.size);
    own + all
        .iter()
        .filter(|e| e.parent == Some(id))
        .map(|e| total(all, e.id))
        .sum::<u64>()
}
