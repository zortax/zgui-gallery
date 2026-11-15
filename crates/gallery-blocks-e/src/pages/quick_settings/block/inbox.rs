use zgui::prelude::*;

use super::data::{App, NOTES};

/// The height of an app's heading and of a notification, in CSS pixels, as `block.css` sets
/// them. Both are placed at sums of these, which is what lets them slide.
pub const HEADING: f32 = 26.0;
pub const ROW: f32 = 64.0;
/// The space between two apps' groups.
const GAP: f32 = 6.0;

/// The notifications, grouped by the app that sent them. Every notification stays mounted;
/// dismissing one only takes it out of the layout, so the ones under it slide up.
#[derive(Copy, Clone)]
pub struct Inbox {
    pub dismissed: RwSignal<Vec<bool>, LocalStorage>,
}

/// Something in the list a person can dismiss: an app's heading, which takes all of its
/// notifications, or one notification.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Item {
    Heading(App),
    Note(usize),
}

/// Where everything in the list sits, worked out in one pass over the notifications.
pub struct Layout {
    pub rows: Vec<Option<f32>>,
    pub headings: Vec<Option<f32>>,
    pub height: f32,
}

impl Inbox {
    pub fn new() -> Self {
        Self {
            dismissed: RwSignal::new_local(vec![false; NOTES.len()]),
        }
    }

    pub fn layout(self) -> Layout {
        self.dismissed.with(|dismissed| {
            let mut y = 0.0;
            let mut rows = vec![None; NOTES.len()];
            let mut headings = vec![None; App::ALL.len()];
            for (slot, app) in App::ALL.iter().enumerate() {
                let mine: Vec<usize> = (0..NOTES.len())
                    .filter(|i| NOTES[*i].app == *app && !dismissed[*i])
                    .collect();
                if mine.is_empty() {
                    continue;
                }
                if y > 0.0 {
                    y += GAP;
                }
                headings[slot] = Some(y);
                y += HEADING;
                for index in mine {
                    rows[index] = Some(y);
                    y += ROW;
                }
            }
            Layout {
                rows,
                headings,
                height: y,
            }
        })
    }

    pub fn count(self) -> usize {
        self.dismissed
            .with(|d| d.iter().filter(|gone| !**gone).count())
    }

    /// How many of one app's notifications are left.
    pub fn count_of(self, app: App) -> usize {
        self.dismissed.with(|d| {
            (0..NOTES.len())
                .filter(|i| NOTES[*i].app == app && !d[*i])
                .count()
        })
    }

    /// The items in the list, top to bottom.
    fn items(self) -> Vec<Item> {
        self.dismissed.with_untracked(|dismissed| {
            let mut items = Vec::new();
            for app in App::ALL {
                let mine = (0..NOTES.len()).filter(|i| NOTES[*i].app == app && !dismissed[*i]);
                let first = items.len();
                items.extend(mine.map(Item::Note));
                if items.len() > first {
                    items.insert(first, Item::Heading(app));
                }
            }
            items
        })
    }

    /// Dismisses an item, and answers which item should have the focus now that it is gone:
    /// the one that followed it, or the one before it at the end of the list.
    pub fn dismiss(self, item: Item) -> Option<Item> {
        let before = self.items();
        self.dismissed.update(|d| {
            for (index, note) in NOTES.iter().enumerate() {
                if item == Item::Note(index) || item == Item::Heading(note.app) {
                    d[index] = true;
                }
            }
        });
        let after = self.items();
        let at = before.iter().position(|it| *it == item)?;
        let left = |it: &&Item| after.contains(it);
        before[at + 1..]
            .iter()
            .find(left)
            .or_else(|| before[..at].iter().rev().find(left))
            .copied()
    }

    pub fn clear(self) {
        self.dismissed
            .update(|d| d.iter_mut().for_each(|gone| *gone = true));
    }
}
