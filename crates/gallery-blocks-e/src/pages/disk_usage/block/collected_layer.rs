use zgui::prelude::*;
use zgui::{component, view};

use super::paint::Paint;
use super::usage::Usage;

/// What is in the collector, marked on the map: a wash over each collected entry and a
/// ring around it.
#[component]
pub fn CollectedLayer(usage: Usage) -> impl IntoView {
    let wash = zgui::elements::canvas()
        .class("dusage-layer__canvas")
        .draw(move |cx| {
            let frame = usage.frame.get();
            let mut fill = Paint::default();
            usage.collected.with(|collected| {
                for id in collected {
                    if let Some(drawn) = frame.get(*id) {
                        fill.add(
                            drawn.cell.rect.inset(0.5, 0.5, 0.5, 0.5),
                            0.42 * drawn.presence,
                            2.0,
                        );
                    }
                }
            });
            fill.fill(cx.scene);
        });
    let ring = zgui::elements::canvas()
        .class("dusage-layer__canvas")
        .draw(move |cx| {
            let frame = usage.frame.get();
            let mut edge = Paint::default();
            usage.collected.with(|collected| {
                for id in collected {
                    if let Some(drawn) = frame.get(*id) {
                        edge.add(
                            drawn.cell.rect.inset(1.5, 1.5, 1.5, 1.5),
                            drawn.presence,
                            2.0,
                        );
                    }
                }
            });
            edge.stroke(cx.scene, 2.0);
        });

    view! {
        box(class = "dusage-layer dusage-layer--collected") {
            {wash.into_view()}
            {ring.into_view()}
        }
    }
}
