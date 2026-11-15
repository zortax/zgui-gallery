use zgui::canvas::{Brush, ShapeBuilder};
use zgui::elements::kurbo::BezPath;
use zgui::prelude::*;
use zgui::{component, view};

use super::usage::{Usage, View};

/// What the sunburst marks over its segments: the collected entries, with everything inside
/// them, washed in the collector's colour, and the hovered or dragged segment outlined.
#[component]
pub fn SunMarks(usage: Usage) -> impl IntoView {
    let collected = zgui::elements::canvas()
        .class("dusage-layer__canvas")
        .draw(move |cx| {
            if usage.view.get() != View::Sunburst {
                return;
            }
            let rings = usage.rings();
            let segments = usage.segments.get();
            let tree = usage.tree();
            let mut path = BezPath::new();
            usage.collected.with(|held| {
                for seg in segments.iter() {
                    if held.iter().any(|&h| tree.within(seg.id, h)) {
                        path.extend(rings.outline(seg));
                    }
                }
            });
            if !path.elements().is_empty() {
                cx.scene.push(
                    ShapeBuilder::new(path)
                        .fill(Brush::Inherited { alpha: 0.5 })
                        .build(),
                );
            }
        });
    let pointed = zgui::elements::canvas()
        .class("dusage-layer__canvas")
        .draw(move |cx| {
            if usage.view.get() != View::Sunburst {
                return;
            }
            let dragged = usage.drag.with(|d| d.map(|d| d.id));
            let Some(id) = dragged.or_else(|| usage.hovered.get()) else {
                return;
            };
            let rings = usage.rings();
            let segments = usage.segments.get();
            let Some(seg) = segments.iter().find(|s| s.id == id) else {
                return;
            };
            let outline = rings.outline(seg);
            cx.scene.push(
                ShapeBuilder::new(outline.clone())
                    .fill(Brush::Inherited { alpha: 0.18 })
                    .build(),
            );
            cx.scene.push(
                ShapeBuilder::new(outline)
                    .stroke(Brush::Inherited { alpha: 1.0 }, 2.0)
                    .build(),
            );
        });

    view! {
        box(class = "dusage-layer dusage-layer--marks") {
            box(class = "dusage-layer dusage-layer--collected") { {collected.into_view()} }
            box(class = "dusage-layer dusage-layer--pointed") { {pointed.into_view()} }
        }
    }
}
