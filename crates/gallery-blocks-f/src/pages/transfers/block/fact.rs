use zgui::prelude::*;
use zgui::{component, view};

/// One fact about the selected transfer: a name and a value on one line. A long value
/// ellipsizes; a live one keeps a fixed format.
///
/// Some facts are called something else for a plain download ("URL" for "Info hash"). Both
/// names share one slot and only one shows, so the values stay lined up whichever it is.
#[component]
pub fn Fact(
    label: &'static str,
    value: Signal<String, LocalStorage>,
    /// What the fact is called for a plain download, when that differs.
    #[prop(optional)]
    web_label: Option<&'static str>,
    /// Whether the selected transfer is a plain download.
    #[prop(optional)]
    web: Option<Signal<bool, LocalStorage>>,
    /// Set in a monospace face, for hashes and addresses.
    #[prop(default = false)]
    mono: bool,
    /// A tone for the value, such as `error`.
    #[prop(optional)]
    tone: Option<Signal<Option<String>, LocalStorage>>,
) -> impl IntoView {
    let other = move || web_label.is_some() && web.is_some_and(|w| w.get());
    let shown = |on: bool| on.then(|| "true".to_owned());

    view! {
        row(class = "xfer-fact") {
            stack(class = "xfer-fact__label") {
                box(class = "xfer-fact__name", attr:data-shown = move || shown(!other())) {{label}}
                box(class = "xfer-fact__name", attr:data-shown = move || shown(other())) {{web_label.unwrap_or("")}}
            }
            box(
                class = "xfer-fact__value",
                attr:data-mono = mono.then(|| "true".to_owned()),
                attr:data-tone = move || tone.and_then(|t| t.get())
            ) {
                {move || value.get()}
            }
        }
    }
}
