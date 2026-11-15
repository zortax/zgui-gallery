use zgui::prelude::*;
use zgui::{component, view};

/// A graph's legend entry: the series' colour and name, its value now, and a detail line.
#[component]
pub fn Readout(
    tone: &'static str,
    label: &'static str,
    value: Signal<String, LocalStorage>,
    detail: Signal<String, LocalStorage>,
) -> impl IntoView {
    view! {
        row(class = "sysmon-readout", attr:data-tone = tone) {
            box(class = "sysmon-readout__swatch")
            column(class = "sysmon-readout__text") {
                row(class = "sysmon-readout__line") {
                    text(class = "sysmon-readout__label") {{label}}
                    text(class = "sysmon-readout__value sysmon-num") {{move || value.get()}}
                }
                text(class = "sysmon-readout__detail sysmon-num") {{move || detail.get()}}
            }
        }
    }
}
