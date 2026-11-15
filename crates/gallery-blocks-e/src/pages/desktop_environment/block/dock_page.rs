use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::desktop::Desktop;
use super::prefs::Buttons;
use super::setting_row::SettingRowProps;

/// The dock and the windows: magnification, the desktop icons, and which side the window
/// buttons are on.
#[component]
pub fn DockPage(desktop: Desktop) -> impl IntoView {
    let prefs = desktop.prefs;
    let side = Binding::controlled(
        Signal::derive_local(move || {
            vec![match prefs.buttons.get() {
                Buttons::Right => "right".to_owned(),
                Buttons::Left => "left".to_owned(),
            }]
        }),
        move |values: Vec<String>| match values.first().map(String::as_str) {
            Some("left") => prefs.buttons.set(Buttons::Left),
            Some("right") => prefs.buttons.set(Buttons::Right),
            _ => {}
        },
    );

    view! {
        scroll(class = "de-settings__scroll") {
            column(class = "de-settings__content") {
                text(class = "de-settings__heading") {"Dock"}
                SettingRow(title = "Magnify icons", detail = "Icons grow as the pointer passes over the dock") {
                    Switch(checked = prefs.magnify, size = SwitchSize::Sm, class = "de-settings__magnify")
                }
                text(class = "de-settings__heading") {"Desktop"}
                SettingRow(title = "Desktop icons", detail = "Home, Trash and folders on the desktop") {
                    Switch(checked = prefs.show_icons, size = SwitchSize::Sm, class = "de-settings__icons")
                }
                text(class = "de-settings__heading") {"Windows"}
                SettingRow(title = "Title bar buttons", detail = "Where minimize, maximize and close go") {
                    ToggleGroup(value = side, variant = ToggleVariant::Outline, size = ToggleSize::Sm, label = "Title bar buttons") {
                        ToggleGroupItem(value = "left", class = "de-settings__left") {"Left"}
                        ToggleGroupItem(value = "right", class = "de-settings__right") {"Right"}
                    }
                }
            }
        }
    }
}
