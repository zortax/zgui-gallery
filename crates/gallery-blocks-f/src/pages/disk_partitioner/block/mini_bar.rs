use zgui::prelude::*;
use zgui::{component, view};

use super::geometry::layout;
use super::model::SegKey;
use super::partitioner::Partitioner;
use super::plan::segments;

/// One piece of the strip: what it is, where it is drawn, and its file system's colour.
#[derive(Clone, PartialEq, Eq, Hash)]
struct Piece {
    key: SegKey,
    left: String,
    width: String,
    fs: &'static str,
}

/// A device's partitions as a thin strip, laid out like the big bar and showing the pending
/// operations' result. Free space is hatched. A piece that changes is simply built again.
#[component]
pub fn MiniBar(parts: Partitioner, device: usize) -> impl IntoView {
    let pieces = move || {
        parts.preview.with(|p| {
            let segs = segments(device, p);
            layout(&segs)
                .into_iter()
                .zip(segs)
                .map(|((key, span), seg)| {
                    let (left, width) = span.css();
                    let fs = seg.part.map_or("free", |p| p.fs.slug());
                    Piece {
                        key,
                        left,
                        width,
                        fs,
                    }
                })
                .collect::<Vec<_>>()
        })
    };

    view! {
        box(class = "dpart-mini", a11y:hidden = true) {
            for piece in move || pieces(), key = |p: &Piece| p.clone() {
                box(
                    class = "dpart-mini__piece",
                    attr:data-fs = {Some(piece.fs.to_owned())},
                    style:left = {Some(piece.left.clone())},
                    style:width = {Some(piece.width.clone())}
                )
            }
        }
    }
}
