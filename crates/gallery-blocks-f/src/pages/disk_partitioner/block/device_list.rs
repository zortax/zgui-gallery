use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_primitives::{Orientation, RovingFocusProps};

use super::data::DEVICES;
use super::device_row::DeviceRowProps;
use super::partitioner::Partitioner;

/// The disks, one row each, and a note on the one the session runs from. The list is a tab
/// list: one stop for Tab, with the arrows moving between the disks.
#[component]
pub fn DeviceList(parts: Partitioner) -> impl IntoView {
    view! {
        column(class = "dpart-devices") {
            text(class = "dpart-devices__heading") {"Devices"}
            // One tab stop for the disks; the arrow keys move between them and show each.
            RovingFocus(
                orientation = Orientation::Vertical,
                wrap = false,
                class = "dpart-devices__list",
                a11y:role = {Role::TabList},
                a11y:label = "Devices"
            ) {
                for index in move || (0..DEVICES.len()).collect::<Vec<_>>(), key = |i: &usize| *i {
                    DeviceRow(parts = parts, index = index)
                }
            }
            spacer()
            row(class = "dpart-devices__note") {
                Lucide(icon = lucide::INFO, size = IconSize::Sm)
                box(class = "dpart-devices__note-text") {
                    "Running from /dev/sdb. Its partitions are in use and cannot be changed."
                }
            }
        }
    }
}
