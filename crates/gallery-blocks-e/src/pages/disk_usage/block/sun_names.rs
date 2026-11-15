use zgui::prelude::*;
use zgui::{component, view};

use super::sun_name::SunNameProps;
use super::sunburst::Name;
use super::tree::Id;
use super::usage::{Usage, View};

/// No more names than this, the widest first.
const MOST: usize = 48;

/// The names on the sunburst's segments that are big enough to carry one. A canvas draws no
/// text, so each is an element laid over its segment; the memo works out where they go from
/// the rings, and only while the sunburst shows.
#[component]
pub fn SunNames(usage: Usage) -> impl IntoView {
    let names = Memo::new(move |_| {
        if usage.view.get() != View::Sunburst {
            return Vec::new();
        }
        let rings = usage.rings();
        let mut names: Vec<Name> = usage
            .segments
            .with(|segments| segments.iter().filter_map(|s| rings.name(s)).collect());
        names.sort_by(|a, b| b.width.total_cmp(&a.width));
        names.truncate(MOST);
        names
    });
    // Keyed by volume as well: the same index names another entry on another volume.
    let keys = Memo::new(move |_| {
        let volume = usage.volume.get();
        let mut keys: Vec<(usize, Id)> = names.with(|n| n.iter().map(|n| (volume, n.id)).collect());
        keys.sort_unstable();
        keys
    });

    view! {
        box(class = "dusage-sunnames", a11y:hidden = true) {
            for key in move || keys.get(), key = |key: &(usize, Id)| *key {
                SunName(usage = usage, id = key.1, names = names)
            }
        }
    }
}
