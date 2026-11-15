use zgui::prelude::*;
use zgui::{component, view};

use super::bluetooth_page::BluetoothPageProps;
use super::main_page::MainPageProps;
use super::power_page::PowerPageProps;
use super::shell::Shell;
use super::sound_page::SoundPageProps;
use super::wifi_page::WifiPageProps;

/// The quick settings flyout, under the tray button.
///
/// It has one fixed size. Its pages share one grid cell: the main page and the four sub-pages
/// are all mounted, and opening one slides it in from the right while the main page slides out
/// to the left, so nothing outside the panel ever learns that its content changed. Opening and
/// closing scale and fade it from the corner under the tray button.
#[component]
pub fn Flyout(shell: Shell) -> impl IntoView {
    view! {
        box(
            class = "qs-flyout",
            attr:data-open = move || Some(shell.open.get().to_string()),
            a11y:role = {Role::Group},
            a11y:label = "Quick settings"
        ) {
            box(class = "qs-flyout__pages") {
                MainPage(shell = shell)
                WifiPage(shell = shell)
                BluetoothPage(shell = shell)
                PowerPage(shell = shell)
                SoundPage(shell = shell)
            }
        }
    }
}
