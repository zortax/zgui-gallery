use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::data::DEVICES;
use super::model::OpKind;
use super::partitioner::Partitioner;

/// Every operation's row is this tall, in CSS pixels.
pub const OP_H: f32 = 28.0;

/// One queued operation: its place in the order, what it does, and the disk it is on. The
/// newest is marked as the one Undo takes back.
#[component]
pub fn PendingRow(parts: Partitioner, id: u32) -> impl IntoView {
    let op = parts
        .ops
        .with_untracked(|ops| ops.iter().find(|o| o.id == id).cloned())
        .expect("the list shows only queued operations");
    let at = move || parts.ops.with(|ops| ops.iter().position(|o| o.id == id));
    let last = move || at().is_some_and(|i| i + 1 == parts.ops.with(Vec::len));
    let icon = match op.kind {
        OpKind::Create { .. } => lucide::SQUARE_PLUS,
        OpKind::Delete => lucide::TRASH_2,
        OpKind::Resize { .. } => lucide::MOVE_HORIZONTAL,
        OpKind::Format { .. } => lucide::BRUSH_CLEANING,
        OpKind::Label { .. } => lucide::TAG,
        OpKind::Check => lucide::SHIELD_CHECK,
    };
    let kind = match op.kind {
        OpKind::Delete => "delete",
        _ => "change",
    };

    view! {
        row(
            class = "dpart-op",
            a11y:role = {Role::ListItem},
            a11y:label = {op.title.clone()},
            attr:data-kind = {Some(kind.to_owned())},
            attr:data-last = move || last().then(|| "true".to_owned()),
            style:transform = move || at().map(|i| format!("translateY({}px)", i as f32 * OP_H))
        ) {
            text(class = "dpart-op__index") {{move || at().map_or(String::new(), |i| format!("{:>2}", i + 1))}}
            box(class = "dpart-op__icon") { Lucide(icon = icon, size = IconSize::Sm) }
            text(class = "dpart-op__title") {{op.title.clone()}}
            text(class = "dpart-op__undo-hint") {"Undo takes this back"}
            text(class = "dpart-op__device") {{DEVICES[op.device].path()}}
        }
    }
}
