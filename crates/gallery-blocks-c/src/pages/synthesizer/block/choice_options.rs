use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// The items of a [`ChoiceSelect`](super::choice_select::ChoiceSelect). `SelectContent`
/// rebuilds its children each time the list opens, so they are built here, from a function,
/// rather than captured.
#[component]
pub fn ChoiceOptions(options: fn() -> Vec<(&'static str, &'static str)>) -> impl IntoView {
    let items = options()
        .into_iter()
        .map(|(key, label)| view! { SelectItem(value = key) {{label}} }.into_view())
        .collect::<Vec<_>>();
    view! { {items} }
}
