use zgui::prelude::*;
use zgui::{component, view};

use super::paint::Paint;
use super::usage::Usage;

/// The folders under everything else: each one's frame, a little stronger at every level
/// down, so nested folders read as panels inside panels.
#[component]
pub fn FolderLayer(usage: Usage) -> impl IntoView {
    let canvas = zgui::elements::canvas()
        .class("dusage-layer__canvas")
        .draw(move |cx| {
            let frame = usage.frame.get();
            let mut paint = Paint::default();
            for drawn in frame.cells.iter().filter(|d| d.cell.folder) {
                let alpha = (0.55 + 0.1 * f64::from(drawn.cell.depth)).min(1.0);
                paint.add(
                    drawn.cell.rect.inset(0.5, 0.5, 0.5, 0.5),
                    alpha * drawn.presence,
                    3.0,
                );
            }
            paint.fill(cx.scene);
        });

    view! {
        box(class = "dusage-layer dusage-layer--folders") { {canvas.into_view()} }
    }
}
