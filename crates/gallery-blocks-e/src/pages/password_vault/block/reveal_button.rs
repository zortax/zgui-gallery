use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::vault::Vault;

/// Shows a secret in clear or masks it again. The open and the struck-through eye share one
/// slot; only the current one shows.
#[component]
pub fn RevealButton(vault: Vault, field: usize) -> impl IntoView {
    let revealed = move || vault.is_revealed(field);

    view! {
        Button(
            variant = ButtonVariant::Ghost,
            size = ButtonSize::IconSm,
            class = "vault-reveal",
            attr:data-on = move || revealed().then(|| "true".to_owned()),
            a11y:label = "Show in clear",
            a11y:toggled_on = move || revealed(),
            on:click = move |_| vault.toggle_revealed(field)
        ) {
            box(class = "vault-swap") {
                Lucide(icon = lucide::EYE, class = "vault-swap__off")
                Lucide(icon = lucide::EYE_OFF, class = "vault-swap__on")
            }
        }
    }
}
