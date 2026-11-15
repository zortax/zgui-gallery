use zgui::prelude::*;
use zgui::reactive::Memo;
use zgui::{component, view};

use super::format;
use super::partitioner::Partitioner;

/// Half the readout's width, which keeps it inside the bar at either end.
const HALF: f32 = 104.0;

/// The live sizes of a drag, floating above the edge being dragged. It is always there,
/// faded out, and has a fixed width, so neither the drag nor its numbers move anything.
#[component]
pub fn DragReadout(parts: Partitioner) -> impl IntoView {
    // The last drag is kept after it ends, so the numbers stay while the readout fades out.
    let last = Memo::new(move |prev: Option<&Option<super::drag::Drag>>| {
        parts.drag.get().or_else(|| prev.cloned().flatten())
    });
    let drag = move || last.get();
    let shown = move || parts.dragging().then(|| "true".to_owned());
    let left = move || {
        let width = parts.bar_px();
        drag().map(|d| {
            let x = (d.edge_at() as f32 * width).clamp(HALF, (width - HALF).max(HALF));
            format!("{x:.1}px")
        })
    };
    let title = move || {
        drag()
            .and_then(|d| parts.part(d.part))
            .map_or(String::new(), |p| {
                format!("/dev/{} · {}", Partitioner::name_of(&p), p.fs.name())
            })
    };
    let size = move || drag().map_or(String::new(), |d| format::size(d.size));
    let was = move || drag().map_or(String::new(), |d| format::size(d.from.1));
    let before = move || drag().map_or(String::new(), |d| format::size(d.gaps().0));
    let after = move || drag().map_or(String::new(), |d| format::size(d.gaps().1));

    view! {
        column(
            class = "dpart-readout",
            style:left = left,
            attr:data-shown = shown,
            a11y:live = zgui::vocab::Live::Polite
        ) {
            text(class = "dpart-readout__title") {{title}}
            row(class = "dpart-readout__line dpart-readout__line--size") {
                text {"New size"}
                text(class = "dpart-readout__num") {{size}}
            }
            row(class = "dpart-readout__line") {
                text {"Was"}
                text(class = "dpart-readout__num") {{was}}
            }
            row(class = "dpart-readout__line") {
                text {"Free before"}
                text(class = "dpart-readout__num") {{before}}
            }
            row(class = "dpart-readout__line") {
                text {"Free after"}
                text(class = "dpart-readout__num") {{after}}
            }
        }
    }
}
