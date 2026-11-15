use zgui::prelude::*;
use zgui::reactive::Memo;
use zgui::{component, view};

use super::client::Client;
use super::piece_layer::{Cells, PieceLayerProps};
use super::pieces::Piece;

/// Every piece of the selected transfer as a cell, coloured by whether it is there, arriving,
/// missing or skipped. It fills in as the transfer downloads.
///
/// The map has a fixed box whether or not anything is selected, and the four layers are four
/// canvases stacked in it, each drawn from a memo of its own cells.
#[component]
pub fn PiecesMap(client: Client) -> impl IntoView {
    let layer = move |which: Piece, skipped: bool| {
        Memo::new(move |_| {
            client
                .with_selected(|t| Cells {
                    count: t.pieces.state.len(),
                    cells: t.layer(which, skipped),
                })
                .unwrap_or_default()
        })
    };
    let empty = move || client.selected.get().is_none();

    view! {
        box(class = "xfer-pieces", a11y:role = {Role::Image}, a11y:label = "Pieces map") {
            PieceLayer(cells = layer(Piece::Missing, false), tone = "missing")
            PieceLayer(cells = layer(Piece::Missing, true), tone = "skipped")
            PieceLayer(cells = layer(Piece::Have, false), tone = "have")
            PieceLayer(cells = layer(Piece::Partial, false), tone = "partial")
            box(class = "xfer-pieces__empty", attr:data-shown = move || empty().then(|| "true".to_owned())) {
                "Select a transfer to see its pieces"
            }
        }
    }
}
