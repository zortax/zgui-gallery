use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::partitioner::Partitioner;
use super::pending_row::{OP_H, PendingRowProps};

/// The queue: what Apply will do, in order, with Undo for the last operation and Clear for
/// all of them. Both buttons stay in place, disabled while the queue is empty, and the empty
/// state floats over the list instead of replacing it.
#[component]
pub fn PendingPane(parts: Partitioner) -> impl IntoView {
    let count = move || parts.ops.with(Vec::len);
    let empty = Signal::derive_local(move || count() == 0);
    let ids = move || {
        parts
            .ops
            .with(|ops| ops.iter().map(|o| o.id).collect::<Vec<_>>())
    };
    let height = move || Some(format!("{}px", count() as f32 * OP_H));
    let summary = move || match count() {
        0 => "none".to_owned(),
        1 => "1 operation".to_owned(),
        n => format!("{n} operations"),
    };

    view! {
        column(class = "dpart-queue") {
            row(class = "dpart-queue__head") {
                text(class = "dpart-queue__title") {"Pending operations"}
                text(class = "dpart-queue__count") {{summary}}
                spacer()
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Xs,
                    class = "dpart-queue__undo",
                    disabled = empty,
                    a11y:keyboard_shortcut = "Ctrl+Z",
                    on:click = move |_| parts.undo()
                ) {
                    Lucide(icon = lucide::UNDO_2, size = IconSize::Sm)
                    "Undo last"
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Xs,
                    class = "dpart-queue__clear",
                    disabled = empty,
                    on:click = move |_| parts.clear()
                ) {
                    Lucide(icon = lucide::LIST_RESTART, size = IconSize::Sm)
                    "Clear all"
                }
            }
            box(class = "dpart-queue__body") {
                scroll(class = "dpart-queue__port", node_ref = parts.queue_port, a11y:role = {Role::List}, a11y:label = "Pending operations") {
                    box(class = "dpart-queue__rows", style:height = height) {
                        for id in move || ids(), key = |id: &u32| *id {
                            PendingRow(parts = parts, id = id)
                        }
                    }
                }
                column(class = "dpart-queue__empty", attr:data-shown = move || empty.get().then(|| "true".to_owned())) {
                    Lucide(icon = lucide::LIST_TODO, size = IconSize::Md)
                    text(class = "dpart-queue__empty-title") {"Nothing queued"}
                    text(class = "dpart-queue__empty-text") {
                        "Operations wait here, and the bar shows their result, until you apply them."
                    }
                }
            }
        }
    }
}
