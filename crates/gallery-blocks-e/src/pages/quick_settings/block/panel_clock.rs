use zgui::prelude::*;
use zgui::{component, view};

use super::data::DAY;
use super::format::time_of_day;
use super::shell::Shell;

/// The day and time in the middle of the panel. The time has tabular figures and a fixed
/// `HH:MM` form, so a new minute never moves the day beside it.
#[component]
pub fn PanelClock(shell: Shell) -> impl IntoView {
    view! {
        row(class = "qs-clock", a11y:role = {Role::Status}) {
            text(class = "qs-clock__day") {{DAY}}
            text(class = "qs-clock__time") {{move || time_of_day(shell.now.get())}}
        }
    }
}
