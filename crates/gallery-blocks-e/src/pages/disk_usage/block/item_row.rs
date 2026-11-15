use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::format;
use super::tree::Id;
use super::usage::Usage;

/// The height of one row, in CSS pixels.
pub const ROW: f64 = 44.0;

/// One entry of the folder: its type, name and size, and a bar of its share. A folder opens
/// on a click; any row can be dragged to the collector, or added with its button or Delete.
#[component]
pub fn ItemRow(usage: Usage, id: Id, order: Memo<Vec<Id>>) -> impl IntoView {
    let tree = usage.tree_untracked();
    let node = tree.node(id).clone();
    let (kind, folder) = (node.kind, node.folder);
    let slot = move || order.with(|o| o.iter().position(|&x| x == id));
    let size = move || usage.sizes.with(|s| s.bytes(id));
    let share = move || {
        let whole = usage.sizes.with(|s| s.bytes(usage.folder.get())).max(1);
        size() as f64 / whole as f64
    };
    let dim = move || {
        let filters = usage.filters();
        Usage::dims(&filters, kind).then(|| "true".to_owned())
    };
    let label = format!(
        "{}, {}",
        node.name,
        if folder { "folder" } else { kind.label() }
    );

    view! {
        control(
            class = "dusage-row",
            a11y:role = {Role::ListItem},
            a11y:label = label,
            a11y:description = "Drag to the collector, or press Delete to add it",
            attr:data-dim = dim,
            attr:data-hovered = move || (usage.hovered.get() == Some(id)).then(|| "true".to_owned()),
            attr:data-collected = move || usage.is_collected(id).then(|| "true".to_owned()),
            style:transform = move || slot().map(|i| format!("translateY({}px)", i as f64 * ROW)),
            on:click = move |_| {
                if let Some(target) = usage.opens(id).filter(|_| folder) {
                    usage.open(target);
                }
            },
            on:key_down = move |ev| {
                if ev.key == Key::Named(NamedKey::Delete) {
                    ev.prevent_default();
                    usage.collect(id);
                }
            },
            on:pointer_enter = move |_| {
                if !usage.drag.with_untracked(Option::is_some) {
                    usage.hovered.set(Some(id));
                }
            },
            on:pointer_leave = move |_| {
                if usage.hovered.get_untracked() == Some(id) {
                    usage.hovered.set(None);
                }
            },
            on:pointer_down = move |ev| {
                if ev.button == Some(PointerButton::Primary) {
                    usage.press(id, ev.position.x.0, ev.position.y.0);
                }
            }
        ) {
            box(class = "dusage-row__icon", attr:data-kind = kind.key()) {
                Lucide(icon = kind.icon(folder), size = IconSize::Sm)
            }
            column(class = "dusage-row__body") {
                row(class = "dusage-row__line") {
                    text(class = "dusage-row__name") {{node.name.clone()}}
                    text(class = "dusage-row__size") {{move || format::bytes(size())}}
                }
                box(class = "dusage-row__bar") {
                    box(
                        class = "dusage-row__fill",
                        attr:data-kind = kind.key(),
                        style:transform = move || Some(format!("scaleX({:.4})", share()))
                    )
                }
            }
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::IconXs,
                class = "dusage-row__add",
                a11y:label = "Add to collector",
                on:click = move |ev| {
                    ev.stop_propagation();
                    usage.collect(id);
                }
            ) {
                Lucide(icon = lucide::PLUS, size = IconSize::Sm)
            }
        }
    }
}
