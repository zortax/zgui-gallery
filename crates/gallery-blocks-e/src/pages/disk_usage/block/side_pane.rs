use zgui::prelude::*;
use zgui::{component, view};

use super::collector::CollectorProps;
use super::format;
use super::item_list::ItemListProps;
use super::usage::Usage;

/// The pane beside the map: the largest entries of the folder shown, and the collector.
#[component]
pub fn SidePane(usage: Usage) -> impl IntoView {
    let folder = move || usage.name(usage.folder.get());
    let count = move || {
        let tree = usage.tree();
        let n = usage.sizes.with(|s| {
            tree.node(usage.folder.get())
                .children
                .iter()
                .filter(|&&c| s.bytes(c) > 0)
                .count()
        });
        format::items(n)
    };

    view! {
        column(class = "dusage-side") {
            row(class = "dusage-side__head") {
                column(class = "dusage-side__titles") {
                    text(class = "dusage-side__title") {"Largest items"}
                    text(class = "dusage-side__folder") {{move || folder()}}
                }
                text(class = "dusage-side__count") {{move || count()}}
            }
            ItemList(usage = usage)
            Collector(usage = usage)
        }
    }
}
