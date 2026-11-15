//! What the icon browser shows: the query, the filters, the matches and the selection.

use gallery_kit::icons::lucide;
use zgui::prelude::*;

/// The category value that means every category.
pub(crate) const ALL_CATEGORIES: &str = "all";

/// The browser's state, shared by the toolbar, the grid and the detail panel.
#[derive(Copy, Clone)]
pub(crate) struct Browser {
    /// The search text.
    pub(crate) query: RwSignal<String, LocalStorage>,
    /// The chosen category, or [`ALL_CATEGORIES`].
    pub(crate) category: RwSignal<String, LocalStorage>,
    /// Whether deprecated icons are listed.
    pub(crate) deprecated: RwSignal<bool, LocalStorage>,
    /// The preview size of the grid icons, in CSS pixels.
    pub(crate) size: RwSignal<Vec<String>, LocalStorage>,
    /// The stroke width of every icon on the page, in the icon's 24-unit space.
    pub(crate) stroke: RwSignal<f64, LocalStorage>,
    /// The icons that match, as indices into `lucide::ALL`, best match first.
    pub(crate) matches: Memo<Vec<u16>>,
    /// The icon the detail panel shows.
    pub(crate) selected: RwSignal<Option<u16>>,
}

impl Browser {
    /// A browser with nothing filtered and `sparkles` selected.
    pub(crate) fn new() -> Self {
        let query = RwSignal::new_local(String::new());
        let category = RwSignal::new_local(ALL_CATEGORIES.to_owned());
        let deprecated = RwSignal::new_local(false);
        let matches = Memo::new(move |_| {
            query.with(|query| {
                category.with(|category| ranked(query.trim(), category, deprecated.get()))
            })
        });
        let start = lucide::ALL
            .iter()
            .position(|entry| entry.name == "sparkles");
        Self {
            query,
            category,
            deprecated,
            size: RwSignal::new_local(vec!["24".to_owned()]),
            stroke: RwSignal::new_local(2.0),
            matches,
            selected: RwSignal::new(start.map(|index| index as u16)),
        }
    }

    /// The preview size in CSS pixels.
    pub(crate) fn size_px(self) -> u32 {
        self.size
            .with(|size| size.first().and_then(|value| value.parse().ok()))
            .unwrap_or(24)
    }
}

/// The indices of the icons matching `query` in `category`, best first: an exact name, then a
/// name that starts with the query, then a name that contains it, then a tag or category match.
fn ranked(query: &str, category: &str, deprecated: bool) -> Vec<u16> {
    let needle = query.to_ascii_lowercase().replace(' ', "-");
    let mut scored: Vec<(u8, u16)> = lucide::ALL
        .iter()
        .enumerate()
        .filter(|(_, entry)| deprecated || !entry.deprecated)
        .filter(|(_, entry)| category == ALL_CATEGORIES || entry.categories.contains(&category))
        .filter_map(|(index, entry)| {
            let score = if query.is_empty() || entry.name == needle {
                0
            } else if entry.name.starts_with(&needle) {
                1
            } else if entry.name.contains(&needle) {
                2
            } else if entry.matches(query) {
                3
            } else {
                return None;
            };
            Some((score, index as u16))
        })
        .collect();
    scored.sort_unstable();
    scored.into_iter().map(|(_, index)| index).collect()
}

/// How many icons each category holds, sorted by name.
pub(crate) fn category_counts() -> Vec<(&'static str, usize)> {
    lucide::categories()
        .into_iter()
        .map(|category| {
            let count = lucide::ALL
                .iter()
                .filter(|entry| !entry.deprecated && entry.categories.contains(&category))
                .count();
            (category, count)
        })
        .collect()
}

/// `1666` as `1,666`.
pub(crate) fn grouped(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// `food-beverage` as `Food & beverage`.
pub(crate) fn category_label(category: &str) -> String {
    let words = category
        .replace("-beverage", " & beverage")
        .replace('-', " ");
    let mut chars = words.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}
