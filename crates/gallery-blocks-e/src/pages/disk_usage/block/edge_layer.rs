use zgui::prelude::*;
use zgui::{component, view};

use super::paint::Paint;
use super::usage::Usage;

/// A hairline around every folder, over the files, so the nesting stays legible where files
/// of one colour meet across a folder's edge.
#[component]
pub fn EdgeLayer(usage: Usage) -> impl IntoView {
    let canvas = zgui::elements::canvas()
        .class("dusage-layer__canvas")
        .draw(move |cx| {
            let frame = usage.frame.get();
            let mut paint = Paint::default();
            for drawn in frame.cells.iter().filter(|d| d.cell.folder) {
                paint.add(
                    drawn.cell.rect.inset(1.0, 1.0, 1.0, 1.0),
                    drawn.presence,
                    3.0,
                );
            }
            paint.stroke(cx.scene, 1.0);
        });

    view! {
        box(class = "dusage-layer dusage-layer--edges") { {canvas.into_view()} }
    }
}
