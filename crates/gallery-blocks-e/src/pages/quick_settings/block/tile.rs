use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::icon_slot::IconSlotProps;
use super::shell::Shell;
use super::tiles::Tile;

/// One tile: its toggle, with the icon, the name and a line of state, and for Wi-Fi, Bluetooth
/// and the power mode an arrow that opens the tile's page.
///
/// On and off differ only in colour, the state line ellipsizes, and the icon swaps inside its
/// slot, so a tile never changes size, whatever it says.
#[component]
pub fn TileButton(shell: Shell, tile: Tile) -> impl IntoView {
    let on = move || shell.tile_on(tile);
    let icon = Signal::derive_local(move || shell.tile_icon(tile));
    let arrow = NodeRef::new();
    let page = tile.page();

    view! {
        row(
            class = "qs-tile",
            attr:data-tile = tile.key(),
            attr:data-on = move || Some(on().to_string()),
            attr:data-split = move || page.is_some().then(|| "true".to_owned())
        ) {
            control(
                class = "qs-tile__toggle",
                tabindex = Focus::Sequential,
                a11y:role = {Role::Button},
                a11y:label = tile.name(),
                a11y:toggled_on = on,
                a11y:description = move || shell.tile_summary(tile),
                on:click = move |_| shell.toggle_tile(tile)
            ) {
                IconSlot(icons = tile.icons(), shown = icon, class = "qs-tile__icon")
                column(class = "qs-tile__text") {
                    text(class = "qs-tile__name") {{tile.name()}}
                    text(class = "qs-tile__state") {{move || shell.tile_summary(tile)}}
                }
            }
            if move || page.is_some() {
                control(
                    class = "qs-tile__arrow",
                    node_ref = arrow,
                    tabindex = Focus::Sequential,
                    a11y:role = {Role::Button},
                    a11y:label = format!("{} settings", tile.name()),
                    on:click = move |_| {
                        if let Some(page) = page {
                            shell.show(page, arrow);
                        }
                    }
                ) {
                    Lucide(icon = lucide::CHEVRON_RIGHT)
                }
            } else {}
        }
    }
}
