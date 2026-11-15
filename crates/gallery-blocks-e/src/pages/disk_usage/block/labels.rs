use zgui::prelude::*;
use zgui::{component, view};

use super::cell_label::CellLabelProps;
use super::squarify::Cell;
use super::tree::Id;
use super::usage::Usage;

/// The smallest file cell that gets its name and size, in CSS pixels.
const MIN_WIDTH: f64 = 60.0;
const MIN_HEIGHT: f64 = 34.0;
/// No more names than this, largest first, however many cells qualify.
const MOST: usize = 140;

/// Whether a cell is big enough to be named: a folder with a strip, or a large file.
fn named(cell: &Cell) -> bool {
    if cell.folder {
        cell.header
    } else {
        cell.rect.w >= MIN_WIDTH && cell.rect.h >= MIN_HEIGHT
    }
}

/// The names over the map. A canvas draws no text, so every cell big enough for one gets a
/// text element laid over it. The memo lists those cells from the layout the map is heading
/// for, and the keyed list keeps a label for as long as its cell keeps qualifying.
#[component]
pub fn Labels(usage: Usage) -> impl IntoView {
    let shown = Memo::new(move |_| {
        let layout = usage.layout.get();
        let mut cells: Vec<&Cell> = layout.iter().filter(|c| named(c)).collect();
        cells.sort_by(|a, b| (b.rect.w * b.rect.h).total_cmp(&(a.rect.w * a.rect.h)));
        // Keyed by volume as well: the same index names another entry on another volume.
        let volume = usage.volume.get();
        let mut ids: Vec<(usize, Id)> = cells.iter().take(MOST).map(|c| (volume, c.id)).collect();
        ids.sort_unstable();
        ids
    });

    view! {
        box(class = "dusage-labels", a11y:hidden = true) {
            for entry in move || shown.get(), key = |entry: &(usize, Id)| *entry {
                CellLabel(usage = usage, id = entry.1)
            }
        }
    }
}
