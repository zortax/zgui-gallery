use zgui::prelude::*;
use zgui::{component, view};

use super::activities_button::ActivitiesButtonProps;
use super::app_name::AppNameProps;
use super::desktop::Desktop;
use super::panel_clock::PanelClockProps;
use super::system_menu::SystemMenuProps;

/// The panel along the top of the screen: the overview button and the application in front,
/// the clock in the middle, and the system menu with the tray.
#[component]
pub fn TopPanel(desktop: Desktop) -> impl IntoView {
    view! {
        box(class = "de-panel", a11y:role = {Role::Toolbar}, a11y:label = "Top panel") {
            row(class = "de-panel__start") {
                ActivitiesButton(desktop = desktop)
                AppName(desktop = desktop)
            }
            PanelClock(desktop = desktop)
            row(class = "de-panel__end") {
                SystemMenu(desktop = desktop)
            }
        }
    }
}
