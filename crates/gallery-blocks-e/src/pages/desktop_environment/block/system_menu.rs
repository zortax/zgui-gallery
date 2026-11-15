use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

use super::apps::App;
use super::data::{INITIALS, USER};
use super::desktop::Desktop;

/// The tray and the system menu behind it: settings, the machine, the desktop icons and the
/// lock screen.
#[component]
pub fn SystemMenu(desktop: Desktop) -> impl IntoView {
    let open = move |app: App| UnsyncCallback::new(move |()| desktop.launch(app));
    let icons = desktop.prefs.show_icons;

    view! {
        DropdownMenu {
            DropdownMenuTrigger(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Sm,
                class = "de-tray",
                a11y:label = "System menu, battery 84 %"
            ) {
                Lucide(icon = lucide::WIFI, size = IconSize::Sm)
                Lucide(icon = lucide::VOLUME_2, size = IconSize::Sm)
                Lucide(icon = lucide::BATTERY_MEDIUM, size = IconSize::Sm)
                text(class = "de-tray__charge") {"84 %"}
            }
            DropdownMenuContent(placement = Placement::new(Side::Bottom, Align::End), class = "de-system-menu") {
                row(class = "de-system-menu__user") {
                    Avatar(label = USER, size = AvatarSize::Sm) {{INITIALS}}
                    text {{USER}}
                }
                MenuSeparator()
                MenuItem(class = "de-system-menu__settings", on_select = open(App::Settings)) {
                    Lucide(icon = lucide::SETTINGS)
                    "Settings"
                }
                MenuItem(class = "de-system-menu__about", on_select = open(App::About)) {
                    Lucide(icon = lucide::INFO)
                    "About This Computer"
                }
                MenuCheckboxItem(checked = icons, class = "de-system-menu__icons") {"Desktop Icons"}
                MenuSeparator()
                MenuItem(class = "de-system-menu__lock", on_select = UnsyncCallback::new(move |()| desktop.lock())) {
                    Lucide(icon = lucide::LOCK)
                    "Lock Screen"
                }
            }
        }
    }
}
