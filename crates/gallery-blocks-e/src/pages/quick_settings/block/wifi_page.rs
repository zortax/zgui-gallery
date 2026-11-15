use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::data::NETWORKS;
use super::network_row::NetworkRowProps;
use super::shell::{Page, Shell};
use super::sub_page::SubPageProps;
use super::tiles::Tile;

/// The Wi-Fi page: the networks in range, strongest first, each with its signal and a lock
/// when it has a password.
///
/// The list scrolls with `overflow-y: scroll`, so its gutter is there from the start and a row
/// opening for a password never makes it narrower. With Wi-Fi off the rows stay where they are,
/// dimmed and disabled, under a note that floats over them.
#[component]
pub fn WifiPage(shell: Shell) -> impl IntoView {
    let off = move || !shell.wifi.on.get();

    view! {
        SubPage(shell = shell, page = Page::Wifi, title = "Wi-Fi", tile = Tile::Wifi, footer = "Wi-Fi Settings") {
            box(class = "qs-list", attr:data-off = move || Some(off().to_string())) {
                column(class = "qs-list__scroll", a11y:role = {Role::List}, a11y:label = "Networks") {
                    for index in move || (0..NETWORKS.len()).collect::<Vec<_>>(), key = |i: &usize| *i {
                        NetworkRow(shell = shell, index = index)
                    }
                }
                column(class = "qs-list__off") {
                    Lucide(icon = lucide::WIFI_OFF)
                    text(class = "qs-list__off-title") {"Wi-Fi is off"}
                    text {"Turn it on to see networks in range."}
                }
            }
        }
    }
}
