use zgui::prelude::*;
use zgui::{component, view};

use super::panel_clock::PanelClockProps;
use super::share_indicator::ShareIndicatorProps;
use super::shell::Shell;
use super::tray_button::TrayButtonProps;

/// The panel along the top of the screen: which workspace is in use, the clock in the middle,
/// and the tray.
#[component]
pub fn TopBar(shell: Shell) -> impl IntoView {
    view! {
        box(class = "qs-bar", a11y:role = {Role::Toolbar}, a11y:label = "Top panel") {
            row(class = "qs-bar__start") {
                row(class = "qs-bar__workspaces", a11y:role = {Role::Image}, a11y:label = "Workspace 1 of 3") {
                    box(class = "qs-bar__workspace", attr:data-current = "true")
                    box(class = "qs-bar__workspace")
                    box(class = "qs-bar__workspace")
                }
            }
            PanelClock(shell = shell)
            row(class = "qs-bar__end") {
                ShareIndicator(shell = shell)
                TrayButton(shell = shell)
            }
        }
    }
}
