use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::session::Ending;
use super::shell::Shell;

/// The dark screen while the session ends, with what is happening under a spinner.
#[component]
pub fn Blackout(shell: Shell) -> impl IntoView {
    let last = StoredValue::new(Ending::PowerOff);
    let ending = move || {
        if let Some(ending) = shell.ending.get() {
            last.set_value(ending);
        }
        last.get_value()
    };

    view! {
        column(
            class = "qs-blackout",
            attr:data-on = move || Some(shell.ending.get().is_some().to_string()),
            a11y:role = {Role::Status}
        ) {
            Spinner(label = "Please wait", class = "qs-blackout__spinner")
            text(class = "qs-blackout__text") {{move || ending().progress()}}
        }
    }
}
