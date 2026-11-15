use zgui::prelude::*;
use zgui::{component, view};

use super::shell::Shell;

/// What brightness and Night Light do to the screen: a warm layer and a dark one over
/// everything, which let every press through.
#[component]
pub fn ScreenFilters(shell: Shell) -> impl IntoView {
    // Full brightness is no veil at all; the lowest, 5 %, darkens the screen by about half.
    let dim = move || {
        Some(format!(
            "{:.3}",
            (100.0 - shell.brightness.get()) / 100.0 * 0.5
        ))
    };

    view! {
        box(class = "qs-filters", a11y:hidden = true) {
            box(class = "qs-filters__warm", attr:data-on = move || Some(shell.night_light.get().to_string()))
            box(class = "qs-filters__dim", style:opacity = dim)
        }
    }
}
