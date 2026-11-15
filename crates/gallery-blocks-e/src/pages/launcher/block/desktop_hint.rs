use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::state::Runner;

/// While the window is away, the desktop says how to bring it back, where it was. It floats
/// and fades, so nothing moves when it comes and goes; pressing it brings the window back too.
#[component]
pub fn DesktopHint(runner: Runner) -> impl IntoView {
    view! {
        box(class = "launcher-hint", attr:data-shown = move || Some((!runner.open.get()).to_string())) {
            row(class = "launcher-hint__pill", on:pointer_down = move |_| runner.show()) {
                text {"Press"}
                KbdGroup {
                    Kbd {"Ctrl"}
                    Kbd {"Space"}
                }
                text {"or click the desktop to open the launcher"}
            }
        }
    }
}
