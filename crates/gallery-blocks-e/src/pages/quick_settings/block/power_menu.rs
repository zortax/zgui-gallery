use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::session::{Ending, Surface};
use super::shell::Shell;

/// The power button and its menu: suspend, or end the session in one of three ways, each of
/// which asks first.
///
/// The shell holds whether the menu is open, so locking the screen or ending the session
/// closes it rather than leaving it over the lock screen.
#[component]
pub fn PowerMenu(shell: Shell) -> impl IntoView {
    let end = move |ending: Ending| UnsyncCallback::new(move |()| shell.ask_to_end(ending));

    view! {
        DropdownMenu(open = shell.surface_open(Surface::PowerMenu)) {
            DropdownMenuTrigger(
                variant = ButtonVariant::Secondary,
                size = ButtonSize::Icon,
                class = "qs-round qs-session__power",
                a11y:label = "Power off or log out"
            ) {
                Lucide(icon = lucide::POWER)
            }
            DropdownMenuContent(placement = Placement::new(Side::Bottom, Align::End), class = "qs-power-menu") {
                MenuItem(class = "qs-power-menu__suspend", on_select = UnsyncCallback::new(move |()| shell.suspend())) {
                    Lucide(icon = lucide::MOON)
                    "Suspend"
                }
                MenuItem(class = "qs-power-menu__restart", on_select = end(Ending::Restart)) {
                    Lucide(icon = lucide::ROTATE_CW)
                    "Restart…"
                }
                MenuItem(class = "qs-power-menu__power-off", on_select = end(Ending::PowerOff)) {
                    Lucide(icon = lucide::POWER)
                    "Power Off…"
                }
                MenuSeparator()
                MenuItem(class = "qs-power-menu__log-out", on_select = end(Ending::LogOut)) {
                    Lucide(icon = lucide::LOG_OUT)
                    "Log Out…"
                }
            }
        }
    }
}
