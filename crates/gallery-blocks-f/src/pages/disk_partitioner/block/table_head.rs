use zgui::prelude::*;
use zgui::{component, view};

/// The column headings, sticky at the top of the table. Sizes are right-aligned like the
/// numbers under them.
#[component]
pub fn TableHead() -> impl IntoView {
    let cell = |name: &'static str, numeric: bool| {
        view! {
            box(
                class = "dpart-th",
                attr:data-numeric = {numeric.then(|| "true".to_owned())},
                attr:data-col = {Some(name.to_lowercase().replace(' ', "-"))},
                a11y:role = {Role::ColumnHeader}
            ) {{name}}
        }
        .into_view()
    };

    view! {
        row(class = "dpart-thead", a11y:role = {Role::Row}) {
            {cell("Partition", false)}
            {cell("File system", false)}
            {cell("Mount point", false)}
            {cell("Label", false)}
            {cell("Size", true)}
            {cell("Used", true)}
            {cell("Unused", true)}
            {cell("Flags", false)}
        }
    }
}
