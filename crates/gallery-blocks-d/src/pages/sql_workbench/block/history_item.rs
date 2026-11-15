use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::runner::{HistoryEntry, Outcome};
use super::value::grouped;
use super::workbench::Workbench;

/// One statement of the history: how it ended, its text on one line, when and how long.
#[component]
pub fn HistoryItem(
    bench: Workbench,
    entry: HistoryEntry,
    open: RwSignal<bool, LocalStorage>,
) -> impl IntoView {
    let (icon, state, result) = match entry.outcome {
        Outcome::Rows(n, ms) => (
            lucide::CIRCLE_CHECK,
            "ok",
            format!(
                "{} {} · {ms} ms",
                grouped(n),
                if n == 1 { "row" } else { "rows" }
            ),
        ),
        Outcome::Done(ms) => (lucide::CIRCLE_CHECK, "ok", format!("{ms} ms")),
        Outcome::Failed => (lucide::CIRCLE_X, "failed", "Failed".to_owned()),
        Outcome::Cancelled => (lucide::CIRCLE_SLASH, "cancelled", "Cancelled".to_owned()),
    };
    let sql = entry.sql.clone();

    view! {
        control(
            class = "sqlw-hist",
            attr:data-state = state,
            a11y:role = {Role::ListItem},
            a11y:label = {format!("{}, {}", entry.sql, result)},
            on:click = move |_| {
                open.set(false);
                bench.reuse(&sql);
            }
        ) {
            box(class = "sqlw-hist__icon") { Lucide(icon = icon) }
            column(class = "sqlw-hist__text") {
                text(class = "sqlw-hist__sql") {{entry.sql.clone()}}
                row(class = "sqlw-hist__meta") {
                    text(class = "sqlw-hist__at") {{entry.at.clone()}}
                    text {"·"}
                    text(class = "sqlw-hist__result") {{result}}
                }
            }
        }
    }
}
