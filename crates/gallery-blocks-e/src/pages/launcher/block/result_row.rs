use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::accessory::AccessoryProps;
use super::actions::Action;
use super::data::ENTRIES;
use super::entry_icon::EntryIconProps;
use super::highlighted::HighlightedProps;
use super::latch::hold;
use super::results::row;
use super::state::{RootPick, Runner};

/// One result: its icon, its title with the matched characters highlighted, the line under it,
/// a star for a favourite, and its accessory. Every part has its place whether it shows or not,
/// and the row has one fixed height.
///
/// The row is not focusable: the field keeps the focus, a press does not take it, and a click
/// selects the row. A double click runs it.
#[component]
pub fn ResultRow(runner: Runner, index: usize) -> impl IntoView {
    let (_, entry) = row(index);
    let item = &ENTRIES[entry];
    let slot = move || runner.layout.with(|l| l.rows[index].as_ref().map(|p| p.y));
    let y = hold(slot, 0.0);
    let transform = move || Some(format!("translateY({}px)", y()));
    let hits = Signal::derive_local(move || {
        runner.layout.with(|l| {
            l.rows[index]
                .as_ref()
                .map(|p| p.hits.clone())
                .unwrap_or_default()
        })
    });
    let selected = move || runner.root_pick.get() == Some(RootPick::Row(index));
    let flag = |on: bool| Some(on.to_string());
    let node = runner.row_nodes.with_value(|n| n[index]);

    view! {
        row(
            class = "launcher-row",
            node_ref = node,
            style:transform = transform,
            attr:data-hidden = move || flag(slot().is_none()),
            attr:data-selected = move || flag(selected()),
            a11y:role = {Role::ListBoxOption},
            a11y:label = format!("{}, {}", item.title, item.subtitle),
            a11y:selected = selected,
            on:pointer_down = |ev| ev.prevent_default(),
            on:click = move |_| runner.root_pick.set(Some(RootPick::Row(index))),
            on:double_click = move |_| {
                runner.root_pick.set(Some(RootPick::Row(index)));
                runner.run(Action::Primary);
            }
        ) {
            EntryIcon(icon = item.icon, tint = item.tint)
            row(class = "launcher-row__text") {
                Highlighted(text = item.title, hits = hits, class = "launcher-row__title")
                text(class = "launcher-row__subtitle") {{item.subtitle}}
            }
            box(class = "launcher-row__star", attr:data-on = move || flag(runner.is_favourite(entry))) {
                Lucide(icon = lucide::STAR, size = IconSize::Sm, label = "Favourite")
            }
            Accessory(accessory = item.accessory)
        }
    }
}
