use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::Memo;
use zgui::{component, view};

use super::drag::Edge;
use super::edge_handle::EdgeHandleProps;
use super::format;
use super::model::SegKey;
use super::partitioner::Partitioner;
use super::reasons::Action;

/// Below this many pixels a piece shows no name, and below the next no size either.
const ROOM_FOR_NAME: f32 = 100.0;
const ROOM_FOR_SIZE: f32 = 84.0;

/// One piece of the bar: tinted by its file system, filled as far as it is used, hatched when
/// it is free space or has operations pending, and named with its size when it has room. The
/// selected partition, when it can be resized, has a handle on each edge.
#[component]
pub fn Segment(parts: Partitioner, key: SegKey) -> impl IntoView {
    let seg = Memo::new(move |_| parts.seg(key));
    let part = move || seg.with(|s| s.as_ref().and_then(|s| s.part.clone()));
    let flag = |on: bool| on.then(|| "true".to_owned());
    let span = move || parts.span(key);
    let px = move || span().map_or(0.0, |s| s.width as f32 * parts.bar_px());
    let room = move || match px() {
        w if w >= ROOM_FOR_NAME => Some("full".to_owned()),
        w if w >= ROOM_FOR_SIZE => Some("size".to_owned()),
        _ => None,
    };
    let used = move || {
        part()
            .filter(|p| p.fs.holds_files())
            .map(|p| format!("{:.2}%", p.used as f64 / p.size.max(1) as f64 * 100.0))
    };
    let name = move || match part() {
        Some(p) if !p.label.is_empty() => p.label,
        Some(p) => Partitioner::name_of(&p),
        None => "unallocated".to_owned(),
    };
    let size = move || seg.with(|s| s.as_ref().map_or(String::new(), |s| format::size(s.size)));
    let fs = move || Some(part().map_or("free", |p| p.fs.slug()).to_owned());
    let id = match key {
        SegKey::Part(id) => Some(id),
        SegKey::Free { .. } => None,
    };
    // Handles only on the selected partition, and only when a drag could change it: not
    // mounted, and resizable. Two neighbours share an edge, so the selection says whose it is.
    let selected = move || parts.selected.get() == Some(key);
    let grips =
        move || id.is_some() && selected() && parts.why_not_for(key, Action::Resize).is_none();
    let label = move || format!("{}, {}", name(), size());
    // A class naming the piece, which stays with it however the bar around it changes.
    let named = match key {
        SegKey::Part(id) => format!("dpart-seg dpart-seg--p{id}"),
        SegKey::Free { after, .. } => format!("dpart-seg dpart-seg--free{after}"),
    };

    view! {
        box(
            class = named,
            style:left = move || span().map(|s| s.css().0),
            style:width = move || span().map(|s| s.css().1),
            attr:data-fs = fs,
            attr:data-selected = move || flag(selected()),
            attr:data-pending = move || flag(part().is_some_and(|p| p.pending)),
            attr:data-room = room,
            a11y:label = label,
            on:pointer_down = move |ev| {
                if matches!(ev.button, Some(PointerButton::Primary | PointerButton::Secondary)) {
                    ev.prevent_default();
                    parts.select(key);
                    parts.table_port.focus();
                }
            },
            on:double_click = move |_| match id {
                Some(_) => parts.open_resize(),
                None => parts.open_new(),
            }
        ) {
            box(class = "dpart-seg__clip") {
                box(class = "dpart-seg__used", style:width = used)
                box(class = "dpart-seg__hatch")
                column(class = "dpart-seg__label") {
                    row(class = "dpart-seg__name") {
                        if move || part().is_some_and(|p| p.mounted) {
                            Lucide(icon = lucide::LOCK, size = IconSize::Sm)
                        } else {}
                        text {{name}}
                    }
                    text(class = "dpart-seg__size") {{size}}
                }
            }
            if move || grips() {
                EdgeHandle(parts = parts, id = id.unwrap_or_default(), edge = Edge::Start)
                EdgeHandle(parts = parts, id = id.unwrap_or_default(), edge = Edge::End)
            } else {}
        }
    }
}
