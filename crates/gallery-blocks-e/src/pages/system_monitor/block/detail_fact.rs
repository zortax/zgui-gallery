use zgui::prelude::*;
use zgui::{component, view};

/// One labelled value of the details panel, on one line that ellipsizes.
#[component]
pub fn DetailFact(label: &'static str, value: Signal<String, LocalStorage>) -> impl IntoView {
    view! {
        row(class = "sysmon-fact") {
            text(class = "sysmon-fact__label") {{label}}
            text(class = "sysmon-fact__value") {{move || value.get()}}
        }
    }
}
