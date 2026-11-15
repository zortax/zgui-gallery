use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::DAY;
use super::format::time_of_day;
use super::state::Runner;

/// The panel along the top of the screen: the launcher's button with its shortcut, the clock,
/// and the tray. Do Not Disturb swaps the bell in its slot.
#[component]
pub fn TopBar(runner: Runner) -> impl IntoView {
    let flag = |on: bool| Some(on.to_string());

    view! {
        box(class = "launcher-bar", a11y:role = {Role::Toolbar}, a11y:label = "Top panel") {
            row(class = "launcher-bar__start") {
                control(
                    class = "launcher-bar__search",
                    tabindex = Focus::Sequential,
                    a11y:role = {Role::Button},
                    a11y:label = "Launcher",
                    a11y:keyboard_shortcut = "Ctrl+Space",
                    a11y:expanded = move || runner.open.get(),
                    attr:data-open = move || flag(runner.open.get()),
                    on:click = move |_| runner.toggle()
                ) {
                    Lucide(icon = lucide::SEARCH, size = IconSize::Sm)
                    text {"Search"}
                    KbdGroup(class = "launcher-bar__keys") {
                        Kbd {"Ctrl"}
                        Kbd {"Space"}
                    }
                }
            }
            row(class = "launcher-bar__clock") {
                text {{DAY}}
                text(class = "launcher-bar__time") {{move || time_of_day(runner.now.get())}}
            }
            row(class = "launcher-bar__tray", a11y:role = {Role::Group}, a11y:label = "Status") {
                stack(class = "launcher-bar__bell") {
                    box(class = "launcher-bar__swap", attr:data-on = move || flag(!runner.dnd.get())) {
                        Lucide(icon = lucide::BELL, size = IconSize::Sm)
                    }
                    box(class = "launcher-bar__swap", attr:data-on = move || flag(runner.dnd.get())) {
                        Lucide(icon = lucide::BELL_OFF, size = IconSize::Sm, label = "Do Not Disturb")
                    }
                }
                Lucide(icon = lucide::WIFI, size = IconSize::Sm, label = "Connected to Halden-5G")
                Lucide(icon = lucide::VOLUME_2, size = IconSize::Sm, label = "Volume 45 %")
                row(class = "launcher-bar__battery") {
                    Lucide(icon = lucide::BATTERY_MEDIUM, size = IconSize::Sm)
                    text {"84 %"}
                }
            }
        }
    }
}
