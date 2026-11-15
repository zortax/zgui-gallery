use zgui::prelude::*;
use zgui::{component, view};

use super::lab::Lab;

/// The line along the bottom: the colour in the listing format, what is under the pointer,
/// the nearest library swatch and where the history stands. Every value sits in a slot of
/// fixed width, so a changing number never nudges its neighbours.
#[component]
pub fn StatusBar(lab: Lab) -> impl IntoView {
    let current = move || lab.paint.get().format(lab.format.get());
    let under = move || {
        lab.hover
            .get()
            .map_or_else(|| "—".to_owned(), |paint| paint.to_hex())
    };
    let nearest = move || match lab.nearest() {
        Some((name, distance)) if distance < 0.05 => format!("{name} (exact)"),
        Some((name, distance)) => format!("{name} · ΔE {distance:04.1}"),
        None => "Library is empty".to_owned(),
    };
    let history = move || {
        let steps = lab.history.with(Vec::len);
        format!("{:02} / {:02}", lab.at.get() + 1, steps)
    };

    view! {
        row(class = "lab-status", a11y:role = {Role::Status}) {
            box(
                class = "lab-status__chip",
                style:background-color = move || Some(lab.paint.get().css())
            )
            text(class = "lab-status__current") {{move || current()}}
            box(class = "lab-status__divider")
            text(class = "lab-status__label") {"Pointer"}
            text(class = "lab-status__under") {{move || under()}}
            box(class = "lab-status__divider")
            text(class = "lab-status__label") {"Nearest"}
            text(class = "lab-status__nearest") {{move || nearest()}}
            text(class = "lab-status__label") {"History"}
            text(class = "lab-status__history") {{move || history()}}
            box(class = "lab-status__divider")
            text(class = "lab-status__label") {"sRGB · 8-bit"}
        }
    }
}
