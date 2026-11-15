use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::vault::{Copied, Vault};

/// Copies a value. While that value is the one on the clipboard the button shows a check,
/// in the same slot as the copy icon, so the button never changes size.
#[component]
pub fn CopyButton(
    vault: Vault,
    what: Copied,
    text: Signal<String, LocalStorage>,
    label: &'static str,
) -> impl IntoView {
    let copied = move || vault.is_copied(what);

    view! {
        Button(
            variant = ButtonVariant::Ghost,
            size = ButtonSize::IconSm,
            class = "vault-copy",
            attr:data-on = move || copied().then(|| "true".to_owned()),
            a11y:label = format!("Copy {}", label.to_lowercase()),
            on:click = move |_| vault.copy(what, text.get_untracked())
        ) {
            box(class = "vault-swap") {
                Lucide(icon = lucide::COPY, class = "vault-swap__off")
                Lucide(icon = lucide::CHECK, class = "vault-swap__on")
            }
        }
    }
}
