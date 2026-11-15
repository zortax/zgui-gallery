use zgui::canvas::{Brush, ShapeBuilder};
use zgui::prelude::*;
use zgui::{component, view};

use super::kind::Kind;
use super::sunburst::RINGS;
use super::usage::{Usage, View};

/// The sunburst's segments of one kind, as one canvas coloured by the style sheet. Outer rings
/// are drawn a little lighter, so the eye reads the rings as depth. It draws only while the
/// sunburst shows, and the type filter dims it as it does the treemap's layers.
#[component]
pub fn SunLayer(usage: Usage, kind: Kind) -> impl IntoView {
    let canvas = zgui::elements::canvas()
        .class("dusage-layer__canvas")
        .draw(move |cx| {
            if usage.view.get() != View::Sunburst {
                return;
            }
            let rings = usage.rings();
            let segments = usage.segments.get();
            // One path per ring, so each ring has its own strength.
            let mut paths = vec![zgui::elements::kurbo::BezPath::new(); usize::from(RINGS)];
            for seg in segments.iter().filter(|s| s.kind == kind) {
                paths[usize::from(seg.ring - 1)].extend(rings.outline(seg));
            }
            for (ring, path) in paths.into_iter().enumerate() {
                if path.elements().is_empty() {
                    continue;
                }
                let alpha = 1.0 - ring as f32 * 0.09;
                cx.scene.push(
                    ShapeBuilder::new(path)
                        .fill(Brush::Inherited { alpha })
                        .build(),
                );
            }
        });
    let dim = move || Usage::dims(&usage.filters(), kind).then(|| "true".to_owned());

    view! {
        box(class = "dusage-layer", attr:data-kind = kind.key(), attr:data-dim = dim) {
            {canvas.into_view()}
        }
    }
}
