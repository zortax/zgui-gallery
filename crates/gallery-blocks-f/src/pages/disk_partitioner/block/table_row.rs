use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::Memo;
use zgui::{component, view};

use super::format;
use super::model::SegKey;
use super::partitioner::Partitioner;

/// Every row is this tall, in CSS pixels; rows are placed from it.
pub const ROW_H: f32 = 30.0;

/// One piece of the bar as a line of the table. Every cell is one line that ellipsizes; the
/// mounted and pending marks share one slot before the name, so a change of state changes
/// what the row shows and never its size.
#[component]
pub fn TableRow(parts: Partitioner, key: SegKey) -> impl IntoView {
    let seg = Memo::new(move |_| parts.row_seg(key));
    let part = move || seg.with(|s| s.as_ref().and_then(|s| s.part.clone()));
    let flag = |on: bool| on.then(|| "true".to_owned());
    let node = NodeRef::new();
    let selected = move || parts.selected.get() == Some(key);
    parts.active_row.track(node, selected);
    let place = move || {
        let at = parts
            .rows
            .with(|rows| rows.iter().position(|s| s.key == key))?;
        Some(format!("translateY({}px)", at as f32 * ROW_H))
    };
    let name = move || part().map_or("unallocated".to_owned(), |p| Partitioner::name_of(&p));
    let fs = move || part().map_or("unallocated", |p| p.fs.name());
    let slug = move || Some(part().map_or("free", |p| p.fs.slug()).to_owned());
    let mount = move || match part() {
        Some(p) if p.mounted => p.mount_point,
        _ => String::new(),
    };
    let label = move || part().map_or(String::new(), |p| p.label);
    let size = move || seg.with(|s| s.as_ref().map_or(String::new(), |s| format::size(s.size)));
    let usage = move |used: bool| {
        move || match part() {
            Some(p) if p.fs.holds_files() => format::size(if used {
                p.used
            } else {
                p.size - p.used.min(p.size)
            }),
            Some(_) => "—".to_owned(),
            None => String::new(),
        }
    };
    let flags = move || part().map_or(String::new(), |p| p.flags.to_owned());
    let mounted = move || flag(part().is_some_and(|p| p.mounted));
    let pending = move || flag(part().is_some_and(|p| p.pending));

    view! {
        row(
            node_ref = node,
            class = "dpart-tr",
            style:transform = place,
            tabindex = Focus::Programmatic,
            a11y:role = {Role::Row},
            a11y:label = move || format!("{}, {}, {}", name(), fs(), size()),
            a11y:selected = selected,
            attr:data-selected = move || flag(selected()),
            attr:data-free = move || flag(part().is_none()),
            on:pointer_down = move |ev| {
                if matches!(ev.button, Some(PointerButton::Primary | PointerButton::Secondary)) {
                    ev.prevent_default();
                    parts.select(key);
                    parts.table_port.focus();
                }
            },
            on:double_click = move |_| match key {
                SegKey::Part(_) => parts.open_resize(),
                SegKey::Free { .. } => parts.open_new(),
            }
        ) {
            row(class = "dpart-td dpart-td--name") {
                stack(class = "dpart-mark") {
                    box(class = "dpart-mark__icon", attr:data-shown = mounted) {
                        Lucide(icon = lucide::LOCK, size = IconSize::Sm)
                    }
                    box(class = "dpart-mark__icon dpart-mark__icon--pending", attr:data-shown = pending) {
                        Lucide(icon = lucide::CLOCK, size = IconSize::Sm)
                    }
                }
                text(class = "dpart-td__text") {{name}}
            }
            row(class = "dpart-td") {
                box(class = "dpart-swatch", attr:data-fs = slug)
                text(class = "dpart-td__text") {{fs}}
            }
            box(class = "dpart-td dpart-td--muted", attr:data-col = {Some("mount-point".to_owned())}) {{mount}}
            box(class = "dpart-td") {{label}}
            box(class = "dpart-td dpart-td--num") {{size}}
            box(class = "dpart-td dpart-td--num") {{usage(true)}}
            box(class = "dpart-td dpart-td--num", attr:data-col = {Some("unused".to_owned())}) {{usage(false)}}
            box(class = "dpart-td dpart-td--muted", attr:data-col = {Some("flags".to_owned())}) {{flags}}
        }
    }
}
