//! Where the pages fall on a printed sheet, in preview pixels.

use super::data::Paper;

/// The room the preview has for a sheet, in CSS pixels.
pub const ROOM: (f32, f32) = (268.0, 300.0);
/// The gap between pages that share a sheet.
const GUTTER: f32 = 6.0;

/// A sheet as the preview draws it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Sheet {
    pub width: f32,
    pub height: f32,
    pub margin: f32,
    pub columns: u32,
    pub rows: u32,
    /// One page's box inside its cell.
    pub page_width: f32,
    pub page_height: f32,
}

/// Lays out a sheet of `paper` with `per_sheet` pages, as large as the preview's room allows.
/// One page fills the printable area; several keep the document's own proportions and sit in a
/// grid that follows the sheet's longer side.
pub fn sheet(paper: Paper, landscape: bool, margin_mm: f32, per_sheet: u32) -> Sheet {
    let (paper_w, paper_h) = if landscape {
        (paper.height, paper.width)
    } else {
        (paper.width, paper.height)
    };
    let fit = (ROOM.0 / paper_w).min(ROOM.1 / paper_h);
    let (width, height) = (paper_w * fit, paper_h * fit);
    let margin = margin_mm * fit;
    let tall = height >= width;
    let (columns, rows) = match (per_sheet, tall) {
        (2, true) => (1, 2),
        (2, false) => (2, 1),
        (4, _) => (2, 2),
        (6, true) => (2, 3),
        (6, false) => (3, 2),
        _ => (1, 1),
    };
    let gutter = if per_sheet > 1 { GUTTER } else { 0.0 };
    let cell_w = (width - 2.0 * margin - gutter * (columns - 1) as f32) / columns as f32;
    let cell_h = (height - 2.0 * margin - gutter * (rows - 1) as f32) / rows as f32;
    let (page_width, page_height) = if per_sheet == 1 {
        (cell_w, cell_h)
    } else {
        let aspect = paper.width / paper.height;
        let w = cell_w.min(cell_h * aspect);
        (w, w / aspect)
    };
    Sheet {
        width,
        height,
        margin,
        columns,
        rows,
        page_width,
        page_height,
    }
}
