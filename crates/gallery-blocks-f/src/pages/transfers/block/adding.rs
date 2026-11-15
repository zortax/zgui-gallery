use zgui::prelude::*;

use super::client::Client;
use super::draft::{Draft, parse};

/// The Add dialog's state: what was pasted, the category and whether to start at once.
#[derive(Copy, Clone)]
pub struct Adding {
    pub open: RwSignal<bool, LocalStorage>,
    pub text: RwSignal<String, LocalStorage>,
    /// `auto`, or the index of a category in [`CATEGORIES`](super::data::CATEGORIES).
    pub category: RwSignal<String, LocalStorage>,
    pub start: RwSignal<bool, LocalStorage>,
}

impl Adding {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new_local(false),
            text: RwSignal::new_local(String::new()),
            category: RwSignal::new_local("auto".to_owned()),
            start: RwSignal::new_local(true),
        }
    }

    /// Opens the dialog empty.
    pub fn begin(self) {
        self.text.set(String::new());
        self.category.set("auto".to_owned());
        self.start.set(true);
        self.open.set(true);
    }
}

impl Client {
    /// What the Add dialog's text says, read again whenever the text or the list changes.
    pub fn draft(self) -> Result<Option<Draft>, String> {
        let text = self.adding.text.get();
        self.swarm.with(|s| parse(&text, s))
    }

    /// Adds what the dialog describes, selects it and closes the dialog. Returns its name.
    pub fn add(self) -> Option<String> {
        let draft = self
            .swarm
            .with_untracked(|s| parse(&self.adding.text.get_untracked(), s).ok().flatten())?;
        let name = draft.name.clone();
        let spec = draft.into_spec(&self.adding.category.get_untracked());
        let start = self.adding.start.get_untracked();
        let mut id = 0;
        self.act(|s| id = s.add(spec, start));
        self.selected.set(Some(id));
        self.adding.open.set(false);
        Some(name)
    }
}
