use zgui::prelude::*;
use zgui_ui::prelude::{Toast, ToastKind, ToastQueue, use_toaster};

use super::data::{BRAND, Collection, FAMILIES, FAVOURITES, RECENT, SAMPLE, Spec};
use super::fuzzy::fuzzy;
use super::unicode::Kind;

/// Where a family stands in the user's library.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Shelf {
    pub installed: bool,
    pub favourite: bool,
    /// When it was added, as a running number; `None` for what came with the application.
    pub added: Option<u32>,
}

/// Which characters the glyph grid shows.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum GlyphFilter {
    #[default]
    All,
    Only(Kind),
}

/// The Font Book's state. Every field is a signal handle, so `Book` is `Copy`, and its methods
/// (here and in `styling.rs` and `glyphing.rs`) are the only code that changes it.
#[derive(Copy, Clone)]
pub struct Book {
    /// One entry per family in [`FAMILIES`].
    pub shelf: RwSignal<Vec<Shelf>, LocalStorage>,
    pub collection: RwSignal<Collection, LocalStorage>,
    pub query: RwSignal<String, LocalStorage>,
    /// The list's rows in order, as family indices. Only [`Book::arrange`] writes it.
    pub rows: RwSignal<Vec<usize>, LocalStorage>,
    /// The characters the search matched in each family's name, by family index.
    pub hits: RwSignal<Vec<Vec<usize>>, LocalStorage>,
    pub selected: RwSignal<usize, LocalStorage>,
    /// The specimen's tab: `sample`, `waterfall` or `glyphs`.
    pub tab: RwSignal<String, LocalStorage>,
    pub comparing: RwSignal<bool, LocalStorage>,
    /// The families compare mode sets side by side, one per lane.
    pub lanes: RwSignal<[Option<usize>; 3], LocalStorage>,
    pub sample: RwSignal<String, LocalStorage>,
    pub size: RwSignal<f64, LocalStorage>,
    pub weight: RwSignal<u16, LocalStorage>,
    /// Whether italic was asked for. It shows where the family has an italic at the weight.
    pub italic: RwSignal<bool, LocalStorage>,
    pub leading: RwSignal<f64, LocalStorage>,
    /// Letter spacing, in em.
    pub tracking: RwSignal<f64, LocalStorage>,
    /// Features switched away from what the shaper does by itself.
    pub flipped: RwSignal<Vec<&'static str>, LocalStorage>,
    pub glyph_filter: RwSignal<GlyphFilter, LocalStorage>,
    /// The glyph picked in the grid, by code point.
    pub glyph: RwSignal<Option<u32>, LocalStorage>,
    /// The cell the hover card describes, by its index in the grid.
    pub peek: RwSignal<Option<usize>, LocalStorage>,
    /// Counts copies, so the status bar's note starts over on each one.
    pub copies: RwSignal<u32, LocalStorage>,
    pub(super) clipboard: StoredValue<Option<Clipboards>, LocalStorage>,
    toasts: Option<ToastQueue>,
}

impl Book {
    pub fn new() -> Self {
        let shelf = (0..FAMILIES.len())
            .map(|i| Shelf {
                installed: FAMILIES[i].bundled,
                favourite: FAVOURITES.contains(&i),
                added: RECENT.iter().position(|r| *r == i).map(|at| at as u32 + 1),
            })
            .collect();
        let book = Self {
            shelf: RwSignal::new_local(shelf),
            collection: RwSignal::new_local(Collection::All),
            query: RwSignal::new_local(String::new()),
            rows: RwSignal::new_local(Vec::new()),
            hits: RwSignal::new_local(vec![Vec::new(); FAMILIES.len()]),
            selected: RwSignal::new_local(4),
            tab: RwSignal::new_local("sample".to_owned()),
            comparing: RwSignal::new_local(false),
            lanes: RwSignal::new_local([Some(4), Some(2), Some(3)]),
            sample: RwSignal::new_local(SAMPLE.to_owned()),
            size: RwSignal::new_local(48.0),
            weight: RwSignal::new_local(400),
            italic: RwSignal::new_local(false),
            leading: RwSignal::new_local(1.2),
            tracking: RwSignal::new_local(0.0),
            flipped: RwSignal::new_local(Vec::new()),
            glyph_filter: RwSignal::new_local(GlyphFilter::All),
            glyph: RwSignal::new_local(None),
            peek: RwSignal::new_local(None),
            copies: RwSignal::new_local(0),
            clipboard: StoredValue::new_local(try_use_clipboard()),
            toasts: use_toaster(),
        };
        book.arrange();
        book
    }

    /// The selected family.
    pub fn spec(self) -> &'static Spec {
        &FAMILIES[self.selected.get()]
    }

    pub fn shelf_of(self, index: usize) -> Shelf {
        self.shelf.with(|s| s[index])
    }

    /// Whether `collection` lists the family at `index`.
    pub fn admits(self, collection: Collection, index: usize) -> bool {
        lists(collection, index, self.shelf.with(|s| s[index]))
    }

    pub fn count(self, collection: Collection) -> usize {
        (0..FAMILIES.len())
            .filter(|i| self.admits(collection, *i))
            .count()
    }

    /// Lists the families the collection and the search admit: by how well they match while
    /// searching, newest first in Recently Added, and by name otherwise.
    pub fn arrange(self) {
        let collection = self.collection.get_untracked();
        let query = self.query.get_untracked();
        let mut found: Vec<(usize, i32, Vec<usize>)> = (0..FAMILIES.len())
            .filter(|i| lists(collection, *i, self.shelf.with_untracked(|s| s[*i])))
            .filter_map(|i| {
                if query.trim().is_empty() {
                    return Some((i, 0, Vec::new()));
                }
                fuzzy(&query, FAMILIES[i].name).map(|m| (i, m.score, m.hits))
            })
            .collect();
        let added = |i: usize| self.shelf.with_untracked(|s| s[i].added);
        found.sort_by(|a, b| {
            b.1.cmp(&a.1)
                .then_with(|| match collection {
                    Collection::Recent => added(b.0).cmp(&added(a.0)),
                    _ => core::cmp::Ordering::Equal,
                })
                .then_with(|| FAMILIES[a.0].name.cmp(FAMILIES[b.0].name))
        });
        let mut hits = vec![Vec::new(); FAMILIES.len()];
        for (i, _, h) in &found {
            hits[*i].clone_from(h);
        }
        let rows: Vec<usize> = found.into_iter().map(|(i, _, _)| i).collect();
        if self.rows.with_untracked(|old| *old != rows) {
            self.rows.set(rows);
        }
        self.hits.set(hits);
    }

    pub fn navigate(self, collection: Collection) {
        if self.collection.get_untracked() == collection {
            return;
        }
        self.collection.set(collection);
        self.arrange();
        self.keep_selection_listed();
    }

    pub fn search(self, query: String) {
        self.query.set(query);
        self.arrange();
        self.keep_selection_listed();
    }

    /// When the list no longer holds the selected family, its first row is selected. An empty
    /// list leaves the selection where it was, so the specimen never empties.
    fn keep_selection_listed(self) {
        let rows = self.rows.get_untracked();
        if !rows.contains(&self.selected.get_untracked())
            && let Some(first) = rows.first()
        {
            self.select(*first);
        }
    }

    pub fn select(self, index: usize) {
        if self.selected.get_untracked() == index {
            return;
        }
        self.selected.set(index);
        self.glyph.set(None);
        self.peek.set(None);
        let weight = FAMILIES[index].nearest_weight(self.weight.get_untracked());
        self.weight.set(weight);
    }

    /// Moves the selection `by` rows through the list as it is ordered now.
    pub fn step(self, by: isize) {
        let rows = self.rows.get_untracked();
        let at = rows
            .iter()
            .position(|r| *r == self.selected.get_untracked());
        let next = at.map_or(0, |i| {
            i.saturating_add_signed(by)
                .min(rows.len().saturating_sub(1))
        });
        if let Some(index) = rows.get(next) {
            self.select(*index);
        }
    }

    pub fn toggle_favourite(self, index: usize) {
        self.shelf
            .update(|s| s[index].favourite = !s[index].favourite);
        self.arrange();
    }

    /// Adds a Discover family to the library and says so.
    pub fn install(self, index: usize) {
        if self.shelf.with_untracked(|s| s[index].installed) {
            return;
        }
        let next = self
            .shelf
            .with_untracked(|s| s.iter().filter_map(|f| f.added).max().unwrap_or(0) + 1);
        self.shelf.update(|s| {
            s[index].installed = true;
            s[index].added = Some(next);
        });
        self.arrange();
        if let Some(toasts) = self.toasts {
            let spec = &FAMILIES[index];
            toasts.push(
                Toast::new(format!("Installed {}", spec.name))
                    .description(format!(
                        "{} styles added to All Fonts and Recently Added.",
                        spec.styles()
                    ))
                    .kind(ToastKind::Success)
                    .action("Show", move || {
                        self.navigate(Collection::Recent);
                        self.select(index);
                    }),
            );
        }
    }

    pub fn set_comparing(self, on: bool) {
        self.comparing.set(on);
    }

    /// Puts `family` in compare lane `lane`, or empties the lane.
    pub fn set_lane(self, lane: usize, family: Option<usize>) {
        self.lanes.update(|l| l[lane] = family);
    }
}

/// Whether `collection` lists the family at `index`, standing where `shelf` says.
fn lists(collection: Collection, index: usize, shelf: Shelf) -> bool {
    let spec = &FAMILIES[index];
    let installed = shelf.installed;
    match collection {
        Collection::All => installed,
        Collection::Recent => installed && shelf.added.is_some(),
        Collection::Favourites => shelf.favourite,
        Collection::Monospace => installed && spec.mono,
        Collection::Serif => installed && spec.serif,
        Collection::Display => installed && spec.display,
        Collection::Brand => BRAND.contains(&index),
        Collection::Discover => !spec.bundled,
    }
}
