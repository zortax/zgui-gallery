use zgui::prelude::*;
use zgui::{component, view};

use super::data::{OS_NAME, OS_VERSION, SPECS};
use super::desktop::Desktop;
use super::format::uptime;

/// About This Computer: the system's name and version and what the machine has. The uptime
/// ticks in a slot of fixed width.
#[component]
pub fn AboutApp(desktop: Desktop) -> impl IntoView {
    let rows = SPECS
        .iter()
        .map(|&(what, value)| {
            view! {
                row(class = "de-about__row") {
                    text(class = "de-about__key") {{what}}
                    text(class = "de-about__value") {{value}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        column(class = "de-about") {
            box(class = "de-about__logo", a11y:hidden = true) { text {"z"} }
            text(class = "de-about__name") {{OS_NAME}}
            text(class = "de-about__version") {{format!("Version {OS_VERSION}")}}
            column(class = "de-about__specs") {
                {rows}
                row(class = "de-about__row") {
                    text(class = "de-about__key") {"Uptime"}
                    text(class = "de-about__value de-about__uptime") {{move || uptime(desktop.uptime.get())}}
                }
            }
        }
    }
}
