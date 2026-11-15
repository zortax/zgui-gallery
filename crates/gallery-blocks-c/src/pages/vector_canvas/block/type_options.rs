use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::shape::Family;

const WEIGHTS: [(u16, &str); 4] = [
    (400, "Regular"),
    (500, "Medium"),
    (600, "Semibold"),
    (700, "Bold"),
];

/// The families, or the weights, a text layer can be set in. `SelectContent` rebuilds its
/// children each time it opens, so the options are built here rather than captured.
#[component]
pub fn TypeOptions(weights: bool) -> impl IntoView {
    let items = if weights {
        WEIGHTS
            .into_iter()
            .map(|(w, name)| {
                view! { SelectItem(value = w.to_string(), text = name) {{name}} }.into_view()
            })
            .collect::<Vec<_>>()
    } else {
        Family::ALL
            .into_iter()
            .map(|f| view! { SelectItem(value = f.name()) {{f.name()}} }.into_view())
            .collect::<Vec<_>>()
    };
    view! { {items} }
}
