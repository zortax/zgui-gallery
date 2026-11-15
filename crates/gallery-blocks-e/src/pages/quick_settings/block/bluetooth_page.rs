use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::DEVICES;
use super::device_row::DeviceRowProps;
use super::shell::{Page, Shell};
use super::sub_page::SubPageProps;
use super::tiles::Tile;

/// The Bluetooth page: the paired devices, then the ones a scan finds nearby.
///
/// Both headings and every device are placed with `translateY` in one list. A device found by
/// the scan fades in at the end, and one that is paired slides up into the paired devices while
/// the second heading slides down to make room. The scan's spinner and the Scan button share a
/// slot in that heading.
#[component]
pub fn BluetoothPage(shell: Shell) -> impl IntoView {
    let bt = shell.bluetooth;
    let off = move || !bt.on.get();
    let height = move || Some(format!("{}px", bt.height()));
    let others = move || Some(format!("translateY({}px)", bt.others_top()));
    let scanning = move || bt.scanning.get();

    view! {
        SubPage(shell = shell, page = Page::Bluetooth, title = "Bluetooth", tile = Tile::Bluetooth, footer = "Bluetooth Settings") {
            box(class = "qs-list", attr:data-off = move || Some(off().to_string())) {
                box(class = "qs-list__scroll") {
                    box(class = "qs-bt", style:height = height) {
                        row(class = "qs-bt__heading") {
                            text {"Devices"}
                        }
                        row(class = "qs-bt__heading", style:transform = others) {
                            text {"Other Devices"}
                            stack(class = "qs-bt__scan", attr:data-scanning = move || Some(scanning().to_string())) {
                                row(class = "qs-bt__scan-item qs-bt__scan-item--busy") {
                                    Spinner(label = "Scanning")
                                    text {"Scanning"}
                                }
                                Button(
                                    variant = ButtonVariant::Ghost,
                                    size = ButtonSize::Xs,
                                    class = "qs-bt__scan-item qs-bt__scan-item--again",
                                    disabled = Signal::derive_local(move || scanning() || off()),
                                    on:click = move |_| bt.scan()
                                ) {
                                    Lucide(icon = lucide::REFRESH_CW)
                                    text {"Scan"}
                                }
                            }
                        }
                        for index in move || (0..DEVICES.len()).collect::<Vec<_>>(), key = |i: &usize| *i {
                            DeviceRow(shell = shell, index = index)
                        }
                    }
                }
                column(class = "qs-list__off") {
                    Lucide(icon = lucide::BLUETOOTH_OFF)
                    text(class = "qs-list__off-title") {"Bluetooth is off"}
                    text {"Turn it on to connect your devices."}
                }
            }
        }
    }
}
