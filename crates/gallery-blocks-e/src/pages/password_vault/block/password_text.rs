use zgui::prelude::*;
use zgui::{component, view};

/// Which kind of character a run is, for its colour.
fn kind(c: char) -> &'static str {
    if c.is_ascii_digit() {
        "digit"
    } else if c.is_alphabetic() || c == ' ' {
        "letter"
    } else {
        "symbol"
    }
}

/// Splits a password into runs of letters, digits and symbols.
fn runs(text: &str) -> Vec<(&'static str, String)> {
    let mut runs: Vec<(&'static str, String)> = Vec::new();
    for c in text.chars() {
        match runs.last_mut() {
            Some((k, run)) if *k == kind(c) => run.push(c),
            _ => runs.push((kind(c), c.to_string())),
        }
    }
    runs
}

/// A password in a monospaced face, with digits and symbols in their own colours, so a `0`
/// is not read as an `O` or an `l` as a `1`. A screen reader hears it as one string, not as
/// its coloured runs.
#[component]
pub fn PasswordText(
    text: Signal<String, LocalStorage>,
    #[prop(into, optional)] class: Classes,
) -> impl IntoView {
    view! {
        box(class = "vault-pwtext", class = class, a11y:label = move || text.get()) {
            {{move || runs(&text.get())
                .into_iter()
                .map(|(kind, run)| {
                    view! { text(attr:data-kind = kind, a11y:hidden = true) {{run}} }.into_view()
                })
                .collect::<Vec<_>>()}}
        }
    }
}
