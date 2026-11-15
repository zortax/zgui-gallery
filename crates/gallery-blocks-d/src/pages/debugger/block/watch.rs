use zgui::prelude::*;

#[derive(Clone, PartialEq, Debug)]
pub struct WatchItem {
    pub id: u32,
    pub expr: String,
}

/// The watch expressions, and the one being edited in place.
#[derive(Copy, Clone)]
pub struct Watch {
    pub items: RwSignal<Vec<WatchItem>, LocalStorage>,
    pub editing: RwSignal<Option<u32>, LocalStorage>,
    pub draft: RwSignal<String, LocalStorage>,
    pub selected: RwSignal<Option<u32>, LocalStorage>,
    next: StoredValue<u32, LocalStorage>,
    /// The list's scroll region, which keeps the selected expression in view.
    pub port: NodeRef,
}

impl Watch {
    pub fn new() -> Self {
        let items = ["env.vars[\"price\"] * env.vars[\"qty\"]", "b", "EVALS"]
            .iter()
            .enumerate()
            .map(|(n, e)| WatchItem {
                id: n as u32 + 1,
                expr: (*e).to_owned(),
            })
            .collect();
        Self {
            items: RwSignal::new_local(items),
            editing: RwSignal::new_local(None),
            draft: RwSignal::new_local(String::new()),
            selected: RwSignal::new_local(None),
            next: StoredValue::new_local(4),
            port: NodeRef::new(),
        }
    }

    pub fn expr(self, id: u32) -> String {
        self.items.with(|items| {
            items
                .iter()
                .find(|i| i.id == id)
                .map(|i| i.expr.clone())
                .unwrap_or_default()
        })
    }

    /// A new, empty expression at the end, open for typing.
    pub fn add(self) {
        self.commit();
        let id = self.next.get_value();
        self.next.set_value(id + 1);
        self.items.update(|items| {
            items.push(WatchItem {
                id,
                expr: String::new(),
            });
        });
        self.draft.set(String::new());
        self.editing.set(Some(id));
        self.selected.set(Some(id));
    }

    /// Watches `expr` without opening it for editing.
    pub fn add_expr(self, expr: &str) {
        let id = self.next.get_value();
        self.next.set_value(id + 1);
        self.items.update(|items| {
            items.push(WatchItem {
                id,
                expr: expr.to_owned(),
            });
        });
        self.selected.set(Some(id));
    }

    pub fn edit(self, id: u32) {
        self.commit();
        self.draft.set(self.expr(id));
        self.editing.set(Some(id));
        self.selected.set(Some(id));
    }

    /// Takes what was typed; an expression left empty goes away.
    pub fn commit(self) {
        let Some(id) = self.editing.get_untracked() else {
            return;
        };
        let text = self.draft.get_untracked().trim().to_owned();
        self.editing.set(None);
        if text.is_empty() {
            self.remove(id);
        } else {
            self.items.update(|items| {
                if let Some(item) = items.iter_mut().find(|i| i.id == id) {
                    item.expr = text;
                }
            });
        }
    }

    /// Leaves the expression as it was; a new one that never had text goes away.
    pub fn cancel(self) {
        let Some(id) = self.editing.get_untracked() else {
            return;
        };
        self.editing.set(None);
        if self.expr(id).is_empty() {
            self.remove(id);
        }
    }

    pub fn remove(self, id: u32) {
        self.items.update(|items| items.retain(|i| i.id != id));
        if self.selected.get_untracked() == Some(id) {
            self.selected.set(None);
        }
    }

    pub fn remove_all(self) {
        self.editing.set(None);
        self.items.set(Vec::new());
        self.selected.set(None);
    }
}
