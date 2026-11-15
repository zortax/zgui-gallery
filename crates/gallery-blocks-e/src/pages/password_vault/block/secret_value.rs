use zgui::prelude::*;
use zgui::{component, view};

use super::password_text::PasswordTextProps;
use super::vault::Vault;

/// The dots a masked secret shows: always the same run, so the mask says nothing about the
/// secret's length.
const MASK: &str = "••••••••••••";

/// A secret, masked or in clear.
///
/// While it is masked only the dots are in the document, not the secret, so a screen reader
/// hears "Hidden" and nothing reading the tree finds the password. The cell takes the full
/// width it is given whichever it holds, and the clear text ellipsizes, so revealing changes
/// nothing around the value.
#[component]
pub fn SecretValue(
    vault: Vault,
    field: usize,
    value: Signal<String, LocalStorage>,
) -> impl IntoView {
    view! {
        box(class = "vault-secret") {
            if move || vault.is_revealed(field) {
                PasswordText(text = value, class = "vault-secret__clear")
            } else {
                text(class = "vault-secret__mask", a11y:label = "Hidden") {{MASK}}
            }
        }
    }
}
