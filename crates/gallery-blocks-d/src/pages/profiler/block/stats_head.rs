use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::session::Session;
use super::stats::{Sort, SortKey};

const COLUMNS: [(SortKey, &str, &str); 6] = [
    (SortKey::Name, "Function", "name"),
    (SortKey::Count, "Count", "count"),
    (SortKey::Total, "Total ms", "total"),
    (SortKey::SelfTime, "Self ms", "self"),
    (SortKey::Mean, "Mean ms", "mean"),
    (SortKey::Max, "Max ms", "max"),
];

/// The table's header: a button per column that sorts by it, a second press reversing it.
///
/// The arrow sits in a slot that every header has, stacked up and down, so the sorted column's
/// label never moves when the arrow appears or turns.
#[component]
pub fn StatsHead(session: Session) -> impl IntoView {
    let cells = COLUMNS
        .iter()
        .map(|&(key, label, class)| {
            let sorted = move || session.sort.get().key == key;
            let state = move || {
                let sort = session.sort.get();
                (sort.key == key).then(|| if sort.descending { "down" } else { "up" }.to_owned())
            };
            view! {
                control(
                    class = format!("prof-shead prof-shead--{class}"),
                    tabindex = Focus::Sequential,
                    a11y:role = {Role::ColumnHeader},
                    a11y:label = label,
                    attr:data-sorted = state,
                    on:click = move |_| {
                        let sort = session.sort.get_untracked();
                        session.sort.set(if sorted() {
                            Sort { key, descending: !sort.descending }
                        } else {
                            Sort { key, descending: key != SortKey::Name }
                        });
                    }
                ) {
                    text(class = "prof-shead__label") {{label}}
                    stack(class = "prof-shead__arrow") {
                        box(class = "prof-shead__dir prof-shead__dir--up") { Lucide(icon = lucide::ARROW_UP, size = IconSize::Sm) }
                        box(class = "prof-shead__dir prof-shead__dir--down") { Lucide(icon = lucide::ARROW_DOWN, size = IconSize::Sm) }
                    }
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        row(class = "prof-stats__head prof-stats__grid") {
            {cells}
            text(class = "prof-shead prof-shead--share") {"Self share"}
        }
    }
}
