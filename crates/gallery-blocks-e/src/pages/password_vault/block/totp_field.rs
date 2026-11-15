use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::copy_button::CopyButtonProps;
use super::countdown_ring::CountdownRingProps;
use super::data::TOTP_PERIOD;
use super::totp;
use super::vault::{Copied, Vault, wall_clock};

/// A one-time password: the current code, grouped 3 + 3, and a ring that empties until the
/// next one. In edit mode the field holds the secret the codes come from.
///
/// The ring is a CSS animation of one `conic-gradient` sweep over the 30 seconds. A fresh ring
/// is mounted for each period, started as far through it as the wall clock already is, so it
/// stays with the code even after the machine slept. Between those, no Rust runs while it
/// turns; the code and the seconds change once a second.
#[component]
pub fn TotpField(vault: Vault, index: usize, field: usize) -> impl IntoView {
    let label = vault.with_item(index, |item| item.spec().fields[field].label);
    let secret = Signal::derive_local(move || vault.shown_value(index, field));
    let draft = Binding::controlled(secret, move |text: String| vault.edit_value(field, text));
    let code = Signal::derive_local(move || totp::code(&secret.get(), vault.now.get()));
    let copied = Signal::derive_local(move || code.get().replace(' ', ""));
    let seconds = move || TOTP_PERIOD - vault.now.get() % TOTP_PERIOD;
    let left = move || format!("{:02}", seconds());
    // The last five seconds are marked, so nobody types a code that is about to expire.
    let ending = move || (seconds() <= 5).then(|| "true".to_owned());
    let period = move || vec![vault.now.get() / TOTP_PERIOD];

    view! {
        row(class = "vault-field vault-field--totp") {
            column(class = "vault-field__main") {
                text(class = "vault-field__label") {{label}}
                box(class = "vault-field__slot") {
                    row(class = "vault-totp", attr:data-ending = ending) {
                        text(class = "vault-totp__code") {{move || code.get()}}
                        box(class = "vault-totp__ring") {
                            for _period in move || period(), key = |n: &u64| *n {
                                CountdownRing(
                                    period = TOTP_PERIOD as f64,
                                    elapsed = wall_clock() % TOTP_PERIOD as f64
                                )
                            }
                        }
                        text(
                            class = "vault-totp__left",
                            a11y:label = move || format!("{} seconds left", seconds())
                        ) {{move || left()}}
                    }
                    if move || vault.editing.get() {
                        Input(value = draft, label = "One-time password secret", class = "vault-input vault-input--mono")
                    } else {}
                }
            }
            row(class = "vault-field__actions") {
                CopyButton(vault = vault, what = Copied::Field(index, field), text = copied, label = label)
            }
        }
    }
}
