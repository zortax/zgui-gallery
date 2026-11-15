use zgui::prelude::*;
use zgui::{component, view};

use super::drag_readout::DragReadoutProps;
use super::legend::LegendProps;
use super::model::SegKey;
use super::partitioner::Partitioner;
use super::segment::SegmentProps;

/// The shown disk as a bar of its partitions and free space, with what each file system's
/// colour means under it. Pieces are placed by percentages of the bar, so the bar's own size
/// never depends on what is in it; a drag's readout floats above it.
#[component]
pub fn PartitionMap(parts: Partitioner) -> impl IntoView {
    let keys = move || {
        parts
            .segs
            .with(|segs| segs.iter().map(|s| s.key).collect::<Vec<_>>())
    };
    let dragging = move || parts.dragging().then(|| "true".to_owned());

    view! {
        column(class = "dpart-map") {
            box(class = "dpart-map__frame") {
                box(
                    class = "dpart-bar",
                    node_ref = parts.bar,
                    attr:data-dragging = dragging,
                    a11y:role = {Role::Group},
                    a11y:label = move || format!("Partitions of {}", parts.dev().path())
                ) {
                    for key in move || keys(), key = |k: &SegKey| *k {
                        Segment(parts = parts, key = key)
                    }
                }
                DragReadout(parts = parts)
            }
            Legend()
        }
    }
}
