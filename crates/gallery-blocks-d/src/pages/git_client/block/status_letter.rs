use zgui::prelude::*;
use zgui::{component, view};

use super::diff::Status;

/// M, A, D or R in a small square of the status's colour.
#[component]
pub fn StatusLetter(status: Status) -> impl IntoView {
    view! {
        text(class = "gitc-letter", attr:data-status = status.key(), a11y:label = status.key()) {{status.letter()}}
    }
}
