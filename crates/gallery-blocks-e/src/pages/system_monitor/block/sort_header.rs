use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::columns::Column;
use super::monitor::Monitor;

/// A column header that sorts by its column, and turns the sort around when pressed again.
///
/// Both arrows are always there, stacked in one slot; only the one for the current direction
/// is visible. So choosing a column never makes a header wider or moves its label.
#[component]
pub fn SortHeader(monitor: Monitor, column: Column) -> impl IntoView {
    let state = move || {
        let sort = monitor.sort.get();
        (sort.column == column).then(|| {
            if sort.descending {
                "descending"
            } else {
                "ascending"
            }
            .to_owned()
        })
    };
    let label = move || match state().as_deref() {
        Some(direction) => format!("{}, sorted {direction}", column.label()),
        None => format!("Sort by {}", column.label()),
    };

    view! {
        control(
            class = "sysmon-th",
            class = format!("sysmon-th--{}", column.key()),
            attr:data-column = column.key(),
            attr:data-numeric = column.numeric().then(|| "true".to_owned()),
            attr:data-sort = state,
            tabindex = Focus::Sequential,
            a11y:role = {Role::ColumnHeader},
            a11y:label = label,
            on:click = move |_| monitor.sort_by(column)
        ) {
            text(class = "sysmon-th__label") {{column.label()}}
            box(class = "sysmon-th__arrow") {
                Lucide(icon = lucide::ARROW_UP, size = IconSize::Sm, class = "sysmon-th__up")
                Lucide(icon = lucide::ARROW_DOWN, size = IconSize::Sm, class = "sysmon-th__down")
            }
        }
    }
}
