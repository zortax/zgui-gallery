use zgui::prelude::*;
use zgui::{component, view};

/// A series' name with its colour, its value now in a slot of fixed width, and a line of
/// detail under it.
#[component]
pub fn Readout(
    tone: &'static str,
    label: &'static str,
    value: Signal<String, LocalStorage>,
    detail: Signal<String, LocalStorage>,
) -> impl IntoView {
    view! {
        column(class = "xfer-readout", attr:data-tone = tone) {
            row(class = "xfer-readout__head") {
                box(class = "xfer-readout__swatch")
                text(class = "xfer-readout__label") {{label}}
            }
            text(class = "xfer-readout__value") {{move || value.get()}}
            text(class = "xfer-readout__detail") {{move || detail.get()}}
        }
    }
}
