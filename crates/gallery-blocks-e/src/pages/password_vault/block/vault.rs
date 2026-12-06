use zgui::time::{SystemTime, UNIX_EPOCH};

use zgui::prelude::*;
use zgui_ui::prelude::Binding;

use super::audit::{Report, Risk, audit};
use super::data::{AUTO_LOCK, Category, VaultId};
use super::generator::Generator;
use super::item::{Draft, Item};

/// What the sidebar has selected.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Nav {
    All,
    Favourites,
    Vault(VaultId),
    Category(Category),
    Tag(&'static str),
    Watchtower,
}

impl Nav {
    pub fn title(self) -> String {
        match self {
            Self::All => "All items".to_owned(),
            Self::Favourites => "Favourites".to_owned(),
            Self::Vault(vault) => vault.name().to_owned(),
            Self::Category(category) => category.name().to_owned(),
            Self::Tag(tag) => format!("#{tag}"),
            Self::Watchtower => "Watchtower".to_owned(),
        }
    }

    pub fn admits(self, item: &Item) -> bool {
        match self {
            Self::All | Self::Watchtower => true,
            Self::Favourites => item.favourite,
            Self::Vault(vault) => item.vault() == vault,
            Self::Category(category) => item.category() == category,
            Self::Tag(tag) => item.spec().tags.contains(&tag),
        }
    }
}

/// The block's floating surfaces. They are portalled out of the block, so at most one is open,
/// and locking closes it rather than leaving it above the lock screen.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Surface {
    /// The generator, opened from the header.
    Generator,
    /// The generator, opened beside a password field.
    FieldGenerator,
    /// The item list's context menu.
    ItemMenu,
}

/// What was last put on the clipboard: which item's which field, or the generator's password.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Copied {
    Field(usize, usize),
    Generated,
}

/// The vault's state. Every field is a signal handle, so `Vault` is `Copy`, and its methods
/// (here and in `editing.rs`, `secrets.rs` and `locking.rs`) are the only code that changes it.
#[derive(Copy, Clone)]
pub struct Vault {
    pub items: RwSignal<Vec<Item>, LocalStorage>,
    pub nav: RwSignal<Nav, LocalStorage>,
    pub query: RwSignal<String, LocalStorage>,
    /// The selected item, by its index in [`Item::all`].
    pub selected: RwSignal<Option<usize>, LocalStorage>,
    /// The list's rows in order, as item indices. Only [`Vault::arrange`] writes it.
    pub rows: RwSignal<Vec<usize>, LocalStorage>,
    /// Watchtower's findings, worst first. Recomputed whenever an item is saved.
    pub reports: RwSignal<Vec<Report>, LocalStorage>,
    /// Which risk Watchtower's list is narrowed to.
    pub risk: RwSignal<Option<Risk>, LocalStorage>,
    pub editing: RwSignal<bool, LocalStorage>,
    pub draft: RwSignal<Draft, LocalStorage>,
    /// Fields of the selected item shown in clear, by field index.
    pub revealed: RwSignal<Vec<usize>, LocalStorage>,
    pub copied: RwSignal<Option<Copied>, LocalStorage>,
    /// Seconds until the clipboard is cleared; 0 when nothing of ours is on it.
    pub clip_left: RwSignal<u32, LocalStorage>,
    /// Counts copies, so the clipboard ring restarts its sweep on every one.
    pub clip_count: RwSignal<u32, LocalStorage>,
    /// Wall-clock time in seconds since the epoch, advanced once a second.
    pub now: RwSignal<u64, LocalStorage>,
    /// The popover or menu that is open, if one is.
    pub surface: RwSignal<Option<Surface>, LocalStorage>,
    pub locked: RwSignal<bool, LocalStorage>,
    pub master: RwSignal<String, LocalStorage>,
    pub unlock_error: RwSignal<Option<String>, LocalStorage>,
    pub attempts: RwSignal<u32, LocalStorage>,
    /// Seconds without input before the vault locks itself.
    pub idle_left: RwSignal<u32, LocalStorage>,
    pub generator: Generator,
    pub(super) clipboard: StoredValue<Clipboards, LocalStorage>,
    /// What we put on the clipboard, so that clearing it never wipes something copied since.
    pub(super) clip_value: StoredValue<String>,
}

/// Seconds since the epoch, with the fraction.
pub fn wall_clock() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

impl Vault {
    pub fn new() -> Self {
        let items = Item::all();
        let vault = Self {
            reports: RwSignal::new_local(audit(&items)),
            items: RwSignal::new_local(items),
            nav: RwSignal::new_local(Nav::All),
            query: RwSignal::new_local(String::new()),
            selected: RwSignal::new_local(Some(0)),
            rows: RwSignal::new_local(Vec::new()),
            risk: RwSignal::new_local(None),
            editing: RwSignal::new_local(false),
            draft: RwSignal::new_local(Draft::default()),
            revealed: RwSignal::new_local(Vec::new()),
            copied: RwSignal::new_local(None),
            clip_left: RwSignal::new_local(0),
            clip_count: RwSignal::new_local(0),
            now: RwSignal::new_local(wall_clock() as u64),
            surface: RwSignal::new_local(None),
            locked: RwSignal::new_local(false),
            master: RwSignal::new_local(String::new()),
            unlock_error: RwSignal::new_local(None),
            attempts: RwSignal::new_local(0),
            idle_left: RwSignal::new_local(AUTO_LOCK),
            generator: Generator::new(),
            clipboard: StoredValue::new_local(use_clipboard()),
            clip_value: StoredValue::new(String::new()),
        };
        vault.arrange();
        vault
    }

    /// One second passes: the clock moves, the clipboard and auto-lock countdowns run down.
    pub fn tick(self) {
        self.now.set(wall_clock() as u64);
        self.tick_clipboard();
        self.tick_idle();
    }

    /// Lists the items the sidebar and the search admit, by title.
    pub fn arrange(self) {
        let nav = self.nav.get_untracked();
        let query = self.query.with_untracked(|q| q.trim().to_lowercase());
        let mut rows: Vec<usize> = self.items.with_untracked(|items| {
            let mut rows: Vec<&Item> = items
                .iter()
                .filter(|item| nav.admits(item) && item.matches(&query))
                .collect();
            rows.sort_by_key(|item| item.title.to_lowercase());
            rows.iter().map(|item| item.index).collect()
        });
        rows.dedup();
        if self.rows.with_untracked(|old| *old != rows) {
            self.rows.set(rows);
        }
    }

    pub fn navigate(self, nav: Nav) {
        if self.nav.get_untracked() == nav {
            return;
        }
        self.nav.set(nav);
        self.arrange();
        // The selection stays when the new list has it; otherwise the first item is shown.
        let rows = self.rows.get_untracked();
        let keep = self.selected.get_untracked().filter(|i| rows.contains(i));
        if keep.is_none() && nav != Nav::Watchtower {
            self.select(rows.first().copied());
        }
    }

    pub fn search(self, query: String) {
        self.query.set(query);
        self.arrange();
    }

    pub fn select(self, index: Option<usize>) {
        if self.selected.get_untracked() == index {
            return;
        }
        self.cancel_edit();
        self.revealed.set(Vec::new());
        self.selected.set(index);
    }

    /// Moves the selection `by` rows through the list as it is ordered now.
    pub fn step_selection(self, by: isize) {
        let rows = self.rows.get_untracked();
        let at = self
            .selected
            .get_untracked()
            .and_then(|i| rows.iter().position(|r| *r == i));
        let next = at.map_or(0, |i| {
            i.saturating_add_signed(by)
                .min(rows.len().saturating_sub(1))
        });
        if let Some(index) = rows.get(next) {
            self.select(Some(*index));
        }
    }

    /// The selected item, if there is one.
    pub fn current(self) -> Option<Item> {
        let index = self.selected.get()?;
        self.items.with(|items| items.get(index).cloned())
    }

    /// Reads one item.
    pub fn with_item<T>(self, index: usize, read: impl FnOnce(&Item) -> T) -> T {
        self.items.with(|items| read(&items[index]))
    }

    pub fn toggle_favourite(self, index: usize) {
        self.items
            .update(|items| items[index].favourite = !items[index].favourite);
        self.arrange();
    }

    /// Whether one of the floating surfaces is open, as the `open` binding of its `Popover` or
    /// `ContextMenu`: they report opening and closing through it, and the vault can close them.
    pub fn surface_open(self, surface: Surface) -> Binding<bool> {
        Binding::controlled(
            Signal::derive_local(move || self.surface.get() == Some(surface)),
            move |open: bool| {
                if open {
                    self.surface.set(Some(surface));
                } else if self.surface.get_untracked() == Some(surface) {
                    self.surface.set(None);
                }
            },
        )
    }

    /// Watchtower's report on one item.
    pub fn report(self, index: usize) -> Option<Report> {
        self.reports
            .with(|reports| reports.iter().find(|r| r.index == index).cloned())
    }

    /// Opens an item Watchtower flagged, ready to change its password.
    pub fn fix(self, index: usize) {
        self.navigate(Nav::All);
        self.select(Some(index));
        self.begin_edit();
    }
}
