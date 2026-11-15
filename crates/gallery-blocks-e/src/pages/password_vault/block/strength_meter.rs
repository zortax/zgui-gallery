use zgui::prelude::*;
use zgui::{component, view};

use super::strength::Strength;

/// Five segments, the strength in words, and the entropy in bits.
///
/// The five words share one grid cell, so the slot is as wide as "Very strong" and the bits
/// beside it never move; the bits have a fixed width in tabular figures.
#[component]
pub fn StrengthMeter(bits: Signal<f64, LocalStorage>) -> impl IntoView {
    let strength = move || Strength::of(bits.get());
    let lit = move |segment: usize| (segment < strength().level()).then(|| "true".to_owned());

    view! {
        row(
            class = "vault-meter",
            attr:data-strength = move || Some(strength().key().to_owned()),
            a11y:role = {Role::Meter},
            a11y:label = "Password strength",
            a11y:state_description = move || format!("{}, {:.0} bits", strength().label(), bits.get())
        ) {
            row(class = "vault-meter__bar") {
                {(0..5).map(|s| view! {
                    box(class = "vault-meter__segment", attr:data-lit = move || lit(s))
                }.into_view()).collect::<Vec<_>>()}
            }
            box(class = "vault-meter__words") {
                {Strength::ALL.into_iter().map(|s| view! {
                    text(class = "vault-meter__word", attr:data-for = s.key()) {{s.label()}}
                }.into_view()).collect::<Vec<_>>()}
            }
            text(class = "vault-meter__bits") {{move || format!("{:.0} bits", bits.get())}}
        }
    }
}
