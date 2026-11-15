use zgui::prelude::*;

use super::data::{CURRENT, DOCUMENTS};
use super::dialogs::Dialogs;
use super::kind::Kind;

/// The "Save changes?" alert: which unsaved documents are ticked to be saved on the way out.
#[derive(Copy, Clone)]
pub struct Unsaved {
    /// One tick per document, by index into `DOCUMENTS`.
    pub ticked: RwSignal<Vec<bool>, LocalStorage>,
}

impl Unsaved {
    pub fn new() -> Self {
        Self {
            ticked: RwSignal::new_local(vec![true; DOCUMENTS.len()]),
        }
    }

    /// Every unsaved document starts ticked.
    pub fn reset(self) {
        self.ticked.set(vec![true; DOCUMENTS.len()]);
    }

    pub fn toggle(self, document: usize) {
        self.ticked
            .update(|ticked| ticked[document] = !ticked[document]);
    }
}

/// The documents the alert asks about: the current one for Close, every unsaved one for Quit.
pub fn asked_about(kind: Kind) -> Vec<usize> {
    match kind {
        Kind::Close => vec![CURRENT],
        _ => (0..DOCUMENTS.len())
            .filter(|&i| DOCUMENTS[i].unsaved_for.is_some())
            .collect(),
    }
}

/// The alert's answers.
impl Dialogs {
    /// The documents Save would save: for Quit, the ticked ones.
    pub fn to_save(self, kind: Kind) -> Vec<usize> {
        let ticked = self.unsaved.ticked.get();
        asked_about(kind)
            .into_iter()
            .filter(|&i| kind == Kind::Close || ticked[i])
            .collect()
    }

    pub fn save_and_close(self, kind: Kind) {
        let saving = self.to_save(kind);
        if saving.is_empty() {
            return;
        }
        self.dirty.update(|dirty| {
            for &i in &saving {
                dirty[i] = false;
            }
        });
        let what = match saving.as_slice() {
            [one] => DOCUMENTS[*one].name.to_owned(),
            many => format!("{} documents", many.len()),
        };
        let then = if kind == Kind::Close {
            "closed"
        } else {
            "quit"
        };
        self.finish(format!("Saved {what}, then {then}"));
    }

    pub fn discard(self, kind: Kind) {
        let message = match kind {
            Kind::Close => format!("Closed {} without saving", DOCUMENTS[CURRENT].name),
            _ => format!("Quit without saving {} documents", asked_about(kind).len()),
        };
        self.finish(message);
    }
}
