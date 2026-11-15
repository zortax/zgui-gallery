use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::crowded::crowded;
use super::filter::Filter;
use super::filter_chip::FilterChipProps;
use super::format;
use super::usage::Usage;

/// The type filter: any number of chips, each with its colour. Entries of other types dim
/// on the map and in the list, and the readout after the chips says how much the chosen types
/// take in the folder shown. The chips stay on one line: where their names do not fit, as
/// with a theme's large type, they show only their colours.
#[component]
pub fn FilterChips(usage: Usage) -> impl IntoView {
    let room = NodeRef::new();
    let chips = NodeRef::new();
    let crowded = crowded(room, chips);
    let items = Filter::ALL
        .iter()
        .map(|&filter| view! { FilterChip(filter = filter, crowded = crowded) }.into_view())
        .collect::<Vec<_>>();
    let matching = move || {
        let filters = usage.filters();
        if filters.is_empty() {
            return "All types".to_owned();
        }
        let tree = usage.tree();
        let folder = usage.folder.get();
        let bytes: u64 = usage.sizes.with(|s| {
            (folder..tree.node(folder).end)
                .filter(|&id| {
                    let node = tree.node(id);
                    !node.folder && filters.iter().any(|f| f.matches(node.kind))
                })
                .map(|id| s.bytes(id))
                .sum()
        });
        format::bytes(bytes)
    };

    view! {
        row(
            class = "dusage-filter",
            attr:data-crowded = move || crowded.get().then(|| "true".to_owned())
        ) {
            box(class = "dusage-filter__room", node_ref = room) {
                box(class = "dusage-filter__fit", node_ref = chips) {
                    ToggleGroup(
                        value = usage.filter,
                        selection = ToggleSelection::Multiple,
                        variant = ToggleVariant::Outline,
                        size = ToggleSize::Sm,
                        spacing = 4.0,
                        label = "Show only these types",
                        class = "dusage-filter__chips"
                    ) {
                        {items}
                    }
                }
            }
            text(
                class = "dusage-filter__value",
                a11y:role = {Role::Status},
                attr:data-on = move || usage.filter.with(|f| !f.is_empty()).then(|| "true".to_owned())
            ) {{move || matching()}}
        }
    }
}
