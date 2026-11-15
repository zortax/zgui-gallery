use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::audit::Risk;
use super::vault::Vault;

/// How many items have one kind of risk. Pressing it narrows the list to them; pressing it
/// again shows every report.
#[component]
pub fn RiskTile(vault: Vault, risk: Risk) -> impl IntoView {
    let count = move || {
        vault
            .reports
            .with(|r| r.iter().filter(|r| r.has(risk)).count())
    };
    let pressed = move || vault.risk.get() == Some(risk);
    let (icon, note) = match risk {
        Risk::Weak => (lucide::SHIELD_ALERT, "Easy to guess"),
        Risk::Reused => (lucide::REPEAT, "Used on more than one site"),
        Risk::Old => (lucide::HISTORY, "Not changed in two years"),
    };

    view! {
        control(
            class = "vault-risk",
            attr:data-risk = risk.key(),
            attr:data-pressed = move || pressed().then(|| "true".to_owned()),
            a11y:label = format!("{} passwords", risk.name()),
            a11y:toggled_on = move || pressed(),
            on:click = move |_| vault.risk.update(|r| *r = if *r == Some(risk) { None } else { Some(risk) })
        ) {
            row(class = "vault-risk__top") {
                box(class = "vault-risk__icon") { Lucide(icon = icon) }
                text(class = "vault-risk__count") {{move || count().to_string()}}
            }
            text(class = "vault-risk__name") {{format!("{} passwords", risk.name())}}
            text(class = "vault-risk__note") {{note}}
        }
    }
}
