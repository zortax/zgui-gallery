use zgui::prelude::*;
use zgui::{component, view};

use super::shell::Shell;
use super::tile::TileButtonProps;
use super::tiles::Tile;

/// The tiles, two to a row.
#[component]
pub fn TileGrid(shell: Shell) -> impl IntoView {
    view! {
        box(class = "qs-tiles", a11y:role = {Role::Group}, a11y:label = "Quick settings") {
            for tile in move || Tile::ALL.to_vec(), key = |tile: &Tile| *tile {
                TileButton(shell = shell, tile = tile)
            }
        }
    }
}
