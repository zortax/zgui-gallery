use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::client::Client;
use super::ordering::Column;

/// A column header that sorts by its column, and turns the sort around when pressed again.
///
/// Both chevrons are always there, stacked in one slot along the header's top edge; only the
/// one for the current direction shows. So choosing a column never moves its label.
#[component]
pub fn SortHeader(client: Client, column: Column) -> impl IntoView {
    let state = move || {
        let sort = client.sort.get();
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
        Some(direction) => format!("{}, sorted {direction}", column.title()),
        None => format!("Sort by {}", column.title()),
    };

    view! {
        control(
            class = "xfer-th xfer-col",
            class = format!("xfer-th--{}", column.key()),
            attr:data-column = column.key(),
            attr:data-sort = state,
            tabindex = Focus::Sequential,
            a11y:role = {Role::ColumnHeader},
            a11y:label = label,
            on:click = move |_| client.sort_by(column)
        ) {
            text(class = "xfer-th__label") {{column.label()}}
            stack(class = "xfer-th__arrow") {
                Lucide(icon = lucide::CHEVRON_UP, size = IconSize::Sm, class = "xfer-th__up")
                Lucide(icon = lucide::CHEVRON_DOWN, size = IconSize::Sm, class = "xfer-th__down")
            }
        }
    }
}
