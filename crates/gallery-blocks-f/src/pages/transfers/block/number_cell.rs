use zgui::prelude::*;
use zgui::{component, view};

/// A number and its unit in one column. The two have slots of their own, so the numbers line
/// up on their right and the units on their left; a value that does not apply reads "—".
#[component]
pub fn NumberCell(
    /// The column's name in the stylesheet, which gives it its width.
    column: &'static str,
    value: Signal<Option<(String, &'static str)>, LocalStorage>,
) -> impl IntoView {
    let number = move || value.with(|v| v.as_ref().map_or_else(|| "—".to_owned(), |v| v.0.clone()));
    let unit = move || value.with(|v| v.as_ref().map_or("", |v| v.1));

    view! {
        row(class = "xfer-col xfer-amount", attr:data-column = column) {
            text(class = "xfer-amount__number") {{number}}
            text(class = "xfer-amount__unit") {{unit}}
        }
    }
}
