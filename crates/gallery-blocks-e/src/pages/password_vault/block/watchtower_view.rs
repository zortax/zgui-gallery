use zgui::prelude::*;
use zgui::{component, view};

use super::audit::{Risk, score};
use super::report_row::{REPORT_HEIGHT, ReportRowProps};
use super::risk_tile::RiskTileProps;
use super::vault::{Nav, Vault};

/// Watchtower: a score, a tile per kind of risk, and every item it found something about.
///
/// The list is placed like the item list: one row per report, kept mounted, moved by
/// `translateY`. Narrowing it to one risk slides the rows that stay and fades the others.
#[component]
pub fn WatchtowerView(vault: Vault) -> impl IntoView {
    let active = move || Some((vault.nav.get() == Nav::Watchtower).to_string());
    let points = move || vault.reports.with(|r| score(r));
    let sweep = move || Some(format!("{:.2}", f64::from(points()) / 100.0));
    let shown = move || {
        let risk = vault.risk.get();
        vault.reports.with(|reports| {
            reports
                .iter()
                .filter(|r| risk.is_none_or(|risk| r.has(risk)))
                .count()
        })
    };
    let height = move || Some(format!("{}px", shown() as f32 * REPORT_HEIGHT));
    let verdict = move || match points() {
        90.. => "Excellent",
        75..90 => "Good",
        50..75 => "Fair",
        _ => "Needs attention",
    };

    view! {
        column(class = "vault-watch vault-panel", attr:data-active = active) {
            row(class = "vault-watch__head") {
                box(class = "vault-watch__score") {
                    // The same ring as the countdowns, held still at the score. A new score
                    // transitions the registered `--vault-sweep`, so the ring turns to it.
                    box(class = "vault-ring vault-ring--still", var:--vault-sweep = sweep, a11y:hidden = true) {
                        box(class = "vault-ring__hole")
                    }
                    text(class = "vault-watch__points") {{move || points().to_string()}}
                }
                column(class = "vault-watch__titles") {
                    text(class = "vault-watch__title") {"Watchtower"}
                    text(class = "vault-watch__verdict") {{move || format!("Security score: {}", verdict())}}
                    text(class = "vault-watch__note") {
                        "Checked on this device. Passwords never leave the vault."
                    }
                }
            }
            row(class = "vault-watch__tiles") {
                {Risk::ALL.into_iter().map(|risk| view! { RiskTile(vault = vault, risk = risk) }.into_view()).collect::<Vec<_>>()}
            }
            box(class = "vault-watch__scroll") {
                box(class = "vault-watch__rows", style:height = height) {
                    for report in move || vault.reports.get(), key = |r: &super::audit::Report| r.index {
                        ReportRow(vault = vault, index = report.index)
                    }
                }
            }
        }
    }
}
