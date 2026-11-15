//! The Quick Settings block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::quick_settings::QuickSettingsProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/quick_settings.rs",
    "block/shell.rs",
    "block/tiles.rs",
    "block/indicators.rs",
    "block/wifi.rs",
    "block/bluetooth.rs",
    "block/media.rs",
    "block/inbox.rs",
    "block/session.rs",
    "block/wallpaper.rs",
    "block/top_bar.rs",
    "block/panel_clock.rs",
    "block/share_indicator.rs",
    "block/tray_button.rs",
    "block/icon_slot.rs",
    "block/flyout.rs",
    "block/main_page.rs",
    "block/session_row.rs",
    "block/power_menu.rs",
    "block/brightness_slider.rs",
    "block/volume_slider.rs",
    "block/tile_grid.rs",
    "block/tile.rs",
    "block/media_card.rs",
    "block/album_art.rs",
    "block/notification_list.rs",
    "block/notification_heading.rs",
    "block/notification_row.rs",
    "block/sub_page.rs",
    "block/wifi_page.rs",
    "block/network_row.rs",
    "block/password_drawer.rs",
    "block/bluetooth_page.rs",
    "block/device_row.rs",
    "block/power_page.rs",
    "block/battery_card.rs",
    "block/sound_page.rs",
    "block/choice_row.rs",
    "block/screen_filters.rs",
    "block/lock_screen.rs",
    "block/end_session_dialog.rs",
    "block/blackout.rs",
    "block/format.rs",
    "block/data.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Quick Settings",
            lead = "A control-centre flyout with tiles, sliders, a media player and notifications, \
                    plus Wi-Fi, Bluetooth, power and sound sub-pages.",
            trail = vec!["Blocks", "System"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                QuickSettings()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "slider") {"Slider"}
                    PageLink(to = "switch") {"Switch"}
                    PageLink(to = "button") {"Button"}
                    PageLink(to = "avatar") {"Avatar"}
                    PageLink(to = "progress") {"Progress"}
                    PageLink(to = "spinner") {"Spinner"}
                    PageLink(to = "input") {"Input"}
                    PageLink(to = "radio-group") {"Radio Group"}
                    PageLink(to = "dropdown-menu") {"Dropdown Menu"}
                }
                Prose(text = "The sub-pages stay mounted in one grid cell and slide over the main \
                    page, so the Wi-Fi list keeps its scroll position and a Bluetooth scan \
                    continues in the background.")
            }
        }
    }
}
