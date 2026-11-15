use zgui::prelude::*;
use zgui::{component, view};

use super::shell::Shell;

/// The desktop background: a dawn picture and a dusk one in one cell, cross-fading when Dark
/// Style changes. Pressing the bare desktop closes the flyout, as a shell does.
#[component]
pub fn Wallpaper(shell: Shell) -> impl IntoView {
    let flag = |on: bool| Some(on.to_string());

    view! {
        stack(
            class = "qs-wall",
            a11y:hidden = true,
            on:pointer_down = move |_| {
                if shell.open.get_untracked() {
                    shell.close();
                }
            }
        ) {
            box(class = "qs-wall__layer qs-wall__layer--dawn", attr:data-shown = move || flag(!shell.dark_style.get())) {
                box(class = "qs-wall__sun")
                box(class = "qs-wall__ridge qs-wall__ridge--far")
                box(class = "qs-wall__ridge qs-wall__ridge--near")
            }
            box(class = "qs-wall__layer qs-wall__layer--dusk", attr:data-shown = move || flag(shell.dark_style.get())) {
                box(class = "qs-wall__sun")
                box(class = "qs-wall__ridge qs-wall__ridge--far")
                box(class = "qs-wall__ridge qs-wall__ridge--near")
            }
        }
    }
}
