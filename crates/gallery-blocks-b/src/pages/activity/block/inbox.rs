use zgui::prelude::*;

use super::data::{Activity, Day, Kind};

/// The three tabs of the feed.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Tab {
    All,
    Mentions,
    Following,
}

impl Tab {
    pub const fn key(self) -> &'static str {
        match self {
            Tab::All => "all",
            Tab::Mentions => "mentions",
            Tab::Following => "following",
        }
    }

    fn includes(self, activity: &Activity) -> bool {
        match self {
            Tab::All => true,
            Tab::Mentions => activity.kind == Kind::Mention,
            Tab::Following => activity.following,
        }
    }
}

/// The feed's state: the entries, which kinds are shown and whether only unread ones are.
#[derive(Copy, Clone)]
pub struct Inbox {
    entries: StoredValue<Vec<Activity>, LocalStorage>,
    pub kinds: RwSignal<Vec<Kind>, LocalStorage>,
    pub unread_only: RwSignal<bool, LocalStorage>,
}

impl Inbox {
    pub fn new(entries: Vec<Activity>) -> Self {
        Self {
            entries: StoredValue::new_local(entries),
            kinds: RwSignal::new_local(Kind::ALL.to_vec()),
            unread_only: RwSignal::new_local(false),
        }
    }

    /// The entries of a tab that pass the filters, newest first.
    ///
    /// "Unread only" reads each entry's state without tracking it: the list is worked out again
    /// when the filters change, not when an entry is read. An entry read while it is shown stays
    /// where it is, now marked read, instead of vanishing from under the pointer.
    pub fn shown(self, tab: Tab) -> Vec<Activity> {
        let kinds = self.kinds.get();
        let unread_only = self.unread_only.get();
        self.entries.with_value(|all| {
            all.iter()
                .filter(|a| tab.includes(a) && kinds.contains(&a.kind))
                .filter(|a| !unread_only || a.unread.get_untracked())
                .copied()
                .collect()
        })
    }

    /// The shown entries of a tab, under their day headings.
    pub fn by_day(self, tab: Tab) -> Vec<(Day, Vec<Activity>)> {
        let mut groups: Vec<(Day, Vec<Activity>)> = Vec::new();
        for activity in self.shown(tab) {
            match groups.last_mut() {
                Some((day, items)) if *day == activity.day => items.push(activity),
                _ => groups.push((activity.day, vec![activity])),
            }
        }
        groups
    }

    pub fn unread(self, tab: Tab) -> usize {
        self.entries.with_value(|all| {
            all.iter()
                .filter(|a| tab.includes(a) && a.unread.get())
                .count()
        })
    }

    pub fn mark_all_read(self) {
        self.entries
            .with_value(|all| all.iter().for_each(|a| a.unread.set(false)));
    }

    /// Whether any filter hides something, so the empty state can offer to clear them.
    pub fn filtered(self) -> bool {
        self.unread_only.get() || self.kinds.with(|k| k.len() < Kind::ALL.len())
    }

    pub fn clear_filters(self) {
        self.kinds.set(Kind::ALL.to_vec());
        self.unread_only.set(false);
    }
}
