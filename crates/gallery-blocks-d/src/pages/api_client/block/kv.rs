use zgui::prelude::*;

/// One line of a key/value grid. The text of an unchecked line is kept but not sent.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Pair {
    pub enabled: bool,
    pub key: String,
    pub value: String,
    pub note: String,
}

impl Pair {
    pub fn new(enabled: bool, key: &str, value: &str, note: &str) -> Self {
        Self {
            enabled,
            key: key.to_owned(),
            value: value.to_owned(),
            note: note.to_owned(),
        }
    }

    fn is_blank(&self) -> bool {
        self.key.is_empty() && self.value.is_empty() && self.note.is_empty()
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Row {
    pub id: u32,
    pub pair: Pair,
}

/// Which field of a row an edit is about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Field {
    Key,
    Value,
    Note,
}

/// The height of a grid row in CSS pixels. Rows are placed at `index × KV_ROW`.
pub const KV_ROW: f32 = 34.0;

/// The lines of a Params or Headers grid.
///
/// The last line is always an empty one: typing into it makes it a real line and adds a new
/// empty one under it, so adding is just typing. A removed line leaves `rows` at once, so the
/// lines under it slide up, and stays in `mounted` while it fades out.
#[derive(Clone, Copy)]
pub struct KvList {
    pub rows: RwSignal<Vec<Row>, LocalStorage>,
    pub mounted: RwSignal<Vec<u32>, LocalStorage>,
    next: StoredValue<u32, LocalStorage>,
}

impl KvList {
    pub fn new(pairs: Vec<Pair>) -> Self {
        let list = Self {
            rows: RwSignal::new_local(Vec::new()),
            mounted: RwSignal::new_local(Vec::new()),
            next: StoredValue::new_local(1),
        };
        list.set_pairs(pairs);
        list
    }

    fn fresh(self, pair: Pair) -> Row {
        let id = self.next.get_value();
        self.next.set_value(id + 1);
        Row { id, pair }
    }

    /// The lines that count: everything but the trailing empty one and lines left empty.
    pub fn pairs(self) -> Vec<Pair> {
        self.rows.with(|rows| {
            rows.iter()
                .map(|r| r.pair.clone())
                .filter(|p| !p.is_blank())
                .collect()
        })
    }

    /// The enabled lines with a name, as they go out.
    pub fn sent(self) -> Vec<(String, String)> {
        self.pairs()
            .into_iter()
            .filter(|p| p.enabled && !p.key.is_empty())
            .map(|p| (p.key, p.value))
            .collect()
    }

    /// Replaces every line, as a restore from the history does.
    pub fn set_pairs(self, pairs: Vec<Pair>) {
        let mut rows: Vec<Row> = pairs.into_iter().map(|p| self.fresh(p)).collect();
        rows.push(self.fresh(Pair::new(true, "", "", "")));
        self.mounted.set(rows.iter().map(|r| r.id).collect());
        self.rows.set(rows);
    }

    pub fn row(self, id: u32) -> Option<Row> {
        self.rows
            .with(|rows| rows.iter().find(|r| r.id == id).cloned())
    }

    /// Where line `id` sits now. Tracked.
    pub fn index(self, id: u32) -> Option<usize> {
        self.rows.with(|rows| rows.iter().position(|r| r.id == id))
    }

    pub fn count(self) -> usize {
        self.rows.with(Vec::len)
    }

    /// Whether `id` is the empty line at the end. Tracked.
    pub fn is_trailing(self, id: u32) -> bool {
        self.rows
            .with(|rows| rows.last().is_some_and(|r| r.id == id))
    }

    /// Writes one field. Typing into the trailing line makes it real and adds the next one.
    pub fn write(self, id: u32, field: Field, text: String) {
        self.edit(id, |pair| match field {
            Field::Key => pair.key = text,
            Field::Value => pair.value = text,
            Field::Note => pair.note = text,
        });
    }

    pub fn toggle(self, id: u32, enabled: bool) {
        self.edit(id, |pair| pair.enabled = enabled);
    }

    fn edit(self, id: u32, change: impl FnOnce(&mut Pair)) {
        let mut grown = None;
        self.rows.update(|rows| {
            let Some(at) = rows.iter().position(|r| r.id == id) else {
                return;
            };
            change(&mut rows[at].pair);
            if at + 1 == rows.len() && !rows[at].pair.is_blank() {
                let row = self.fresh(Pair::new(true, "", "", ""));
                grown = Some(row.id);
                rows.push(row);
            }
        });
        if let Some(id) = grown {
            self.mounted.update(|m| m.push(id));
        }
    }

    /// Takes line `id` out. The trailing line cannot go.
    pub fn remove(self, id: u32) {
        self.rows.update(|rows| {
            if rows.last().is_some_and(|r| r.id != id) {
                rows.retain(|r| r.id != id);
            }
        });
    }

    /// Line `id` has finished fading out.
    pub fn gone(self, id: u32) {
        let present = self
            .rows
            .with_untracked(|rows| rows.iter().any(|r| r.id == id));
        if !present {
            self.mounted.update(|m| m.retain(|m| *m != id));
        }
    }

    /// Makes the enabled lines say `pairs`, in order, as typing a query into the URL does.
    ///
    /// The lines that still match at the start and at the end stay as they are; the ones
    /// between are rewritten in place where they can be, so their identity, description and
    /// focus survive, and the rest are removed or inserted where the query has them.
    pub fn sync_enabled(self, pairs: &[(String, String)]) {
        if self.sent() == pairs {
            return;
        }
        let mut grew = false;
        self.rows.update(|rows| {
            let live: Vec<usize> = (0..rows.len() - 1)
                .filter(|&i| rows[i].pair.enabled && !rows[i].pair.key.is_empty())
                .collect();
            let same = |i: usize, (k, v): &(String, String)| {
                rows[i].pair.key == *k && rows[i].pair.value == *v
            };
            let head = live
                .iter()
                .zip(pairs)
                .take_while(|(i, p)| same(**i, p))
                .count();
            let tail = live[head..]
                .iter()
                .rev()
                .zip(pairs[head..].iter().rev())
                .take_while(|(i, p)| same(**i, p))
                .count();
            let old = &live[head..live.len() - tail];
            let new = &pairs[head..pairs.len() - tail];
            for (&i, (k, v)) in old.iter().zip(new) {
                rows[i].pair.key.clone_from(k);
                rows[i].pair.value.clone_from(v);
            }
            for &i in old.iter().skip(new.len()).rev() {
                rows.remove(i);
            }
            if new.len() > old.len() {
                let at = old
                    .last()
                    .or(head.checked_sub(1).map(|h| &live[h]))
                    .map_or_else(
                        || live.get(head).copied().unwrap_or(rows.len() - 1),
                        |i| i + 1,
                    );
                for (offset, (k, v)) in new[old.len()..].iter().enumerate() {
                    let row = self.fresh(Pair::new(true, k, v, ""));
                    grew = true;
                    rows.insert(at + offset, row);
                }
            }
        });
        if grew {
            // In the order of the lines, so Tab walks them top to bottom; lines still fading
            // out stay mounted after them.
            let order: Vec<u32> = self
                .rows
                .with_untracked(|r| r.iter().map(|r| r.id).collect());
            self.mounted.update(|m| {
                m.retain(|id| !order.contains(id));
                m.splice(0..0, order);
            });
        }
    }
}
