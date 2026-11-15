use zgui::prelude::*;
use zgui::{component, view};

use super::format;

/// One piece of a strip: its file system's colour (or `free`), where it is drawn, how much of
/// it is used, and its size as a label.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct StripPiece {
    fs: &'static str,
    left: String,
    width: String,
    used: Option<String>,
    label: String,
}

/// Lays pieces of (size in MiB, file system, used share) out in proportion, leaving out the
/// empty ones.
pub fn pieces(of: &[(u64, &'static str, Option<f64>)]) -> Vec<StripPiece> {
    let total: u64 = of.iter().map(|p| p.0).sum::<u64>().max(1);
    let mut at = 0;
    of.iter()
        .filter(|p| p.0 > 0)
        .map(|&(size, fs, used)| {
            let piece = StripPiece {
                fs,
                left: format!("{:.4}%", at as f64 / total as f64 * 100.0),
                width: format!("{:.4}%", size as f64 / total as f64 * 100.0),
                used: used.map(|u| format!("{:.2}%", u * 100.0)),
                label: format::size(size),
            };
            at += size;
            piece
        })
        .collect()
}

/// A stretch of disk drawn like the device bar, for a dialog's preview. A piece that changes
/// is simply built again.
#[component]
pub fn Strip(
    pieces: Signal<Vec<StripPiece>, LocalStorage>,
    #[prop(into, optional)] class: Classes,
) -> impl IntoView {
    view! {
        box(class = "dpart-strip", class = class, a11y:hidden = true) {
            for piece in move || pieces.get(), key = |p: &StripPiece| p.clone() {
                box(
                    class = "dpart-strip__piece",
                    attr:data-fs = {Some(piece.fs.to_owned())},
                    style:left = {Some(piece.left.clone())},
                    style:width = {Some(piece.width.clone())}
                ) {
                    box(class = "dpart-strip__used", style:width = {piece.used.clone()})
                    box(class = "dpart-strip__label") {{piece.label.clone()}}
                }
            }
        }
    }
}
