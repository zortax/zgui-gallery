use zgui::prelude::*;
use zgui::{component, view};

use super::state::Runner;

/// The desktop background: soft light over a dark sea, drawn with gradients. Pressing the bare
/// desktop toggles the launcher, as a click past a launcher's window does.
#[component]
pub fn Wallpaper(runner: Runner) -> impl IntoView {
    view! {
        box(
            class = "launcher-wall",
            a11y:hidden = true,
            on:pointer_down = move |_| runner.toggle()
        ) {
            box(class = "launcher-wall__glow launcher-wall__glow--warm")
            box(class = "launcher-wall__glow launcher-wall__glow--cool")
            box(class = "launcher-wall__glow launcher-wall__glow--rose")
            box(class = "launcher-wall__dune launcher-wall__dune--far")
            box(class = "launcher-wall__dune launcher-wall__dune--near")
        }
    }
}
