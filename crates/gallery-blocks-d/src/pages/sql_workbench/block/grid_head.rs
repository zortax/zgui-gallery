use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::data_table::ColumnResizerProps;
use zgui_ui::prelude::*;

use super::answer::OutColumn;
use super::catalog::Key;
use super::grid::Grid;

/// A column's header: its key icon, name and type, the sort it is under, and a grip.
///
/// A press sorts the rows in the client, ascending, then descending, then back to the
/// server's order. The arrow has a slot of its own whether it shows or not, so sorting never
/// moves the name. The grip reports the width it is dragged to and the grid keeps it per
/// column; a double-click gives the column back its opening width.
#[component]
pub fn GridHead(grid: Grid, col: usize, column: OutColumn) -> impl IntoView {
    let cell = NodeRef::new();
    let opening = grid
        .widths
        .with_untracked(|w| w.get(col).copied().unwrap_or(120.0));
    let sort = Signal::derive_local(move || match grid.sort.get() {
        Some((c, false)) if c == col => ColumnSort::Ascending,
        Some((c, true)) if c == col => ColumnSort::Descending,
        _ => ColumnSort::None,
    });
    let direction = move || match sort.get() {
        ColumnSort::Ascending => Some("asc".to_owned()),
        ColumnSort::Descending => Some("desc".to_owned()),
        ColumnSort::None => None,
    };
    let key = match column.key {
        Key::Primary => Some((lucide::KEY_ROUND, "pk")),
        Key::Foreign(_) => Some((lucide::LINK_2, "fk")),
        Key::None => None,
    };
    let align = if column.ty.is_number() {
        CellAlign::End
    } else {
        CellAlign::Start
    };

    view! {
        TableHead(node_ref = cell, index = col + 1, align = align, sort = sort, class = "sqlw-th") {
            control(
                class = "sqlw-th__sort",
                tabindex = Focus::Sequential,
                a11y:label = format!("{}, {}. Sort", column.name, column.ty.name()),
                on:click = move |_| grid.sort_by(col)
            ) {
                {key.map(|(icon, tone)| view! {
                    box(class = "sqlw-th__key", attr:data-tone = tone) { Lucide(icon = icon, size = IconSize::Sm) }
                }.into_view())}
                text(class = "sqlw-th__name") {{column.name.clone()}}
                text(class = "sqlw-th__type") {{column.ty.name()}}
                box(class = "sqlw-th__arrow", attr:data-dir = direction) {
                    Lucide(icon = lucide::ARROW_UP, size = IconSize::Sm)
                }
            }
            ColumnResizer(
                header = cell,
                label = column.name.clone(),
                class = "sqlw-th__grip",
                on_resize = UnsyncCallback::new(move |width: f32| grid.resize(col, width)),
                on_reset = UnsyncCallback::new(move |()| grid.resize(col, opening))
            )
        }
    }
}
