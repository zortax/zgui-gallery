use zgui::prelude::*;
use zgui::{component, view};

use super::brightness_slider::BrightnessSliderProps;
use super::media_card::MediaCardProps;
use super::notification_list::NotificationListProps;
use super::session_row::SessionRowProps;
use super::shell::{Page, Shell};
use super::tile_grid::TileGridProps;
use super::volume_slider::VolumeSliderProps;

/// The flyout's main page: who is signed in, the two sliders, the tiles, the player and the
/// notifications, which take the space that is left.
#[component]
pub fn MainPage(shell: Shell) -> impl IntoView {
    view! {
        column(
            class = "qs-page qs-main",
            attr:data-place = move || Some(shell.place(Page::Main).to_owned())
        ) {
            SessionRow(shell = shell)
            column(class = "qs-levels") {
                BrightnessSlider(shell = shell)
                VolumeSlider(shell = shell)
            }
            TileGrid(shell = shell)
            MediaCard(shell = shell)
            NotificationList(shell = shell)
        }
    }
}
