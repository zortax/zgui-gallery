use zgui::prelude::*;

use super::audit::audit;
use super::data::FieldKind;
use super::item::Draft;
use super::vault::Vault;

/// Editing an item: a draft of its values, saved back or thrown away.
impl Vault {
    pub fn begin_edit(self) {
        let Some(index) = self.selected.get_untracked() else {
            return;
        };
        if self.editing.get_untracked() {
            return;
        }
        let draft = self.items.with_untracked(|items| Draft::of(&items[index]));
        self.draft.set(draft);
        self.editing.set(true);
    }

    pub fn cancel_edit(self) {
        if self.editing.get_untracked() {
            self.editing.set(false);
        }
    }

    /// Writes the draft back into the item. A changed password resets its age, and Watchtower
    /// looks at every item again.
    pub fn save(self) {
        let Some(index) = self.selected.get_untracked() else {
            return;
        };
        if !self.editing.get_untracked() {
            return;
        }
        let draft = self.draft.get_untracked();
        self.items.update(|items| {
            let item = &mut items[index];
            if let Some(field) = item.field(FieldKind::Password)
                && item.values[field] != draft.values[field]
            {
                item.changed = "Today".to_owned();
                item.age = 0;
            }
            item.title = if draft.title.trim().is_empty() {
                item.spec().title.to_owned()
            } else {
                draft.title.trim().to_owned()
            };
            item.values = draft.values;
            item.notes = draft.notes;
            item.modified = "Today".to_owned();
        });
        self.reports
            .set(self.items.with_untracked(|items| audit(items)));
        self.editing.set(false);
        self.arrange();
    }

    pub fn edit_title(self, title: String) {
        self.draft.update(|d| d.title = title);
    }

    pub fn edit_value(self, field: usize, value: String) {
        self.draft.update(|d| {
            if let Some(slot) = d.values.get_mut(field) {
                *slot = value;
            }
        });
    }

    pub fn edit_notes(self, notes: String) {
        self.draft.update(|d| d.notes = notes);
    }

    /// The draft value of a field while editing, the saved one otherwise.
    pub fn shown_value(self, index: usize, field: usize) -> String {
        if self.editing.get() && self.selected.get() == Some(index) {
            self.draft
                .with(|d| d.values.get(field).cloned().unwrap_or_default())
        } else {
            self.with_item(index, |item| item.values[field].clone())
        }
    }

    /// Whether the selected item has a password the generator can fill.
    pub fn can_use_generated(self) -> bool {
        self.selected.get().is_some_and(|index| {
            self.with_item(index, |item| item.field(FieldKind::Password).is_some())
        })
    }

    /// Puts the generator's password into the selected item's password field, in edit mode,
    /// and shows it in clear so the user sees what will be saved.
    pub fn use_generated(self) {
        let Some(index) = self.selected.get_untracked() else {
            return;
        };
        let Some(field) = self
            .items
            .with_untracked(|items| items[index].field(FieldKind::Password))
        else {
            return;
        };
        self.begin_edit();
        self.edit_value(field, self.generator.current());
        if !self.revealed.with_untracked(|r| r.contains(&field)) {
            self.toggle_revealed(field);
        }
    }
}
