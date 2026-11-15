//! Questions about the home folder: what a place lists, the path to it, what a typed path names.

use super::files::{ENTRIES, FOLDERS, Place};

/// Every entry a place lists, by index into `ENTRIES`, in no particular order.
pub fn entries_in(place: Place) -> Vec<usize> {
    (0..ENTRIES.len())
        .filter(|&i| match place {
            Place::Recent => ENTRIES[i].recent,
            Place::Folder(folder) => ENTRIES[i].parent == folder,
        })
        .collect()
}

/// How many entries a folder holds, which is what the Size column says of it.
pub fn item_count(folder: usize) -> usize {
    ENTRIES.iter().filter(|e| e.parent == folder).count()
}

/// The folders from the top of a place's tree down to it, for the path bar.
pub fn crumbs(place: Place) -> Vec<Place> {
    let Place::Folder(mut folder) = place else {
        return vec![Place::Recent];
    };
    let mut chain = vec![Place::Folder(folder)];
    while let Some(parent) = FOLDERS[folder].parent {
        chain.push(Place::Folder(parent));
        folder = parent;
    }
    chain.reverse();
    chain
}

pub fn name_of(place: Place) -> &'static str {
    match place {
        Place::Recent => "Recent",
        Place::Folder(folder) => FOLDERS[folder].name,
    }
}

/// How the location field writes a place: a folder path with its trailing slash.
pub fn path_of(place: Place) -> String {
    match place {
        Place::Recent => "recent:///".to_owned(),
        Place::Folder(folder) => format!("{}/", FOLDERS[folder].path),
    }
}

/// The folder an entry is in, written as a path.
pub fn location_of(entry: usize) -> &'static str {
    FOLDERS[ENTRIES[entry].parent].path
}

/// The folder above a place, if there is one.
pub fn parent_of(place: Place) -> Option<Place> {
    match place {
        Place::Recent => None,
        Place::Folder(folder) => FOLDERS[folder].parent.map(Place::Folder),
    }
}

/// What a typed location names.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Found {
    Folder(usize),
    /// A file, and the folder it is in.
    File(usize, usize),
}

/// Reads a typed location: a folder, or a file in one. `/home/maya` is the same as `~`, a
/// trailing slash is optional, and names are matched without regard to case.
pub fn find(typed: &str) -> Option<Found> {
    let typed = typed.trim();
    let typed = typed
        .strip_prefix("/home/maya")
        .map_or_else(|| typed.to_owned(), |rest| format!("~{rest}"));
    let typed = typed.trim_end_matches('/');
    let typed = if typed.is_empty() { "~" } else { typed };
    if let Some(folder) = FOLDERS
        .iter()
        .position(|f| f.path.eq_ignore_ascii_case(typed))
    {
        return Some(Found::Folder(folder));
    }
    let (dir, name) = typed.rsplit_once('/')?;
    let folder = FOLDERS
        .iter()
        .position(|f| f.path.eq_ignore_ascii_case(dir))?;
    let entry = ENTRIES
        .iter()
        .position(|e| e.parent == folder && e.name.eq_ignore_ascii_case(name))?;
    Some(Found::File(folder, entry))
}
