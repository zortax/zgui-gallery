use gallery_kit::icons::LucideProps;
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_primitives::use_roving_item;

use super::console::Console;
use super::line::grouped;
use super::scope::Scope;

/// One entry of the sources list: an icon, a name and a count. Pressing it shows only that
/// source, or that group of sources.
///
/// The count has a slot of fixed width in tabular figures, so the names never move as lines
/// stream in. The selected entry is a fill and a colour, never a bar or a heavier weight.
#[component]
pub fn SourceItem(
    console: Console,
    scope: Scope,
    icon: &'static str,
    label: &'static str,
    count: Signal<usize, LocalStorage>,
    #[prop(default = false)] nested: bool,
) -> impl IntoView {
    let node = NodeRef::new();
    let item = use_roving_item(node);
    let selected = move || console.scope.get() == scope;

    view! {
        control(
            node_ref = node,
            class = "logcon-source",
            tabindex = move || item.map_or(Focus::Sequential, |item| item.tabindex().get()),
            attr:data-selected = move || selected().then(|| "true".to_owned()),
            attr:data-nested = nested.then(|| "true".to_owned()),
            a11y:role = {Role::ListBoxOption},
            a11y:label = label,
            a11y:selected = move || selected(),
            on:focus_in = move |_| {
                if let Some(item) = item {
                    item.activate()
                }
            },
            on:click = move |_| console.set_scope(scope)
        ) {
            box(class = "logcon-source__icon") { Lucide(icon = icon) }
            text(class = "logcon-source__name") {{label}}
            text(class = "logcon-source__count") {{move || grouped(count.get())}}
        }
    }
}
