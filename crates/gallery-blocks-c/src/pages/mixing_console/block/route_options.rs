use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{INPUTS, OUTPUTS};

/// The inputs a track can record from, or the outputs of the master. `SelectContent` rebuilds
/// its children each time the list opens, so they are built here rather than captured.
#[component]
pub fn RouteOptions(master: bool) -> impl IntoView {
    let options: &[&str] = if master { &OUTPUTS } else { &INPUTS };
    let items = options
        .iter()
        .map(|&name| view! { SelectItem(value = name) {{name}} }.into_view())
        .collect::<Vec<_>>();
    view! { {items} }
}
