use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::virtualize::Virtualize;

const COLUMNS: usize = 8;
const ROWS: usize = 25_000;

#[component]
pub fn VirtualizeGrid() -> impl IntoView {
    install_stylesheet(
        "example-virtual-list-virtualize",
        include_str!("virtualize.css"),
    );
    // The mechanism under VirtualList: a window of row indices for any scroll container.
    let port = NodeRef::new();
    let seen = Virtualize::new(port, Signal::stored_local(ROWS), 64.0, 3);

    view! {
        scroll(node_ref = port, class = "virtual-grid", a11y:label = "Swatches") {
            column(
                class = "virtual-grid__rows",
                style:padding-top = move || Some(format!("{}px", seen.window().lead)),
                style:padding-bottom = move || Some(format!("{}px", seen.window().trail))
            ) {
                for row_index in move || seen.indices(), key = |index: &usize| *index {
                    box(class = "virtual-grid__row") {
                        {(0..COLUMNS)
                            .map(|column| swatch(row_index * COLUMNS + column))
                            .collect::<Vec<_>>()}
                    }
                }
            }
        }
    }
}

/// One cell of the 200,000-cell grid; its colour is content, computed from its number.
fn swatch(number: usize) -> impl View {
    let hue = number * 37 % 360;
    view! {
        row(
            class = "virtual-grid__cell",
            style:background-color = move || Some(format!("oklch(0.75 0.11 {hue} / 45%)"))
        ) {{(number + 1).to_string()}}
    }
    .into_view()
}
