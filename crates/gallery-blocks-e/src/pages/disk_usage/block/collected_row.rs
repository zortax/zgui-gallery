use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::format;
use super::tree::Id;
use super::usage::Usage;

/// The height of one collected entry, in CSS pixels.
pub const SLOT: f64 = 36.0;

/// One entry in the collector: where it is, how big, and a button that takes it out. Entries
/// are placed by `translateY` in the order they were added, so taking one out slides the
/// others up.
#[component]
pub fn CollectedRow(usage: Usage, id: Id) -> impl IntoView {
    let tree = usage.tree_untracked();
    let node = tree.node(id);
    let name = node.name.clone();
    let kind = node.kind;
    let icon = kind.icon(node.folder);
    let place = format!("in {}", usage.name(node.parent.unwrap_or(0)));
    let slot = move || usage.collected.with(|c| c.iter().position(|&x| x == id));
    let size = move || usage.sizes.with(|s| format::bytes(s.bytes(id)));
    let remove_label = format!("Take {name} out of the collector");

    view! {
        row(
            class = "dusage-held",
            style:transform = move || slot().map(|i| format!("translateY({}px)", i as f64 * SLOT))
        ) {
            box(class = "dusage-held__icon", attr:data-kind = kind.key()) {
                Lucide(icon = icon, size = IconSize::Sm)
            }
            column(class = "dusage-held__text") {
                text(class = "dusage-held__name") {{name}}
                text(class = "dusage-held__place") {{place}}
            }
            text(class = "dusage-held__size") {{move || size()}}
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconXs,
                class = "dusage-held__remove",
                a11y:label = remove_label,
                on:click = move |_| usage.uncollect(id)
            ) {
                Lucide(icon = lucide::X, size = IconSize::Sm)
            }
        }
    }
}
