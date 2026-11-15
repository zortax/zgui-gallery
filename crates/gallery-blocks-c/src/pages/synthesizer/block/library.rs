use zgui::prelude::*;

use super::data::{CATEGORIES, PRESETS, START};
use super::patch::Patch;
use super::synth::Synth;

/// The longest name the save dialog accepts.
pub const NAME_LIMIT: usize = 28;

/// One preset in the browser: a factory one, or one saved in this session.
#[derive(Clone, PartialEq, Debug)]
pub struct Entry {
    pub id: u32,
    pub name: String,
    pub category: &'static str,
    pub user: bool,
    pub patch: Patch,
}

/// The preset browser's list, which preset is loaded, and the patch it loaded, so the browser
/// can tell when the sound has been changed since.
#[derive(Copy, Clone)]
pub struct Library {
    /// Grouped by category, in menu order.
    pub entries: RwSignal<Vec<Entry>, LocalStorage>,
    pub current: RwSignal<u32, LocalStorage>,
    pub loaded: RwSignal<Patch, LocalStorage>,
    /// Whether the save-as dialog is open.
    pub saving: RwSignal<bool, LocalStorage>,
    next_id: StoredValue<u32, LocalStorage>,
}

impl Library {
    pub fn new() -> Self {
        let entries: Vec<Entry> = CATEGORIES
            .iter()
            .flat_map(|category| PRESETS.iter().filter(move |p| p.category == *category))
            .enumerate()
            .map(|(at, preset)| Entry {
                id: at as u32 + 1,
                name: preset.name.to_owned(),
                category: preset.category,
                user: false,
                patch: Patch::from_preset(preset),
            })
            .collect();
        let start = entries
            .iter()
            .find(|e| e.name == START)
            .unwrap_or(&entries[0]);
        Self {
            current: RwSignal::new_local(start.id),
            loaded: RwSignal::new_local(start.patch.clone()),
            saving: RwSignal::new_local(false),
            next_id: StoredValue::new_local(entries.len() as u32 + 1),
            entries: RwSignal::new_local(entries),
        }
    }

    pub fn entry(self, id: u32) -> Option<Entry> {
        self.entries
            .with(|list| list.iter().find(|e| e.id == id).cloned())
    }

    /// What is wrong with a name for a new preset, if anything.
    pub fn problem(self, name: &str, category: &str) -> Option<String> {
        let name = name.trim();
        if name.is_empty() {
            return Some("Give the preset a name.".to_owned());
        }
        if name.chars().count() > NAME_LIMIT {
            return Some(format!("Keep the name to {NAME_LIMIT} characters."));
        }
        let taken = self.entries.with(|list| {
            list.iter()
                .any(|e| e.category == category && e.name.eq_ignore_ascii_case(name))
        });
        taken.then(|| format!("{category} already has a preset called “{name}”."))
    }
}

impl Synth {
    /// Loads a preset into every control.
    pub fn choose(self, id: u32) {
        let Some(entry) = self.library.entry(id) else {
            return;
        };
        self.sound.load(&entry.patch);
        self.library.loaded.set(entry.patch);
        self.library.current.set(id);
    }

    /// Loads the preset before or after the current one, around the ends of the list.
    pub fn step_preset(self, by: isize) {
        let ids: Vec<u32> = self
            .library
            .entries
            .with(|list| list.iter().map(|e| e.id).collect());
        let current = self.library.current.get_untracked();
        let at = ids.iter().position(|id| *id == current).unwrap_or(0) as isize;
        let next = (at + by).rem_euclid(ids.len() as isize) as usize;
        self.choose(ids[next]);
    }

    /// Whether the sound differs from the preset as it was loaded.
    pub fn modified(self) -> bool {
        self.library
            .loaded
            .with(|loaded| *loaded != self.sound.capture())
    }

    /// Saves the sound as a new preset at the end of its category, and makes it the current one.
    pub fn save_as(self, name: &str, category: &'static str) -> bool {
        if self.library.problem(name, category).is_some() {
            return false;
        }
        let id = self.library.next_id.get_value();
        self.library.next_id.set_value(id + 1);
        let patch = self.sound.capture();
        let entry = Entry {
            id,
            name: name.trim().to_owned(),
            category,
            user: true,
            patch: patch.clone(),
        };
        self.library.entries.update(|list| {
            let after = list.iter().rposition(|e| e.category == category);
            list.insert(after.map_or(list.len(), |at| at + 1), entry);
        });
        self.library.loaded.set(patch);
        self.library.current.set(id);
        true
    }
}
