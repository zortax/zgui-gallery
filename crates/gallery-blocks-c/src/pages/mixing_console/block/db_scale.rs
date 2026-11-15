use zgui::prelude::*;
use zgui::{component, view};

use super::taper::{self, MARKS};

/// The dB marks between a fader and its meter. Both follow the same law and the same inset, so
/// one scale reads for both. The marks are placed once and never move.
#[component]
pub fn DbScale() -> impl IntoView {
    let marks = MARKS.iter().map(|&(db, label)| {
        let top = (1.0 - taper::position(db)) * 100.0;
        view! {
            box(
                class = "mx-scale__mark",
                attr:data-unity = move || (db == 0.0).then(|| "true".to_owned()),
                style:top = format!("{top:.3}%")
            ) {
                text(class = "mx-scale__label") {{label}}
            }
        }
        .into_view()
    });
    view! {
        box(class = "mx-scale", a11y:hidden = true) {
            box(class = "mx-scale__inner") {
                {marks.collect::<Vec<_>>()}
            }
        }
    }
}
