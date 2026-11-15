use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::Memo;
use zgui::{component, view};

use super::client::Client;
use super::number_cell::NumberCellProps;
use super::progress_cell::ProgressCellProps;
use super::rate_line::RateLineProps;
use super::row_facts::RowFacts;
use super::row_toggle::RowToggleProps;
use super::transfer::Priority;

/// Every row's height, in CSS pixels, as `block.css` sets it. Rows are placed at multiples of
/// it, which is what lets them slide.
pub const ROW_H: f32 = 36.0;

/// One transfer. Its place in the list is a `translateY` that transitions, so a reorder slides
/// it; when a filter hides it or it is removed, it fades where it is.
///
/// The row is not a tab stop of its own: the list is, and the arrow keys move the selection
/// through it. `node` lets the list name the selected row to a screen reader.
#[component]
pub fn TransferRow(client: Client, id: u32, node: NodeRef) -> impl IntoView {
    let spec = client
        .swarm
        .with_untracked(|s| s.get(id).map(|t| t.spec.clone()))
        .expect("a row is made for a transfer that exists");
    let facts = Memo::new(move |_| {
        client
            .swarm
            .with(|s| s.get(id).map(|t| RowFacts::of(t, s.position(id))))
    });
    let read = move |f: fn(&RowFacts) -> String| {
        move || facts.with(|x| x.as_ref().map(f).unwrap_or_default())
    };
    // A hidden row keeps its last place, so it fades out where it was rather than flying off.
    let last = StoredValue::new(0usize);
    let place = move || {
        if let Some(slot) = client.slot_of(id) {
            last.set_value(slot);
        }
        Some(format!("translateY({}px)", last.get_value() as f32 * ROW_H))
    };
    let hidden = move || client.slot_of(id).is_none();
    let selected = move || client.selected.get() == Some(id);
    let flag = |on: bool| on.then(|| "true".to_owned());
    let priority = move || {
        facts.with(|x| match x.as_ref().map(|x| x.priority) {
            Some(Priority::High) => Some("high".to_owned()),
            Some(Priority::Low) => Some("low".to_owned()),
            _ => None,
        })
    };
    let state = move || facts.with(|x| x.as_ref().map(|x| x.state.slug().to_owned()));

    view! {
        box(
            class = "xfer-row-slot",
            style:transform = place,
            attr:data-hidden = move || flag(hidden()),
            a11y:hidden = hidden
        ) {
            control(
                class = "xfer-row",
                node_ref = node,
                tabindex = Focus::Programmatic,
                attr:data-selected = move || flag(selected()),
                attr:data-state = state,
                a11y:role = {Role::Row},
                a11y:label = spec.name.clone(),
                a11y:selected = selected,
                on:click = move |_| client.select(id),
                on:pointer_down = move |ev| {
                    if ev.button == Some(PointerButton::Secondary) {
                        client.select(id);
                    }
                }
            ) {
                RowToggle(client = client, id = id, facts = facts, http = spec.http())
                text(class = "xfer-col xfer-num", attr:data-column = "queue") {{read(|x| x.queue.clone())}}
                row(class = "xfer-col xfer-name", attr:data-column = "name") {
                    box(class = "xfer-kind", attr:data-kind = spec.kind.slug()) {
                        Lucide(icon = spec.kind.icon(), size = IconSize::Sm)
                    }
                    text(class = "xfer-name__text") {{spec.name.clone()}}
                    // High and low priority share one slot after the name.
                    stack(class = "xfer-prio", attr:data-priority = priority) {
                        Lucide(icon = lucide::CHEVRONS_UP, size = IconSize::Sm, class = "xfer-prio__high")
                        Lucide(icon = lucide::CHEVRONS_DOWN, size = IconSize::Sm, class = "xfer-prio__low")
                    }
                }
                NumberCell(
                    column = "size",
                    value = Signal::derive_local(move || facts.with(|x| x.as_ref().map(|x| x.size.clone())))
                )
                ProgressCell(facts = facts)
                column(class = "xfer-col xfer-speed-cell", attr:data-column = "speed") {
                    RateLine(
                        icon = lucide::ARROW_DOWN,
                        tone = "down",
                        value = Signal::derive_local(move || facts.with(|x| x.as_ref().and_then(|x| x.down.clone())))
                    )
                    RateLine(
                        icon = lucide::ARROW_UP,
                        tone = "up",
                        value = Signal::derive_local(move || facts.with(|x| x.as_ref().and_then(|x| x.up.clone())))
                    )
                }
                text(class = "xfer-col xfer-num", attr:data-column = "eta") {{read(|x| x.eta.clone())}}
                text(class = "xfer-col xfer-num", attr:data-column = "peers") {{read(|x| x.peers.clone())}}
                text(class = "xfer-col xfer-num", attr:data-column = "ratio") {{read(|x| x.ratio.clone())}}
            }
        }
    }
}
