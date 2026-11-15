use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::letter_tile::LetterTileProps;
use super::vault::Vault;

/// Every report row's height, in CSS pixels, as `block.css` sets it.
pub const REPORT_HEIGHT: f32 = 60.0;

/// What Watchtower found about one item: a chip per finding, how serious the worst one is,
/// and a button that opens the item to change its password.
#[component]
pub fn ReportRow(vault: Vault, index: usize) -> impl IntoView {
    let risk = move || vault.risk.get();
    let slot = move || {
        let risk = risk();
        vault.reports.with(|reports| {
            reports
                .iter()
                .filter(|r| risk.is_none_or(|risk| r.has(risk)))
                .position(|r| r.index == index)
        })
    };
    let last = StoredValue::new(0usize);
    let place = move || {
        if let Some(at) = slot() {
            last.set_value(at);
        }
        last.get_value()
    };
    let transform = move || Some(format!("translateY({}px)", place() as f32 * REPORT_HEIGHT));
    let hidden = move || slot().is_none();
    let report = move || vault.report(index);
    let severity = move || report().map(|r| r.severity());
    let chips = move || {
        report()
            .map(|r| r.findings)
            .unwrap_or_default()
            .into_iter()
            .map(|f| {
                view! {
                    text(class = "vault-finding", attr:data-risk = f.risk.key()) {
                        {format!("{} · {}", f.risk.name(), f.detail)}
                    }
                }
                .into_view()
            })
            .collect::<Vec<_>>()
    };

    view! {
        box(
            class = "vault-report-slot",
            style:transform = transform,
            attr:data-hidden = move || hidden().then(|| "true".to_owned()),
            a11y:hidden = move || hidden()
        ) {
            row(class = "vault-report") {
                LetterTile(vault = vault, index = index)
                column(class = "vault-report__text") {
                    text(class = "vault-report__title") {{move || vault.with_item(index, |i| i.title.clone())}}
                    row(class = "vault-report__findings") {{move || chips()}}
                }
                text(
                    class = "vault-severity",
                    attr:data-severity = move || severity().map(|s| s.key().to_owned())
                ) {{move || severity().map_or("", |s| s.name())}}
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    class = "vault-report__fix",
                    a11y:label = move || vault.with_item(index, |i| format!("Change the password of {}", i.title)),
                    on:click = move |_| vault.fix(index)
                ) {
                    "Change"
                }
            }
        }
    }
}
