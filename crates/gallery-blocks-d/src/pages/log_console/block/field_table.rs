use zgui::prelude::*;
use zgui::{component, view};

use super::console::Console;
use super::fields::fields;

/// Every field journald stored with the selected line, as a key/value table.
///
/// Lines carry different numbers of fields — a kernel line has no process — so the table is a
/// scroll region that keeps its gutter, and the value column is the same width for every line.
/// Values stay on one line and ellipsize.
#[component]
pub fn FieldTable(console: Console) -> impl IntoView {
    let rows = move || {
        console
            .selected_line()
            .map(|line| fields(&line))
            .unwrap_or_default()
            .into_iter()
            .map(|(key, value)| {
                view! {
                    row(class = "logcon-field", a11y:role = {Role::Row}) {
                        text(class = "logcon-field__key", a11y:role = {Role::RowHeader}) {{key}}
                        text(class = "logcon-field__value", a11y:role = {Role::Cell}) {{value}}
                    }
                }
                .into_view()
            })
            .collect::<Vec<_>>()
    };

    view! {
        column(class = "logcon-fields", a11y:role = {Role::Table}, a11y:label = "Fields") {
            row(class = "logcon-fields__head") {
                box(class = "logcon-field__key") { text(class = "logcon-head__label") {"Field"} }
                box(class = "logcon-field__value") { text(class = "logcon-head__label") {"Value"} }
            }
            scroll(class = "logcon-fields__scroll") {
                column(class = "logcon-fields__rows") {{move || rows()}}
            }
        }
    }
}
